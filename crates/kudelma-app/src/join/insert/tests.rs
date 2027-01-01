//! Tests of inserting a module on a cable (`docs/design/insert-on-cable.md`),
//! through the window: what a drag over a cable shows, what letting go does,
//! and the same by keys and from the menus.

use crate::canvas::{CanvasElement, View};
use crate::ui_test::Ui;
use kudelma_canvas::{CanvasEvent, JoinPair, PortRef};
use kudelma_core::{EngineConfig, EngineParts, ModuleDescriptor};
use kudelma_modules::{display, filter, io, level, note, osc, voice};
use kudelma_ui_core::{Key, Modifiers, Point};
use std::fmt::Write;

/// One module of a test's patch, with its corner in the world.
type Placed = (&'static ModuleDescriptor, f32, f32);

/// A cable, by the names of the ports it runs between.
type Named = ((u32, &'static str), (u32, &'static str));

/// A cable, as the ends the scene gives it.
type Ends = ((u32, usize), (u32, usize));

/// The window with these modules, numbered from 1, and these cables, by the
/// names of their ports.
fn open(modules: &[Placed], cables: &[Named]) -> Ui {
    let mut ui = Ui::with_app(crate::tests::app_with_text(&patch(modules, cables)));
    ui.zoom_canvas(0.6);
    ui
}

/// The patch file of these modules and cables.
fn patch(modules: &[Placed], cables: &[Named]) -> String {
    let mut text = String::from("Patch(version: 1, modules: [");
    for (index, (module, x, y)) in modules.iter().enumerate() {
        let (id, kind) = (index + 1, module.kind());
        write!(
            text,
            "PatchModule(id: {id}, kind: \"{kind}\", position: Some(({x:?}, {y:?}))),"
        )
        .unwrap();
    }
    text.push_str("], cables: [");
    for (from, to) in cables {
        write!(text, "(from: {from:?}, to: {to:?}),").unwrap();
    }
    text.push_str("])");
    text
}

/// An Oscillator into an Amplifier and a Scope, with a filter below the
/// cable to the Amplifier: tiles 1, 2, 3, and 4.
fn voice_with_a_filter() -> Ui {
    let mut ui = open(
        &[
            (&osc::OSCILLATOR, 0.0, 0.0),
            (&level::AMP, 840.0, 0.0),
            (&display::SCOPE, 840.0, -1000.0),
            (&filter::SVF, 400.0, 300.0),
        ],
        &[((1, "out"), (2, "in")), ((1, "out"), (3, "in"))],
    );
    ui.centre_on(4);
    ui
}

/// The cables of the level shown, as ends.
fn cables(ui: &Ui) -> Vec<Ends> {
    let mut cables: Vec<Ends> = (ui.app().session.scene.cables().iter())
        .map(|cable| (cable.from, cable.to))
        .collect();
    cables.sort_unstable();
    cables
}

/// The input `index` of tile `module`.
fn input(module: u32, index: usize) -> PortRef {
    PortRef {
        module,
        output: false,
        index,
    }
}

/// Where tile `id` is in the world.
fn corner(ui: &Ui, id: u32) -> Point {
    ui.app().session.scene.module(id).unwrap().bounds().position()
}

/// The middle of the cable into `to`, in the world.
fn middle_of_cable(ui: &Ui, to: PortRef) -> Point {
    let scene = &ui.app().session.scene;
    let cable = (scene.cables().iter()).find(|cable| cable.to == (to.module, to.index));
    let from = cable.expect("the cable is there").from;
    let from = PortRef {
        module: from.0,
        output: true,
        index: from.1,
    };
    let (a, b) = (scene.port_position(from).unwrap(), scene.port_position(to).unwrap());
    Point::new((a.x + b.x) * 0.5, (a.y + b.y) * 0.5)
}

/// Takes tile `id` by its header and holds it with its middle on `at`.
fn hold_over(ui: &mut Ui, id: u32, at: Point) {
    let bounds = ui.app().session.scene.module(id).unwrap().bounds();
    let from = (ui.canvas()).to_window(Point::new(bounds.x + 0.4 * bounds.width, bounds.y + 8.0));
    let by = (at - bounds.center()) * ui.canvas().camera.zoom;
    ui.move_to(from);
    ui.press();
    for step in 1..=8 {
        ui.move_to(from + by * (step as f32 / 8.0));
        ui.redraw();
    }
}

/// Holds the filter by its title bar on the cable from the Oscillator to
/// the Amplifier.
fn hold_over_the_cable(ui: &mut Ui) {
    let at = middle_of_cable(ui, input(2, 0));
    aim_title_at(ui, 4, at);
}

/// What letting go would do, as the canvas has it.
fn preview(ui: &Ui) -> Vec<JoinPair> {
    let element = ui.runtime().custom::<CanvasElement>(&View::Canvas.id());
    let canvas = element.expect("the window has a patch canvas").input();
    canvas
        .insert_preview()
        .map_or_else(Vec::new, |offer| offer.pairs.clone())
}

/// What the status line says.
fn said(ui: &Ui) -> String {
    ui.app().alerts.status().to_string()
}

/// Undoes one step.
fn undo(ui: &mut Ui) {
    ui.tap(Key::Character('z'), Modifiers::platform_shortcut());
}

/// True while there is a step to undo.
fn has_step(ui: &Ui) -> bool {
    ui.app().session.edits.history.undo_step().is_some()
}

/// Selects one tile, as a click on it does.
fn select(ui: &mut Ui, ids: &[u32]) {
    ui.send(crate::Message::Canvas(CanvasEvent::Select(ids.to_vec())));
    ui.redraw();
}

/// Presses Shift+J, which a keyboard sends as a capital.
fn press_shift_j(ui: &mut Ui) {
    ui.tap(Key::Character('J'), Modifiers::SHIFT);
    ui.redraw();
}

/// A filter let go on the cable between an Oscillator and an Amplifier goes
/// into it. The Oscillator's other cable stays, and one undo takes back the
/// move and the cables (rules 8 and 10).
#[test]
fn a_drop_on_a_cable_goes_into_it() {
    let mut ui = voice_with_a_filter();
    let (before, place) = (cables(&ui), corner(&ui, 4));
    hold_over_the_cable(&mut ui);
    let shown = preview(&ui);
    assert_eq!(shown.len(), 2, "both sides show while the tile is held");
    assert_eq!(cables(&ui), before, "nothing is wired before the drop");
    ui.release();
    ui.redraw();
    assert_eq!(cables(&ui), [((1, 0), (3, 0)), ((1, 0), (4, 0)), ((4, 0), (2, 0))]);
    assert_eq!(
        said(&ui),
        "Inserted Multimode Filter between Oscillator Out and Amplifier In"
    );
    assert!(ui.app().join.shown.is_none(), "no Join button follows");
    undo(&mut ui);
    assert_eq!(cables(&ui), before);
    assert_eq!(corner(&ui, 4), place);
    assert!(!has_step(&ui), "it was one step");
}

/// The voice of [`voice_with_a_filter`] into an Audio Out, playing into a
/// tape that runs only when it is told to.
fn playing_voice() -> (Ui, kudelma_host_desktop::Tape) {
    let text = patch(
        &[
            (&osc::OSCILLATOR, 0.0, 0.0),
            (&level::AMP, 840.0, 0.0),
            (&io::AUDIO_OUT, 1400.0, 0.0),
            (&filter::SVF, 400.0, 300.0),
        ],
        &[((1, "out"), (2, "in")), ((2, "out"), (3, "in"))],
    );
    let mut app = crate::tests::app_with_text(&text);
    let loaded = crate::Loaded::read(
        EngineConfig::default(),
        false,
        crate::Source::Recovered(Box::new(kudelma_patch::Patch::from_ron(&text).unwrap())),
        &kudelma_patch::NoLibrary,
    );
    let loaded = loaded.unwrap();
    let parts = EngineParts {
        controller: loaded.controller,
        engine: loaded.engine,
        midi: loaded.midi,
        telemetry: loaded.telemetry,
    };
    let tape = crate::tests::start_stepped_engine(&mut app, parts);
    let mut ui = Ui::with_app(app);
    ui.zoom_canvas(0.6);
    ui.centre_on(4);
    (ui, tape)
}

/// The engine swaps its schedule once for the drop, and what is heard has
/// no jump and no gap: no step between two samples is larger than the tone
/// makes by itself, and no cycle of it is missing (rules 12 and 14).
#[test]
fn a_drop_is_one_swap_with_no_jump() {
    let (mut ui, tape) = playing_voice();
    tape.step(9_600);
    hold_over_the_cable(&mut ui);
    tape.step(4_800);
    let swaps = |ui: &Ui| {
        let stats = ui.app().session.controller.stats();
        stats.schedule_swaps.load(std::sync::atomic::Ordering::Acquire)
    };
    let (before, at) = (swaps(&ui), tape.len());
    ui.release();
    ui.redraw();
    tape.step(9_600);
    assert_eq!(cables(&ui).len(), 3);
    assert_eq!(swaps(&ui) - before, 1);

    let heard = tape.left();
    let step = |sound: &[f32]| sound.windows(2).fold(0.0_f32, |step, w| step.max((w[1] - w[0]).abs()));
    let peak = |sound: &[f32]| sound.iter().fold(0.0_f32, |peak, v| peak.max(v.abs()));
    let (steady, after) = (&heard[at - 2_400..at], &heard[at - 1..]);
    assert!(peak(steady) > 0.05, "the patch makes sound");
    assert!(
        step(after) <= step(steady) * 1.1,
        "a step of {} where the tone has {}",
        step(after),
        step(steady)
    );
    // Middle C is 184 frames long at 48 kHz.
    for (index, cycle) in after.as_chunks::<184>().0.iter().enumerate() {
        assert!(peak(cycle) > 0.3 * peak(steady), "a gap in cycle {index}");
    }
}

/// Escape puts the tile back, and leaves the cable and the undo history as
/// they were (rule 11).
#[test]
fn escape_leaves_the_cable_and_the_history() {
    let mut ui = voice_with_a_filter();
    let (before, place) = (cables(&ui), corner(&ui, 4));
    hold_over_the_cable(&mut ui);
    assert_eq!(preview(&ui).len(), 2);
    ui.tap(Key::Escape, Modifiers::NONE);
    ui.redraw();
    assert!(preview(&ui).is_empty());
    ui.release();
    ui.redraw();
    assert_eq!(cables(&ui), before);
    assert_eq!(corner(&ui, 4), place);
    assert!(!has_step(&ui));
}

/// A module that does not fit the cable only moves: nothing shows, and
/// nothing is said of it (rule 6).
#[test]
fn a_module_that_does_not_fit_only_moves() {
    let mut ui = open(
        &[
            (&osc::OSCILLATOR, 0.0, 0.0),
            (&level::AMP, 840.0, 0.0),
            (&osc::OSCILLATOR, 400.0, 300.0),
        ],
        &[((1, "out"), (2, "in"))],
    );
    ui.centre_on(3);
    let before = cables(&ui);
    let at = middle_of_cable(&ui, input(2, 0));
    hold_over(&mut ui, 3, at);
    assert!(preview(&ui).is_empty());
    ui.release();
    ui.redraw();
    assert_eq!(cables(&ui), before);
    assert!(!said(&ui).contains("nsert"));
    undo(&mut ui);
    assert!(!has_step(&ui), "the move was one step");
}

/// A module whose input or output has a cable already is never rewired: only
/// free ports count, on both sides (rule 3).
#[test]
fn a_wired_module_is_left_alone() {
    for wired in [((3, "out"), (4, "in")), ((4, "low_pass"), (3, "in"))] {
        let mut ui = open(
            &[
                (&osc::OSCILLATOR, 0.0, 0.0),
                (&level::AMP, 840.0, 0.0),
                (&level::AMP, 400.0, 900.0),
                (&filter::SVF, 400.0, 300.0),
            ],
            &[((1, "out"), (2, "in")), wired],
        );
        ui.centre_on(4);
        let before = cables(&ui);
        assert_eq!(before.len(), 2);
        hold_over_the_cable(&mut ui);
        assert!(preview(&ui).is_empty(), "{wired:?}");
        ui.release();
        ui.redraw();
        assert_eq!(cables(&ui), before, "{wired:?}");
    }
}

/// Two tiles dragged together go into nothing (rule 5).
#[test]
fn two_tiles_go_into_nothing() {
    let mut ui = voice_with_a_filter();
    let before = cables(&ui);
    select(&mut ui, &[3, 4]);
    hold_over_the_cable(&mut ui);
    assert!(preview(&ui).is_empty());
    ui.release();
    ui.redraw();
    assert_eq!(cables(&ui), before);
}

/// In the far steps a tile is an icon with no ports, so nothing is offered
/// (rule 7), and the keys say why (rule 29).
#[test]
fn zoomed_out_nothing_goes_in() {
    let mut ui = voice_with_a_filter();
    ui.zoom_canvas(kudelma_canvas::INSERT_ZOOM * 0.97);
    ui.centre_on(4);
    let before = cables(&ui);
    hold_over_the_cable(&mut ui);
    assert!(preview(&ui).is_empty());
    ui.release();
    ui.redraw();
    assert_eq!(cables(&ui), before);
    press_shift_j(&mut ui);
    assert_eq!(said(&ui), "Zoom in to insert on a cable");
}

/// A cable that changed while the tile was held stays as it is, and the
/// tile only moves (rule 13).
#[test]
fn a_cable_that_went_is_not_made_again() {
    let mut ui = open(
        &[
            (&osc::OSCILLATOR, 0.0, 0.0),
            (&level::AMP, 840.0, 0.0),
            (&filter::SVF, 400.0, 300.0),
        ],
        &[((1, "out"), (2, "in"))],
    );
    ui.centre_on(3);
    let at = middle_of_cable(&ui, input(2, 0));
    aim_title_at(&mut ui, 3, at);
    assert_eq!(preview(&ui).len(), 2);
    ui.app_mut().canvas_event(CanvasEvent::Disconnect(input(2, 0)));
    ui.release();
    ui.redraw();
    assert!(cables(&ui).is_empty());
}

/// The pitch and the gate of a note go through an Arpeggiator together,
/// whichever of the two cables it is over (rule 15).
#[test]
fn the_parts_of_a_note_go_through_together() {
    let mut ui = open(
        &[
            (&note::CHORD_SEQUENCER, 0.0, 0.0),
            (&voice::ASSIGN, 1400.0, 0.0),
            (&note::ARPEGGIATOR, 700.0, 700.0),
        ],
        &[((1, "pitch"), (2, "pitch")), ((1, "gate"), (2, "gate"))],
    );
    select(&mut ui, &[3]);
    press_shift_j(&mut ui);
    let offer = ui.app().join.shown.clone().expect("the cables take an Arpeggiator");
    assert_eq!(offer.choice.unwrap().count, 1, "two cables of one note are one choice");
    ui.tap(Key::Enter, Modifiers::NONE);
    let made = cables(&ui);
    assert!(made.iter().all(|(from, to)| from.0 == 3 || to.0 == 3), "{made:?}");
    assert_eq!(made.iter().filter(|(_, to)| to.0 == 3).count(), 2);
    assert_eq!(made.iter().filter(|(from, to)| from.0 == 3 && to.0 == 2).count(), 2);
}

/// Shift+J offers the cables the tile fits, nearest first and each with its
/// words. Right goes on, Escape leaves, and Enter inserts with the tile
/// where it is (rules 25 to 28).
#[test]
fn keys_choose_a_cable_and_insert() {
    let mut ui = voice_with_a_filter();
    let (before, place) = (cables(&ui), corner(&ui, 4));
    select(&mut ui, &[4]);
    press_shift_j(&mut ui);
    assert_eq!(
        said(&ui),
        "Oscillator Out to Amplifier In, 1 of 2: through In and Low-pass"
    );
    ui.tap(Key::Right, Modifiers::NONE);
    assert!(said(&ui).starts_with("Oscillator Out to Scope"), "{}", said(&ui));
    ui.tap(Key::Right, Modifiers::NONE);
    assert!(said(&ui).contains("1 of 2"), "the choices go round");
    ui.tap(Key::Escape, Modifiers::NONE);
    assert!(ui.app().join.shown.is_none());
    assert_eq!(cables(&ui), before);
    assert!(!has_step(&ui));

    press_shift_j(&mut ui);
    ui.tap(Key::Enter, Modifiers::NONE);
    assert_eq!(cables(&ui), [((1, 0), (3, 0)), ((1, 0), (4, 0)), ((4, 0), (2, 0))]);
    assert_eq!(corner(&ui, 4), place);
    undo(&mut ui);
    assert_eq!(cables(&ui), before);
    assert!(!has_step(&ui));
}

/// The tile's menu offers what Shift+J does, and with no cable that fits
/// both say so (rules 25 and 29).
#[test]
fn the_tile_menu_asks_too_and_nothing_is_said_plainly() {
    let mut ui = voice_with_a_filter();
    let ask = |ui: &mut Ui, id: u32| {
        let items = ui.app().tile_menu_items(id);
        let item = items.into_iter().find(|(label, _)| label == "Insert on cable…");
        ui.send(item.expect("every tile has the item").1);
        ui.redraw();
    };
    ask(&mut ui, 4);
    assert!(
        ui.app()
            .join
            .shown
            .as_ref()
            .is_some_and(|offer| offer.on_cable == Some(input(2, 0)))
    );
    ui.tap(Key::Escape, Modifiers::NONE);
    ask(&mut ui, 1);
    assert!(ui.app().join.shown.is_none());
    assert_eq!(said(&ui), "No cable to insert on");
}

/// "Insert module…" from a cable lists only what fits, and adds the chosen
/// module into the cable as one undo step (rules 21 to 23).
#[test]
fn the_browser_for_a_cable_adds_and_wires_in_one_step() {
    let mut ui = voice_with_a_filter();
    let before = cables(&ui);
    ui.app_mut().open_insert_browser(input(2, 0), None);
    ui.redraw();
    let browser = ui.app().overlays.browser().expect("the browser opens");
    let model = browser.model();
    assert_eq!(model.name, "Insert between Oscillator Out and Amplifier In");
    let listed = |name: &str| model.rows.iter().any(|row| row.name == name);
    assert!(listed("Multimode Filter"));
    assert!(!listed("Oscillator"));
    assert_eq!(
        model.rows.len(),
        ui.app().modules_for_cable(input(2, 0)).len(),
        "modules only"
    );
    ui.typewrite("svf");
    ui.tap(Key::Enter, Modifiers::NONE);
    ui.redraw();
    let id = *ui.app().session.selection.first().unwrap();
    assert!(id > 4, "a new module");
    assert_eq!(cables(&ui), [((1, 0), (3, 0)), ((1, 0), (id, 0)), ((id, 0), (2, 0))]);
    let scene = &ui.app().session.scene;
    let new = scene.module(id).unwrap().bounds();
    let hits = scene
        .modules()
        .iter()
        .filter(|tile| tile.id != id && tile.bounds().intersects(new));
    assert_eq!(hits.count(), 0, "it lands on no other tile");
    undo(&mut ui);
    assert_eq!(cables(&ui), before);
    assert!(ui.app().session.scene.module(id).is_none());
    assert!(!has_step(&ui));
}

/// A cable that goes while the browser is open gets no module, and the
/// status line says why.
#[test]
fn a_cable_that_went_gets_no_module() {
    let mut ui = voice_with_a_filter();
    ui.app_mut().canvas_event(CanvasEvent::Disconnect(input(2, 0)));
    let tiles = ui.app().session.scene.modules().len();
    ui.app_mut().insert_new(&filter::SVF, input(2, 0), Point::ORIGIN);
    assert_eq!(ui.app().session.scene.modules().len(), tiles);
    assert!(said(&ui).contains("the cable is gone"), "{}", said(&ui));
}

/// A right-click on a cable has "Insert module…" first. One on an output
/// does not have it (rule 21).
#[test]
fn a_cables_menu_has_the_item_first() {
    let mut ui = voice_with_a_filter();
    let labels = |ui: &mut Ui, cable: Option<PortRef>| -> Vec<String> {
        let at = Point::new(300.0, 200.0);
        ui.send(crate::Message::Canvas(CanvasEvent::ProbeMenu {
            output: PortRef {
                module: 1,
                output: true,
                index: 0,
            },
            input: cable,
            world: at,
            at,
            area: kudelma_ui_core::Rect::new(Point::ORIGIN, kudelma_ui_core::Size::new(800.0, 600.0)),
        }));
        let model = ui.app().menu_model().unwrap();
        model.items.iter().map(|item| item.label.clone()).collect()
    };
    assert_eq!(
        labels(&mut ui, Some(input(2, 0))),
        ["Insert module…", "Add scope", "Add meter"]
    );
    assert_eq!(labels(&mut ui, None), ["Add scope", "Add meter"]);

    labels(&mut ui, Some(input(2, 0)));
    let item = ui.app().menu_model().unwrap().items[0].message.clone();
    ui.send(item.expect("the item can be chosen"));
    ui.redraw();
    let browser = ui.app().overlays.browser().expect("the browser opens");
    assert_eq!(browser.cable(), Some(input(2, 0)));
}

/// By keys alone: C, the connected input, Insert module…, a name, and Enter
/// put a new module into the cable, in one undo step (rules 21 to 23).
#[test]
fn keys_alone_add_a_module_into_a_cable() {
    let mut ui = voice_with_a_filter();
    let before = cables(&ui);
    select(&mut ui, &[2]);
    ui.tap(Key::Character('c'), Modifiers::NONE);
    for name in ["Amplifier In (input)", "Insert module…"] {
        let model = ui.app().menu_model().unwrap();
        let at = model.items.iter().position(|row| row.label == name);
        for _ in 0..at.unwrap_or_else(|| panic!("{name}: {model:?}")) {
            ui.tap(Key::Down, Modifiers::NONE);
        }
        ui.tap(Key::Enter, Modifiers::NONE);
    }
    ui.redraw();
    assert!(ui.app().overlays.cable_menu().is_none(), "the list closes");
    let browser = ui.app().overlays.browser().expect("the browser opens");
    assert_eq!(browser.cable(), Some(input(2, 0)));
    ui.typewrite("svf");
    ui.tap(Key::Enter, Modifiers::NONE);
    ui.redraw();
    let id = *ui.app().session.selection.first().unwrap();
    assert_eq!(cables(&ui), [((1, 0), (3, 0)), ((1, 0), (id, 0)), ((id, 0), (2, 0))]);
    undo(&mut ui);
    assert_eq!(cables(&ui), before);
    assert!(!has_step(&ui));
}

/// A tile that is flicked on past the cable and let go before the next
/// frame is drawn goes into nothing: only the place of the drop counts.
#[test]
fn a_flick_past_the_cable_goes_into_nothing() {
    let mut ui = voice_with_a_filter();
    let before = cables(&ui);
    let bounds = ui.app().session.scene.module(4).unwrap().bounds();
    let start = (ui.canvas()).to_window(Point::new(bounds.x + 0.4 * bounds.width, bounds.y + 8.0));
    hold_over_the_cable(&mut ui);
    assert_eq!(preview(&ui).len(), 2);
    ui.move_to(Point::new(start.x, start.y + 60.0));
    ui.release();
    ui.redraw();
    assert_eq!(cables(&ui), before);
}

/// With two cables under the tile, the one nearest to the pointer shows,
/// and it is the one the tile goes into (rule 1). Here the cable to the
/// Scope runs above the one to the Amplifier.
#[test]
fn of_two_cables_the_nearest_to_the_pointer_wins() {
    let two_cables = || {
        let mut ui = open(
            &[
                (&osc::OSCILLATOR, 0.0, 0.0),
                (&level::AMP, 840.0, 0.0),
                (&display::SCOPE, 840.0, -400.0),
                (&filter::SVF, 400.0, 300.0),
            ],
            &[((1, "out"), (2, "in")), ((1, "out"), (3, "in"))],
        );
        ui.centre_on(4);
        ui
    };
    // Held with its middle on the lower cable, its title bar, and so the
    // pointer, is nearer to the upper one.
    let mut ui = two_cables();
    let at = middle_of_cable(&ui, input(2, 0));
    hold_over(&mut ui, 4, at);
    assert_eq!(preview(&ui)[1].to, 3);
    ui.release();
    ui.redraw();
    assert_eq!(cables(&ui), [((1, 0), (2, 0)), ((1, 0), (4, 0)), ((4, 0), (3, 0))]);
    // With the pointer on the lower cable, that one wins.
    let mut ui = two_cables();
    hold_over_the_cable(&mut ui);
    assert_eq!(preview(&ui)[1].to, 2);
}

/// Where another tile covers the cable, the player does not see it there,
/// so a tile dropped on that one goes into nothing (rule 1).
#[test]
fn a_covered_cable_takes_nothing() {
    let mut ui = open(
        &[
            (&osc::OSCILLATOR, 0.0, 0.0),
            (&level::AMP, 840.0, 0.0),
            (&filter::LADDER, 400.0, -120.0),
            (&filter::SVF, 400.0, 400.0),
        ],
        &[((1, "out"), (2, "in"))],
    );
    ui.centre_on(4);
    let before = cables(&ui);
    let covered = ui.app().session.scene.module(3).unwrap().bounds();
    assert!(covered.contains(middle_of_cable(&ui, input(2, 0))));
    let over = ui.app().session.scene.module(4).unwrap().bounds();
    let at = Point::new(covered.center_x(), middle_of_cable(&ui, input(2, 0)).y);
    assert!(over.width <= covered.width, "no part of the cable shows beside it");
    hold_over(&mut ui, 4, at);
    assert!(preview(&ui).is_empty());
    ui.release();
    ui.redraw();
    assert_eq!(cables(&ui), before);
}

/// A cable that is in a feedback loop already takes a module. One whose
/// new cables would close a loop that is not there takes nothing (rule 18).
#[test]
fn only_a_new_loop_is_refused() {
    // Amplifier 1 into Amplifier 2 and back: a loop.
    let modules: [Placed; 3] = [
        (&level::AMP, 0.0, 0.0),
        (&level::AMP, 840.0, 0.0),
        (&filter::SVF, 400.0, 300.0),
    ];
    let ui = open(&modules, &[((1, "out"), (2, "in")), ((2, "out"), (1, "in"))]);
    assert_eq!(ui.app().insert_check(3, input(2, 0)).len(), 2);
    // The filter's Band-pass feeds the Amplifier that the cable leaves, so
    // the cable into the filter would close a loop.
    let ui = open(&modules, &[((1, "out"), (2, "in")), ((3, "band_pass"), (1, "level"))]);
    assert!(ui.app().insert_check(3, input(2, 0)).is_empty());
}

/// Inside a sub-patch, a cable from one of its ports is a record of the
/// level, not of the graph. A module goes into it the same way, and undo
/// brings the record back (rule 20).
#[test]
fn a_cable_from_a_sub_patch_port_takes_a_module() {
    let mut ui = Ui::open("synth-voice.ron");
    ui.send(crate::Message::OpenLevel(kudelma_patch::ModulePath::top(2)));
    ui.redraw();
    let graph_has = |ui: &Ui, id: u32| {
        let graph = ui.app().session.controller.graph();
        graph.node(kudelma_core::ModuleId(id)).is_some()
    };
    let found = (ui.app().session.scene.cables().iter())
        .filter(|cable| !graph_has(&ui, cable.from.0) || !graph_has(&ui, cable.to.0))
        .map(|cable| input(cable.to.0, cable.to.1))
        .find_map(|to| Some((to, *ui.app().modules_for_cable(to).first()?)));
    let (to, module) = found.expect("a cable at a port takes some module");
    let before = cables(&ui);
    ui.app_mut().insert_new(module, to, Point::ORIGIN);
    let id = *ui.app().session.selection.first().unwrap();
    let made = cables(&ui);
    let old = *before.iter().find(|(_, into)| *into == (to.module, to.index)).unwrap();
    assert!(!made.contains(&old), "the direct cable is gone: {made:?}");
    assert!(before.iter().all(|cable| *cable == old || made.contains(cable)));
    let new: Vec<Ends> = made.iter().filter(|cable| !before.contains(cable)).copied().collect();
    assert_eq!(new.len(), 2, "{}: {new:?}", said(&ui));
    assert!(new.iter().any(|(from, into)| *from == old.0 && into.0 == id), "{new:?}");
    assert!(new.iter().any(|(from, into)| from.0 == id && *into == old.1), "{new:?}");
    undo(&mut ui);
    assert_eq!(cables(&ui), before);
}

/// Holds tile `id` by its title bar, with the pointer exactly on `at`, as a
/// player does who aims the title at the cable.
fn aim_title_at(ui: &mut Ui, id: u32, at: Point) {
    let bounds = ui.app().session.scene.module(id).unwrap().bounds();
    let from = Point::new(bounds.x + 0.4 * bounds.width, bounds.y + 12.0);
    let by = (at - from) * ui.canvas().camera.zoom;
    let from = ui.canvas().to_window(from);
    ui.move_to(from);
    ui.press();
    for step in 1..=8 {
        ui.move_to(from + by * (step as f32 / 8.0));
        ui.redraw();
    }
}

/// The Subtractive patch with a Delay, tile 50, below it: what a player has
/// after adding one.
fn subtractive_with_a_delay() -> Ui {
    let delay = kudelma_modules::fx::delay::DELAY.kind();
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../patch-library/patches/subtractive.ron"
    );
    let text = std::fs::read_to_string(path).unwrap();
    let added =
        format!("modules: [PatchModule(id: 50, kind: \"{delay}\", label: None, position: Some((1400.0, 1000.0))),");
    let mut ui = Ui::with_app(crate::tests::app_with_text(&text.replacen("modules: [", &added, 1)));
    ui.resize(1440.0, 900.0);
    ui.zoom_canvas(kudelma_canvas::DEFAULT_ZOOM);
    ui.centre_on(50);
    ui
}

