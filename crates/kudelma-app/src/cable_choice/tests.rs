//! Tests of the choice that a new cable sets
//! (`docs/design/cables-set-a-choice.md`), through the window.

use crate::ui_test::Ui;
use kudelma_canvas::{CanvasEvent, PortRef};
use kudelma_core::{InputRef, ModuleDescriptor, ModuleId, Node};
use kudelma_modules::{clock, gate, note, seq, structure, transport};
use kudelma_ui_core::{Key, Modifiers, Point};
use std::fmt::Write;

/// The Clock in every patch here, which gives each cable.
const CLOCK: u32 = 1;
/// The module that takes the cables.
const TILE: u32 = 2;

/// The window with a Clock and `module`, whose parameter `param` holds
/// `choice`, and no cables.
fn open(module: &ModuleDescriptor, param: &str, choice: &str) -> Ui {
    let mut lines = String::new();
    writeln!(
        lines,
        r#"PatchModule(id: 1, kind: "{}", position: Some((0.0, 0.0))),"#,
        clock::CLOCK.kind()
    )
    .unwrap();
    writeln!(
        lines,
        r#"PatchModule(id: 2, kind: "{}", position: Some((480.0, 0.0)), params: {{"{param}": "{choice}"}}),"#,
        module.kind()
    )
    .unwrap();
    let text = format!("Patch(version: 1, modules: [{lines}], cables: [])");
    Ui::with_app(crate::tests::app_with_text(&text))
}

/// The module `id` of the graph.
fn node(ui: &Ui, id: u32) -> &Node {
    ui.app().session.controller.graph().node(ModuleId(id)).unwrap()
}

/// The place of the input `name` of module `id`.
fn input(ui: &Ui, id: u32, name: &str) -> usize {
    let mut inputs = node(ui, id).descriptor.inputs.iter();
    inputs.position(|port| port.name == name).unwrap()
}

/// The name of the choice that `param` of module `id` holds.
fn holds(ui: &Ui, id: u32, param: &str) -> String {
    let node = node(ui, id);
    let index = node.descriptor.params.iter().position(|p| p.name == param).unwrap();
    let name = node.descriptor.params[index].choice_name(node.params[index]);
    name.unwrap().to_string()
}

/// Whether a cable is in the input `name` of module `id`.
fn is_cabled(ui: &Ui, id: u32, name: &str) -> bool {
    let to = InputRef {
        module: ModuleId(id),
        port: input(ui, id, name),
    };
    ui.app().session.controller.graph().source_of(to).is_some()
}

/// The input `name` of module `id`, as the canvas names it.
fn port(ui: &Ui, id: u32, name: &str) -> PortRef {
    PortRef {
        module: id,
        output: false,
        index: input(ui, id, name),
    }
}

/// Plugs the Clock's output `from` into the input `name` of the module.
fn plug(ui: &mut Ui, from: &str, name: &str) {
    let mut outputs = clock::CLOCK.outputs.iter();
    let index = outputs.position(|port| port.name == from).unwrap();
    let (module, output) = (CLOCK, true);
    let from = PortRef { module, output, index };
    let to = port(ui, TILE, name);
    ui.send(crate::Message::Canvas(CanvasEvent::Connect { from, to }));
}

/// What the status bar says.
fn status(ui: &Ui) -> String {
    ui.app().alerts.status().to_string()
}

/// A new cable sets the first choice that uses the input, from each choice
/// that does not, and leaves one that does, on every module with such an
/// input (rules 1 and 2). The words name the module, the setting, and the
/// choice.
#[test]
fn a_new_cable_sets_the_choice() {
    let registry = kudelma_modules::registry();
    let mut count = 0;
    for d in registry.browsable() {
        for param in d.params {
            for needs in param.options.input_choices {
                count += 1;
                for (choice, name) in (0..).zip(param.options.choices) {
                    let mut ui = open(d, param.name, name);
                    plug(&mut ui, "trigger", needs.input);
                    assert!(is_cabled(&ui, TILE, needs.input));
                    let what = format!("{} {} at {name}", d.id, needs.input);
                    let now = holds(&ui, TILE, param.name);
                    if needs.choices.contains(&choice) {
                        assert_eq!(now, *name, "{what}");
                        assert!(!status(&ui).contains("is now"), "{what}: {}", status(&ui));
                    } else {
                        let set = param.options.choices[needs.choices[0] as usize];
                        assert_eq!(now, set, "{what}");
                        assert_eq!(status(&ui), format!("{}: {} is now {set}.", d.name, param.label));
                        assert!(ui.app().alerts.spoken().is_some(), "{what}: a screen reader hears it");
                    }
                }
            }
        }
    }
    assert_eq!(count, 18);
}

/// The cable and the choice are one undo step, and one redo step (rule 5).
#[test]
fn the_cable_and_the_choice_are_one_step() {
    let mut ui = open(&gate::EUCLID, "source", "Phase");
    plug(&mut ui, "trigger", "clock");
    ui.app_mut().undo();
    assert!(!is_cabled(&ui, TILE, "clock"));
    assert_eq!(holds(&ui, TILE, "source"), "Phase");
    ui.app_mut().redo();
    assert!(is_cabled(&ui, TILE, "clock"));
    assert_eq!(holds(&ui, TILE, "source"), "Clock");
}

/// The last cable wins, and the first stays in (rule 3).
#[test]
fn the_last_cable_wins() {
    let mut ui = open(&note::CHORD_SEQUENCER, "read", "Phase");
    plug(&mut ui, "trigger", "clock");
    plug(&mut ui, "phase", "select");
    assert_eq!(holds(&ui, TILE, "read"), "Select");
    assert!(is_cabled(&ui, TILE, "clock"));
}

/// With a cable in Phase, the choice stays, and the status bar says why
/// (rule 4).
#[test]
fn a_phase_cable_keeps_the_choice() {
    let mut ui = open(&seq::LANES, "read", "Phase");
    plug(&mut ui, "phase", "phase");
    for (name, label) in [("clock", "Clock"), ("select", "Select")] {
        plug(&mut ui, "trigger", name);
        assert_eq!(holds(&ui, TILE, "read"), "Phase");
        let why = format!("{label} is not used while a phase cable is connected.");
        assert_eq!(status(&ui), why);
    }
}

/// Pulling a cable leaves the choice (rule 6), and so does the player's own
/// change back with the cable in, until the next new cable (rule 7).
#[test]
fn pulling_a_cable_leaves_the_choice() {
    let mut ui = open(&gate::EUCLID, "source", "Phase");
    plug(&mut ui, "trigger", "clock");
    let clock = port(&ui, TILE, "clock");
    ui.send(crate::Message::Canvas(CanvasEvent::Disconnect(clock)));
    assert!(!is_cabled(&ui, TILE, "clock"));
    assert_eq!(holds(&ui, TILE, "source"), "Clock");

    plug(&mut ui, "trigger", "clock");
    let source = gate::EUCLID.params.iter().position(|p| p.name == "source").unwrap();
    ui.app_mut().edit(|app| app.set_param(TILE, source, 0.0));
    assert_eq!(holds(&ui, TILE, "source"), "Phase");
    assert!(is_cabled(&ui, TILE, "clock"));
    plug(&mut ui, "trigger", "clock");
    assert_eq!(holds(&ui, TILE, "source"), "Clock");
}

/// A drag from jack to jack sets the choice (rule 8).
#[test]
fn a_drag_sets_the_choice() {
    let mut ui = open(&gate::EUCLID, "source", "Phase");
    ui.zoom_canvas(0.7);
    ui.centre_on(CLOCK);
    let (from, to) = (ui.output(CLOCK, "trigger"), ui.input(TILE, "clock"));
    ui.drag(from, to, 6);
    assert!(is_cabled(&ui, TILE, "clock"));
    assert_eq!(holds(&ui, TILE, "source"), "Clock");
}