/// Aims the Delay's title bar at the cable into `to`, and lets go: it goes
/// into that cable.
fn goes_into_by_its_title(to: PortRef) {
    let mut ui = subtractive_with_a_delay();
    let before = cables(&ui);
    let old = *before.iter().find(|(_, into)| *into == (to.module, to.index)).unwrap();
    let at = middle_of_cable(&ui, to);
    aim_title_at(&mut ui, 50, at);
    assert_eq!(preview(&ui).len(), 2);
    ui.release();
    ui.redraw();
    let made = cables(&ui);
    assert!(!made.contains(&old));
    assert!(
        made.contains(&(old.0, (50, 0))) && made.contains(&((50, 0), old.1)),
        "{made:?}"
    );
}

/// A tile held by its title bar goes into the cable that the pointer is on,
/// though the cable then runs under its top edge (rule 1). The cable from
/// the Saw to the filter is long.
#[test]
fn a_title_bar_on_a_long_cable_is_enough() {
    goes_into_by_its_title(input(4, 0));
}

/// The same between the Amplifier and Audio Out, which stand nearer to each
/// other than the Delay is wide (rule 1).
#[test]
fn a_tile_wider_than_the_gap_goes_in_by_its_title() {
    goes_into_by_its_title(input(9, 0));
}