/// The list of ports that the keys open makes a cable that sets the choice
/// (rule 8).
#[test]
fn the_keyboard_sets_the_choice() {
    let mut ui = open(&gate::EUCLID, "source", "Phase");
    ui.app_mut().session.selection = [TILE].into();
    ui.tap(Key::Character('c'), Modifiers::NONE);
    for end in ["Clock (input)", "Trigger (output)"] {
        let rows = ui.app().menu_model().unwrap().items;
        let at = rows.iter().position(|row| row.label.ends_with(end));
        for _ in 0..at.unwrap_or_else(|| panic!("no {end}")) {
            ui.tap(Key::Down, Modifiers::NONE);
        }
        ui.tap(Key::Enter, Modifiers::NONE);
    }
    assert!(is_cabled(&ui, TILE, "clock"));
    assert_eq!(holds(&ui, TILE, "source"), "Clock");
}

/// Join fills sound and note inputs, and none of those needs a choice, so
/// it has none to set (rule 8). If a module changes that, `App::join` must
/// call `plugged_by_hand`.
#[test]
fn a_join_reaches_none_of_these_inputs() {
    let registry = kudelma_modules::registry();
    let all: Vec<_> = registry
        .browsable()
        .filter(|d| d.id != transport::TRANSPORT.id)
        .collect();
    let mut lines = String::new();
    for (id, d) in (1..).zip(&all) {
        writeln!(lines, r#"PatchModule(id: {id}, kind: "{}"),"#, d.kind()).unwrap();
    }
    let app = crate::tests::app_with_text(&format!("Patch(version: 1, modules: [{lines}], cables: [])"));
    let mut joins = 0;
    for (to, d) in (1..).zip(&all) {
        for (from, source) in (1..).zip(&all) {
            for (_, input) in app.join_check(from, to) {
                joins += 1;
                assert_eq!(d.choices_for_input(input), None, "{} to {}", source.id, d.id);
            }
        }
    }
    assert!(joins > 1000, "{joins} cables");
}

/// A patch keeps the choice that it was saved with, and a duplicate the one
/// it was copied with, whatever cables they have (rule 9).
#[test]
fn opening_and_duplicating_keep_the_choice() {
    let kinds = (clock::CLOCK.kind(), gate::EUCLID.kind());
    let text = format!(
        r#"Patch(version: 1, modules: [
            PatchModule(id: 1, kind: "{}"),
            PatchModule(id: 2, kind: "{}", params: {{"source": "Phase"}}),
        ], cables: [PatchCable(from: (1, "trigger"), to: (2, "clock"))])"#,
        kinds.0, kinds.1
    );
    let mut ui = Ui::with_app(crate::tests::app_with_text(&text));
    assert!(is_cabled(&ui, TILE, "clock"));
    assert_eq!(holds(&ui, TILE, "source"), "Phase");
    ui.app_mut().session.selection = [TILE].into();
    ui.app_mut().duplicate();
    let copy = *ui.app().session.selection.iter().next().unwrap();
    assert_ne!(copy, TILE);
    assert!(is_cabled(&ui, copy, "clock"), "a duplicate keeps its incoming cable");
    assert_eq!(holds(&ui, copy, "source"), "Phase");

    ui.app_mut().session.selection = [CLOCK, TILE].into();
    let text = ui.app_mut().copy().expect("the two tiles are copied");
    ui.app_mut()
        .paste(Point::new(0.0, 900.0), kudelma_ui::ClipboardText::Text(text));
    let mut pasted = ui.app().session.selection.iter().copied();
    let pasted = pasted.find(|&id| node(&ui, id).descriptor.id == gate::EUCLID.id);
    let pasted = pasted.expect("the paste is selected");
    assert!(pasted != TILE && pasted != copy);
    assert!(is_cabled(&ui, pasted, "clock"));
    assert_eq!(holds(&ui, pasted, "source"), "Phase", "a paste keeps it");
}