/// The same with a narrow tile between two near tiles, where the cable is
/// short (rule 1).
#[test]
fn a_title_bar_on_a_short_cable_is_enough() {
    let mut ui = open(
        &[
            (&osc::OSCILLATOR, 0.0, 0.0),
            (&level::AMP, 300.0, 0.0),
            (&filter::SVF, 100.0, 500.0),
        ],
        &[((1, "out"), (2, "in"))],
    );
    ui.centre_on(3);
    let at = middle_of_cable(&ui, input(2, 0));
    aim_title_at(&mut ui, 3, at);
    assert_eq!(preview(&ui).len(), 2);
}

/// A drag is offered as far out as tiles are drawn with their ports (rule 7).
#[test]
fn a_drag_is_offered_at_every_zoom_that_shows_tiles() {
    let mut ui = voice_with_a_filter();
    ui.zoom_canvas(kudelma_canvas::INSERT_ZOOM * 1.03);
    ui.centre_on(4);
    hold_over_the_cable(&mut ui);
    assert_eq!(preview(&ui).len(), 2);
    ui.release();
    ui.redraw();
    assert!(said(&ui).starts_with("Inserted"), "{}", said(&ui));
}

/// Shift+J is offered as far out as a drag is, since its words name the
/// ports (rule 7), and its offer stays there until it is used.
#[test]
fn the_keys_are_offered_at_every_zoom_that_shows_tiles() {
    let mut ui = voice_with_a_filter();
    ui.zoom_canvas(kudelma_canvas::INSERT_ZOOM * 1.03);
    ui.centre_on(4);
    select(&mut ui, &[4]);
    press_shift_j(&mut ui);
    assert!(said(&ui).contains("through In and Low-pass"), "{}", said(&ui));
    ui.tap(Key::Enter, Modifiers::NONE);
    ui.redraw();
    assert!(said(&ui).starts_with("Inserted"), "{}", said(&ui));
}