/// A cable into a sub-patch from outside leaves the choices inside, and one
/// from the sub-patch's own input to a module inside sets the choice
/// (rule 10).
#[test]
fn a_cable_into_a_sub_patch_keeps_the_choices_inside() {
    let (port_kind, euclid) = (structure::INPUT.kind(), gate::EUCLID.kind());
    let open = |inside: &str| {
        let text = format!(
            r#"Patch(version: 1, subpatches: {{"rhythm": SubPatch(metadata: Metadata(name: "Rhythm"), modules: [
                PatchModule(id: 1, kind: "{port_kind}", label: Some("Clock")),
                PatchModule(id: 2, kind: "{euclid}", params: {{"source": "Phase"}}),
            ], cables: [{inside}])}}, modules: [
                PatchModule(id: 1, kind: "{}"),
                PatchModule(id: 2, kind: "{}", subpatch: Some("rhythm")),
            ], cables: [])"#,
            clock::CLOCK.kind(),
            kudelma_patch::SUBPATCH_KIND
        );
        let ui = Ui::with_app(crate::tests::app_with_text(&text));
        let mut nodes = ui.app().session.controller.graph().nodes();
        let inner = nodes.find(|(_, node)| node.descriptor.id == gate::EUCLID.id).unwrap().0;
        drop(nodes);
        (ui, inner.0)
    };
    let trigger = clock::CLOCK
        .outputs
        .iter()
        .position(|port| port.name == "trigger")
        .unwrap();
    let cable = |module, index, to| CanvasEvent::Connect {
        from: PortRef {
            module,
            output: true,
            index,
        },
        to,
    };

    let (mut ui, inner) = open(r#"PatchCable(from: (1, "out"), to: (2, "clock"))"#);
    let to = PortRef {
        module: TILE,
        output: false,
        index: 0,
    };
    ui.app_mut().canvas_event(cable(CLOCK, trigger, to));
    assert!(is_cabled(&ui, inner, "clock"), "the cable reaches the rhythm");
    assert_eq!(holds(&ui, inner, "source"), "Phase");

    let (mut ui, inner) = open("");
    let level = ui.app().session.hierarchy.level_of(ModuleId(inner));
    let own = ui.app().session.hierarchy.id_at(&level, 1).unwrap();
    ui.app_mut().show_level(&level);
    let to = port(&ui, inner, "clock");
    ui.app_mut().canvas_event(cable(own.0, 0, to));
    assert_eq!(holds(&ui, inner, "source"), "Clock");
    ui.app_mut().undo();
    assert_eq!(holds(&ui, inner, "source"), "Phase", "one step, inside a sub-patch too");
    assert!(!is_cabled(&ui, inner, "clock"));
}

/// With no cable in Clock, the tile shows the setting that the module plays
/// by, and the port says that it follows the song (rules 12 and 16).
#[test]
fn an_empty_clock_shows_what_it_follows() {
    let mut ui = open(&clock::QUANTISE, "source", "Clock");
    let note = clock::QUANTISE.params.iter().position(|p| p.name == "note").unwrap();
    let shows = |ui: &Ui| {
        let graph = ui.app().session.controller.graph();
        clock::QUANTISE.is_shown(note, &graph.shown_params(ModuleId(TILE)))
    };
    assert!(shows(&ui));
    let index = input(&ui, TILE, "clock");
    let says = |ui: &Ui| clock::QUANTISE.unplugged_text(index, &node(ui, TILE).params);
    assert_eq!(says(&ui), "follows the song");
    assert_ne!(says(&open(&clock::QUANTISE, "source", "Notes")), "follows the song");
    // The tile is drawn again as the cable goes in and out, and keeps its size.
    let drawn = |ui: &mut Ui| {
        ui.redraw();
        let tile = ui.app().session.scene.module(TILE).unwrap();
        let mut lists = tile.panel.widgets.iter();
        let has_note = lists.any(|w| w.label == "Note length" && !w.hidden);
        (has_note, tile.width(), tile.height())
    };
    let (has_note, width, height) = drawn(&mut ui);
    assert!(has_note);
    plug(&mut ui, "trigger", "clock");
    assert!(!shows(&ui));
    assert_eq!(drawn(&mut ui), (false, width, height));
    let clock = port(&ui, TILE, "clock");
    ui.send(crate::Message::Canvas(CanvasEvent::Disconnect(clock)));
    assert_eq!(drawn(&mut ui), (true, width, height));
}
