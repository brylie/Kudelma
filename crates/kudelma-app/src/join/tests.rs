//! Tests of joining two modules (`docs/design/join.md`), through the
//! window: where the pointer rests, what a press and a key do, and the
//! cables that come of it.

use crate::canvas::{CanvasElement, View};
use crate::ui_test::{Input, Ui};
use kudelma_canvas::{CanvasInput, PortRef};
use kudelma_core::ModuleDescriptor;
use kudelma_modules::{mix, note, osc, structure, voice};
use kudelma_style::tile::GRID;
use kudelma_ui_core::{Key, Modifiers, Point, PointerButton, PointerEvent, Rect};
use std::fmt::Write;
use std::time::Duration;

/// The rest that opens the suggestion, with a little to spare.
const REST: Duration = Duration::from_millis(520);

/// One module of a test's patch, with its corner in the world.
type Placed = (&'static ModuleDescriptor, f32, f32);

/// A patch of these modules, numbered from 1, with no cables.
fn text(modules: &[Placed]) -> String {
    let mut lines = String::new();
    for (index, (module, x, y)) in modules.iter().enumerate() {
        let (id, kind) = (index + 1, module.kind());
        writeln!(
            lines,
            "PatchModule(id: {id}, kind: \"{kind}\", position: Some(({x:?}, {y:?}))),"
        )
        .unwrap();
    }
    format!("Patch(version: 1, modules: [{lines}], cables: [])")
}

/// The window with these modules and no cables, the first in its middle.
fn open(modules: &[Placed]) -> Ui {
    let mut ui = Ui::with_app(crate::tests::app_with_text(&text(modules)));
    ui.zoom_canvas(0.7);
    ui.centre_on(1);
    ui
}

/// Where a module placed `units` grid steps to the right of `module` starts.
fn after(module: &'static ModuleDescriptor, units: f32) -> f32 {
    let app = crate::tests::app_with_text(&text(&[(module, 0.0, 0.0)]));
    app.session.scene.module(1).unwrap().bounds().width + units * GRID
}

/// Modules in a row, each `units` grid steps after the one before.
fn row(modules: &[&'static ModuleDescriptor], units: f32) -> Vec<Placed> {
    let mut x = 0.0;
    modules
        .iter()
        .map(|module| {
            let placed = (*module, x, 0.0);
            x += after(module, units);
            placed
        })
        .collect()
}

/// The middle of the gap between two tiles, `down` below the higher edge
/// both share, in the window.
fn gap(ui: &mut Ui, left: u32, right: u32, down: f32) -> Point {
    let scene = &ui.app().session.scene;
    let (l, r) = (
        scene.module(left).unwrap().bounds(),
        scene.module(right).unwrap().bounds(),
    );
    let world = Point::new((l.x + l.width + r.x) * 0.5, l.y.max(r.y) + down);
    ui.canvas().to_window(world)
}

/// Rests the pointer at `at` for as long as it takes.
fn rest(ui: &mut Ui, at: Point) {
    ui.move_to(at);
    ui.wake_after(REST);
    ui.redraw();
}

/// Rests in the gap between two tiles, near their top.
fn rest_between(ui: &mut Ui, left: u32, right: u32) {
    ui.centre_on(left);
    let at = gap(ui, left, right, 10.0);
    rest(ui, at);
}

/// Where the Join button is in the window, while it shows.
fn button(ui: &mut Ui) -> Option<Rect> {
    ui.lay_out_panels();
    let id = View::Canvas.id();
    let bounds = ui.runtime().bounds(&id)?;
    canvas(ui).join_button(bounds)
}

/// The canvas's input state in the window.
fn canvas(ui: &Ui) -> &CanvasInput {
    let element = ui.runtime().custom::<CanvasElement>(&View::Canvas.id());
    element.expect("the window has a patch canvas").input()
}

/// Clicks Join.
fn click_join(ui: &mut Ui) {
    let at = button(ui).expect("the suggestion shows").center();
    ui.move_to(at);
    ui.press();
    ui.release();
    ui.redraw();
}

/// A suggestion: the module that sends, the one that takes, and the cables.
type Offered = (u32, u32, Vec<(usize, usize)>);

/// The cables the suggestion shows.
fn shown(ui: &Ui) -> Option<Offered> {
    match ui.app().join.shown.as_ref()?.pairs.as_slice() {
        [pair] => Some((pair.from, pair.to, pair.cables.clone())),
        pairs => panic!("{pairs:?} is not one pair"),
    }
}

/// The cables of the level shown, as ends.
fn cables(ui: &Ui) -> Vec<((u32, usize), (u32, usize))> {
    let mut cables: Vec<_> = (ui.app().session.scene.cables().iter())
        .map(|cable| (cable.from, cable.to))
        .collect();
    cables.sort_unstable();
    cables
}

/// Selects a tile, as a click on it does.
fn select(ui: &mut Ui, ids: &[u32]) {
    let select = kudelma_canvas::CanvasEvent::Select(ids.to_vec());
    ui.send(crate::Message::Canvas(select));
    ui.redraw();
}

/// Presses J.
fn press_j(ui: &mut Ui) {
    ui.tap(Key::Character('j'), Modifiers::NONE);
    ui.redraw();
}

/// Undoes one step.
fn undo(ui: &mut Ui) {
    ui.tap(Key::Character('z'), Modifiers::platform_shortcut());
}

/// Two clicks on Join wire a Chord Sequencer, an Arpeggiator, and a Voice
/// Assigner in a row, with six cables: the ones that were dashed. Each
/// click is one undo step.
#[test]
fn two_clicks_wire_three_modules_in_a_row() {
    let modules = [&note::CHORD_SEQUENCER, &note::ARPEGGIATOR, &voice::ASSIGN];
    let mut ui = open(&row(&modules, 2.0));
    rest_between(&mut ui, 1, 2);
    let (from, to, first) = shown(&ui).expect("the gap offers a join");
    assert_eq!((from, to, first.len()), (1, 2, 3));
    assert!(cables(&ui).is_empty(), "nothing is wired before the click");
    click_join(&mut ui);
    let made: Vec<_> = first.iter().map(|&(output, input)| ((1, output), (2, input))).collect();
    assert_eq!(cables(&ui), made);
    assert_eq!(
        ui.app().alerts.status(),
        "Joined Chord Sequencer to Arpeggiator: Pitch, Gate, Velocity"
    );

    rest_between(&mut ui, 2, 3);
    click_join(&mut ui);
    assert_eq!(cables(&ui).len(), 6);
    undo(&mut ui);
    assert_eq!(cables(&ui).len(), 3);
    undo(&mut ui);
    assert!(cables(&ui).is_empty());
}

/// The gap, J, and the tile's menu offer the same cables.
#[test]
fn every_way_in_offers_the_same_cables() {
    let mut ui = open(&row(&[&note::CHORD_SEQUENCER, &note::ARPEGGIATOR], 2.0));
    rest_between(&mut ui, 1, 2);
    let by_gap = shown(&ui).expect("the gap offers a join");
    ui.tap(Key::Escape, Modifiers::NONE);
    assert_eq!(shown(&ui), None);
    select(&mut ui, &[1]);
    press_j(&mut ui);
    assert_eq!(shown(&ui).as_ref(), Some(&by_gap));
    ui.tap(Key::Escape, Modifiers::NONE);
    let items = ui.app().tile_menu_items(2);
    let (_, join) = items.into_iter().find(|(label, _)| label == "Join…").unwrap();
    ui.send(join);
    ui.redraw();
    assert_eq!(shown(&ui).as_ref(), Some(&by_gap));
}

/// J, Right, and Enter join the second choice. Escape leaves the patch and
/// the history as they were, with the tile still selected. Each choice is
/// said.
#[test]
fn keys_choose_and_join() {
    let mut modules = row(&[&note::CHORD_SEQUENCER, &note::ARPEGGIATOR], 2.0);
    let far = after(&note::CHORD_SEQUENCER, 2.0) + after(&note::ARPEGGIATOR, 9.0);
    modules.push((&voice::ASSIGN, far, 0.0));
    let mut ui = open(&modules);
    select(&mut ui, &[1]);
    press_j(&mut ui);
    let said = |ui: &Ui| ui.app().alerts.status().to_string();
    assert_eq!(said(&ui), "Arpeggiator, 1 of 2: Pitch, Gate, Velocity");
    ui.tap(Key::Right, Modifiers::NONE);
    assert_eq!(said(&ui), "Voice Assigner, 2 of 2: Pitch, Gate, Velocity");
    ui.tap(Key::Escape, Modifiers::NONE);
    assert_eq!(shown(&ui), None);
    assert!(ui.app().session.selection.iter().eq(&[1]));
    assert!(cables(&ui).is_empty());
    assert!(ui.app().session.edits.history.undo_step().is_none());

    press_j(&mut ui);
    ui.tap(Key::Right, Modifiers::NONE);
    ui.tap(Key::Enter, Modifiers::NONE);
    let cables = cables(&ui);
    assert_eq!(cables.len(), 3);
    assert!(cables.iter().all(|(from, to)| (from.0, to.0) == (1, 3)));
}

/// With nothing that fits, J says so and wires nothing.
#[test]
fn j_with_nothing_to_join_says_so() {
    let mut ui = open(&[(&note::CHORD_SEQUENCER, 0.0, 0.0)]);
    select(&mut ui, &[1]);
    press_j(&mut ui);
    assert_eq!(shown(&ui), None);
    assert_eq!(ui.app().alerts.status(), "Nothing to join");
}

/// Nothing shows at 7 grid steps, nor with a tile between.
#[test]
fn a_far_or_filled_gap_offers_nothing() {
    let pair = [&note::CHORD_SEQUENCER, &note::ARPEGGIATOR];
    let mut ui = open(&row(&pair, 6.0));
    rest_between(&mut ui, 1, 2);
    assert!(shown(&ui).is_some(), "6 steps are near enough");
    let mut ui = open(&row(&pair, 7.0));
    rest_between(&mut ui, 1, 2);
    assert_eq!(shown(&ui), None);
}

/// One input of the set with a cable already: nothing is offered.
#[test]
fn a_taken_input_offers_nothing() {
    let mut ui = open(&row(&[&note::CHORD_SEQUENCER, &note::ARPEGGIATOR], 2.0));
    rest_between(&mut ui, 1, 2);
    click_join(&mut ui);
    undo(&mut ui);
    let (output, input) = (ui.app().join_check(1, 2)[1]).to_owned();
    let port = |module, output, index| PortRef { module, output, index };
    ui.send(crate::Message::Canvas(kudelma_canvas::CanvasEvent::Connect {
        from: port(1, true, output),
        to: port(2, false, input),
    }));
    ui.move_to(Point::new(4.0, 4.0));
    rest_between(&mut ui, 1, 2);
    assert_eq!(shown(&ui), None);
    assert_eq!(cables(&ui).len(), 1);
}

/// A rest with a button held, or one cut short by a pan, shows nothing.
#[test]
fn a_drag_or_a_pan_shows_nothing() {
    let mut ui = open(&row(&[&note::CHORD_SEQUENCER, &note::ARPEGGIATOR], 2.0));
    let at = gap(&mut ui, 1, 2, 10.0);
    ui.move_to(at);
    ui.press();
    ui.wake_after(REST);
    ui.redraw();
    assert_eq!(shown(&ui), None);
    ui.release();
    ui.move_to(Point::new(4.0, 4.0));

    // A small pan 400 ms into the wait, with the gap still under the
    // pointer: the wait starts again.
    ui.move_to(at);
    ui.wake_after(Duration::from_millis(400));
    let pan = kudelma_ui_core::ScrollDelta::Pixels { x: 0.0, y: 6.0 };
    ui.step(&[Input::pointer(PointerEvent::Scrolled(pan))]);
    ui.wake_after(Duration::from_millis(200));
    ui.redraw();
    assert_eq!(shown(&ui), None, "600 ms after the move, and 200 ms after the pan");
    ui.wake_after(REST);
    ui.redraw();
    assert!(shown(&ui).is_some(), "the view has been still for long enough");
}

/// A third Oscillator goes into In 3 of a Mixer.
#[test]
fn a_mixer_takes_the_next_free_channel() {
    let mut ui = open(&row(&[&osc::OSCILLATOR, &mix::MIXER], 2.0));
    for channel in 0..3 {
        assert_eq!(
            ui.app()
                .join_check(1, 2)
                .iter()
                .map(|cable| cable.1)
                .collect::<Vec<_>>(),
            [ui.app()
                .session
                .controller
                .graph()
                .node(kudelma_core::ModuleId(2))
                .unwrap()
                .descriptor
                .inputs
                .iter()
                .position(|port| port.name == format!("in{}", channel + 1))
                .unwrap()]
        );
        rest_between(&mut ui, 1, 2);
        click_join(&mut ui);
        ui.move_to(Point::new(4.0, 4.0));
    }
    assert_eq!(cables(&ui).len(), 3);
}

/// A screen reader finds the button by a name that says what it does, and
/// a Click on it joins.
#[test]
fn a_reader_finds_the_button_and_joins() {
    let mut ui = open(&row(&[&note::CHORD_SEQUENCER, &note::ARPEGGIATOR], 2.0));
    ui.reader_starts();
    select(&mut ui, &[1]);
    press_j(&mut ui);
    let name = "Join Chord Sequencer to Arpeggiator: Pitch, Gate, Velocity";
    assert!(ui.a11y_tree().node(name).offers(accesskit::Action::Click));
    let node = ui.node_of(&super::join_id());
    let click = accesskit::ActionRequest {
        action: accesskit::Action::Click,
        target_tree: accesskit::TreeId::ROOT,
        target_node: node,
        data: None,
    };
    ui.accessibility(kudelma_ui::AccessEvent::Action(click));
    ui.redraw();
    assert_eq!(cables(&ui).len(), 3);
    assert_eq!(shown(&ui), None);
}

/// A sub-patch's jacks mean what the ports behind them mean, so a Synth
/// voice takes a note, and its cables come and go as one step.
#[test]
fn a_sub_patch_takes_a_note() {
    let mut ui = Ui::open("synth-voice.ron");
    let before = cables(&ui);
    let notes: Vec<_> = before
        .iter()
        .filter(|(from, to)| (from.0, to.0) == (1, 2))
        .copied()
        .collect();
    assert_eq!(notes.len(), 3);
    for &(_, to) in &notes {
        ui.send(crate::Message::Canvas(kudelma_canvas::CanvasEvent::Disconnect(
            PortRef {
                module: to.0,
                output: false,
                index: to.1,
            },
        )));
    }
    assert_eq!(cables(&ui).len(), before.len() - 3);
    select(&mut ui, &[1]);
    press_j(&mut ui);
    let (from, to, offered) = shown(&ui).expect("the Synth voice takes a note");
    assert_eq!((from, to, offered.len()), (1, 2, 3));
    ui.tap(Key::Enter, Modifiers::NONE);
    assert_eq!(cables(&ui), before);
    undo(&mut ui);
    assert_eq!(cables(&ui).len(), before.len() - 3);
}

/// The built-in sub-patches with these names beside each other, and the
/// cables a join from the first to the second would make, by label.
fn built_in_join(from: &str, to: &str) -> Vec<(String, String)> {
    let mut app = crate::tests::app_with_text("Patch(version: 1)");
    let mut ids = Vec::new();
    for (name, x) in [(from, 0.0), (to, 1000.0)] {
        let builtin = crate::builtin::ALL.iter().find(|b| b.name == name).unwrap();
        app.insert_builtin(builtin, kudelma_canvas::BrowserPlacement::Pointer(Point::new(x, 0.0)));
        ids.extend(app.session.selection.iter().copied());
    }
    let label = |id: u32, output: bool, index: usize| {
        let tile = app.session.scene.module(id).unwrap();
        let ports = if output { &tile.outputs } else { &tile.inputs };
        ports[index].label.to_string()
    };
    app.join_check(ids[0], ids[1])
        .into_iter()
        .map(|(output, input)| (label(ids[0], true, output), label(ids[1], false, input)))
        .collect()
}

/// A sub-patch that sends a pitch and a gate sends a note, whatever is
/// behind them. Its trigger is no part of one.
#[test]
fn a_melody_sub_patch_plays_a_voice() {
    let pair = |name: &str| (name.to_string(), name.to_string());
    for melody in ["Scale melody", "Changing melody"] {
        assert_eq!(built_in_join(melody, "Synth voice"), [pair("Pitch"), pair("Gate")]);
    }
}

/// A sub-patch with a pitch input and no gate follows a note and does not
/// play it, so its name alone offers nothing. With a gate it plays.
#[test]
fn a_pitch_alone_is_not_a_note() {
    let offered = |second: &str| {
        let (sender, input) = (note::CHORD_SEQUENCER.kind(), structure::INPUT.kind());
        let add = kudelma_modules::math::ADD.kind();
        let app = crate::tests::app_with_text(&format!(
            r#"Patch(version: 1, subpatches: {{"follower": SubPatch(
                modules: [
                    PatchModule(id: 1, kind: "{input}", label: Some("pitch")),
                    PatchModule(id: 2, kind: "{input}", label: Some("{second}")),
                    PatchModule(id: 3, kind: "{add}"),
                ],
                cables: [
                    PatchCable(from: (1, "out"), to: (3, "a")),
                    PatchCable(from: (2, "out"), to: (3, "b")),
                ],
            )}}, modules: [
                PatchModule(id: 1, kind: "{sender}"),
                PatchModule(id: 2, kind: "{subpatch}", subpatch: Some("follower")),
            ])"#,
            subpatch = kudelma_patch::SUBPATCH_KIND,
        ));
        app.join_check(1, 2).len()
    };
    assert_eq!(offered("amount"), 0);
    assert_eq!(offered("gate"), 2);
}

/// Cables that would close a loop are not offered.
#[test]
fn a_loop_is_not_offered() {
    let mut ui = open(&row(&[&note::ARPEGGIATOR, &note::ARPEGGIATOR], 2.0));
    assert_eq!(ui.app().join_check(1, 2).len(), 3);
    rest_between(&mut ui, 1, 2);
    click_join(&mut ui);
    assert!(ui.app().join_check(2, 1).is_empty());
}

/// Of two tiles at the right, the height of the pointer chooses.
#[test]
fn the_pointers_height_chooses_the_tile() {
    let x = after(&note::CHORD_SEQUENCER, 2.0);
    let app = crate::tests::app_with_text(&text(&[(&note::CHORD_SEQUENCER, 0.0, 0.0), (&voice::ASSIGN, x, 0.0)]));
    let height = |id| app.session.scene.module(id).unwrap().bounds().height;
    // The second starts just under the first, inside the left tile's height.
    let down = (height(1) * 0.5 / GRID).floor() * GRID;
    let mut ui = open(&[
        (&note::CHORD_SEQUENCER, 0.0, 0.0),
        (&voice::ASSIGN, x, down - height(2) - GRID),
        (&note::ARPEGGIATOR, x, down),
    ]);
    rest_between(&mut ui, 1, 2);
    assert_eq!(shown(&ui).map(|(from, to, _)| (from, to)), Some((1, 2)));
    rest_between(&mut ui, 1, 3);
    assert_eq!(shown(&ui).map(|(from, to, _)| (from, to)), Some((1, 3)));
}

/// While the suggestion shows, a jack beside the gap still starts a cable,
/// and a press on empty canvas joins nothing.
#[test]
fn only_a_press_on_join_joins() {
    let mut ui = open(&row(&[&note::CHORD_SEQUENCER, &note::ARPEGGIATOR], 4.0));
    rest_between(&mut ui, 1, 2);
    assert!(shown(&ui).is_some());
    ui.press();
    ui.release();
    assert_eq!(shown(&ui), None);
    assert!(cables(&ui).is_empty());

    let from = ui.output(1, "gate");
    let to = ui.input(2, "gate");
    rest(&mut ui, from);
    assert_eq!(shown(&ui), None, "a jack comes before the gap");
    ui.drag(from, to, 6);
    assert_eq!(cables(&ui).len(), 1);
}

/// A rest on a cable that crosses the gap keeps the cable's own hover
/// text, and offers no join.
#[test]
fn a_cable_in_the_gap_comes_first() {
    let mut modules = row(&[&note::CHORD_SEQUENCER, &note::ARPEGGIATOR], 4.0);
    let far = after(&note::CHORD_SEQUENCER, 4.0) + after(&note::ARPEGGIATOR, 9.0);
    modules.push((&voice::ASSIGN, far, 0.0));
    let mut ui = open(&modules);
    let cable = ui.app().join_check(1, 3)[1];
    let port = |module, output, index| PortRef { module, output, index };
    ui.send(crate::Message::Canvas(kudelma_canvas::CanvasEvent::Connect {
        from: port(1, true, cable.0),
        to: port(3, false, cable.1),
    }));
    rest_between(&mut ui, 1, 2);
    assert!(shown(&ui).is_some(), "the gap still offers a join beside the cable");
    let end = ui.app().session.scene.port_position(port(1, true, cable.0)).unwrap();
    // The cable leaves its jack level, so it is somewhere just under it in
    // the middle of the gap.
    let on_cable = (-10..=60).filter(|step| {
        let world = Point::new(end.x + 2.0 * GRID, end.y + *step as f32 * 2.0);
        let at = ui.canvas().to_window(world);
        ui.move_to(Point::new(4.0, 4.0));
        rest(&mut ui, at);
        shown(&ui).is_none()
    });
    let on_cable = on_cable.collect::<Vec<_>>();
    assert!(!on_cable.is_empty(), "a rest on the cable offers no join");
    // A right-click there is the cable's, with its probe menu.
    let step = on_cable[on_cable.len() / 2];
    let world = Point::new(end.x + 2.0 * GRID, end.y + step as f32 * 2.0);
    let at = ui.canvas().to_window(world);
    ui.move_to(at);
    ui.step(&[Input::pointer(PointerEvent::Pressed(PointerButton::Right))]);
    let log = ui.step(&[Input::pointer(PointerEvent::Released(PointerButton::Right))]);
    let probe = |message: &crate::Message| {
        matches!(
            message,
            crate::Message::Canvas(kudelma_canvas::CanvasEvent::ProbeMenu { .. })
        )
    };
    assert!(log.iter().any(probe), "{log:?}");
}

/// A tile between two others hides the gap.
#[test]
fn a_tile_between_hides_the_gap() {
    let x = after(&note::CHORD_SEQUENCER, 6.0);
    let mut ui = open(&[
        (&note::CHORD_SEQUENCER, 0.0, 0.0),
        (&note::ARPEGGIATOR, x, 0.0),
        (&osc::OSCILLATOR, x - 3.0 * GRID, 2.0 * GRID),
    ]);
    ui.centre_on(1);
    let at = gap(&mut ui, 1, 2, 10.0);
    rest(&mut ui, at);
    assert_eq!(shown(&ui), None);
}

/// A hand that drifts a little keeps the suggestion, and one that leaves
/// loses it. A press let go away from the button joins nothing.
#[test]
fn the_suggestion_stays_near_the_pointer() {
    let mut ui = open(&row(&[&note::CHORD_SEQUENCER, &note::ARPEGGIATOR], 2.0));
    rest_between(&mut ui, 1, 2);
    let button = button(&mut ui).unwrap();
    let beside = |by: f32| Point::new(button.x + button.width + by, button.center().y);
    ui.move_to(beside(15.0));
    assert!(shown(&ui).is_some(), "15 px away is near");
    ui.move_to(button.center());
    ui.press();
    ui.move_to(beside(15.0));
    ui.release();
    assert!(cables(&ui).is_empty(), "let go away from the button");
    ui.move_to(beside(60.0));
    assert_eq!(shown(&ui), None);
}

/// The button keeps its size at every zoom. Where the names of the ports
/// cannot be read nothing is offered, J says what to do, and a suggestion
/// that shows goes.
#[test]
fn zoomed_out_nothing_is_offered() {
    let mut ui = open(&row(&[&note::CHORD_SEQUENCER, &note::ARPEGGIATOR], 2.0));
    select(&mut ui, &[1]);
    let size = |ui: &mut Ui| {
        press_j(ui);
        let size = button(ui).map(|rect| rect.size());
        ui.tap(Key::Escape, Modifiers::NONE);
        size.expect("J offers a join")
    };
    let near = size(&mut ui);
    ui.zoom_canvas(1.2);
    assert_eq!(size(&mut ui), near);
    press_j(&mut ui);
    assert!(shown(&ui).is_some());
    ui.zoom_canvas(kudelma_canvas::JOIN_ZOOM * 0.95);
    assert_eq!(shown(&ui), None);
    rest_between(&mut ui, 1, 2);
    assert_eq!(shown(&ui), None);
    press_j(&mut ui);
    assert_eq!(shown(&ui), None);
    assert_eq!(ui.app().alerts.status(), "Zoom in to join modules");
}

/// Two selected tiles are joined with each other, and three with none.
#[test]
fn j_joins_the_two_tiles_selected() {
    let mut ui = open(&row(&[&note::CHORD_SEQUENCER, &note::ARPEGGIATOR, &voice::ASSIGN], 2.0));
    select(&mut ui, &[1, 3]);
    press_j(&mut ui);
    assert_eq!(shown(&ui).map(|(from, to, _)| (from, to)), Some((1, 3)));
    ui.tap(Key::Escape, Modifiers::NONE);
    select(&mut ui, &[1, 2, 3]);
    press_j(&mut ui);
    assert_eq!(shown(&ui), None);
}

/// From the tile on the right, J offers the same cables: the tile on the
/// left still sends.
#[test]
fn the_left_tile_sends_whichever_is_selected() {
    let mut ui = open(&row(&[&note::ARPEGGIATOR, &note::ARPEGGIATOR], 2.0));
    select(&mut ui, &[2]);
    press_j(&mut ui);
    let (from, to, _) = shown(&ui).expect("J offers a join");
    assert_eq!((from, to), (1, 2));
}

/// The arrows go round at both ends, and another key closes the suggestion
/// and does what it always does.
#[test]
fn the_choices_go_round_and_other_keys_still_work() {
    let mut modules = row(&[&note::CHORD_SEQUENCER, &note::ARPEGGIATOR], 2.0);
    let far = after(&note::CHORD_SEQUENCER, 2.0) + after(&note::ARPEGGIATOR, 9.0);
    modules.push((&voice::ASSIGN, far, 0.0));
    let mut ui = open(&modules);
    select(&mut ui, &[1]);
    press_j(&mut ui);
    let place = |ui: &Ui| ui.app().join.shown.as_ref().unwrap().choice.unwrap().place;
    ui.tap(Key::Left, Modifiers::NONE);
    assert_eq!(place(&ui), 2, "from the first, Left goes to the last");
    ui.tap(Key::Right, Modifiers::NONE);
    assert_eq!(place(&ui), 1);
    ui.tap(Key::Delete, Modifiers::NONE);
    assert_eq!(shown(&ui), None);
    assert!(ui.app().session.scene.module(1).is_none(), "Delete still deletes");
}

/// At 60% a gap of one grid step is 12 px wide on screen. The pointer may
/// rest 5 px inside a tile there, though not on a port's row, and the
/// button leaves a row free under the cables.
#[test]
fn a_narrow_gap_reaches_over_the_tiles() {
    let mut ui = open(&row(&[&note::CHORD_SEQUENCER, &note::ARPEGGIATOR], 1.0));
    ui.zoom_canvas(0.6);
    ui.centre_on(1);
    let middle = gap(&mut ui, 1, 2, 10.0);
    let half = GRID * 0.5 * 0.6;
    rest(&mut ui, Point::new(middle.x - half - 5.0, middle.y));
    let (from, _, offered) = shown(&ui).expect("24 px count");
    let port = |module, output, index| PortRef { module, output, index };
    let last = offered.last().unwrap().0;
    let jack = ui.app().session.scene.port_position(port(from, true, last)).unwrap();
    let jack = ui.canvas().to_window(jack);
    let button = button(&mut ui).unwrap();
    assert!(button.y > jack.y + kudelma_style::tile::ROW * 0.6, "a row lower");

    ui.move_to(Point::new(4.0, 4.0));
    rest(&mut ui, Point::new(middle.x - half - 5.0, jack.y + 6.0));
    assert_eq!(shown(&ui), None, "a port's row inside its tile comes first");
    ui.move_to(Point::new(4.0, 4.0));
    rest(&mut ui, Point::new(middle.x - half - 9.0, middle.y));
    assert_eq!(shown(&ui), None, "past 24 px");
}

/// A pointer that rests in the gap while J's suggestion shows sets no wake:
/// the wait does not count until the suggestion goes.
#[test]
fn a_rest_under_js_suggestion_sets_no_wake() {
    let mut ui = open(&row(&[&note::CHORD_SEQUENCER, &note::ARPEGGIATOR], 2.0));
    let at = gap(&mut ui, 1, 2, 10.0);
    select(&mut ui, &[1]);
    ui.move_to(at);
    press_j(&mut ui);
    ui.wake_after(REST * 4);
    ui.redraw();
    let due = canvas(&ui).next_deadline(&ui.app().canvas_model());
    assert!(due.is_none_or(|due| due > ui.now()), "no wake is overdue");
    assert!(shown(&ui).unwrap().0 == 1);
}

/// The header of tile `id`, in the window, where a press takes the tile.
fn header(ui: &mut Ui, id: u32) -> Point {
    let bounds = ui.app().session.scene.module(id).unwrap().bounds();
    ui.canvas()
        .to_window(Point::new(bounds.x + 0.4 * bounds.width, bounds.y + 8.0))
}

/// Each pair the suggestion shows, as the module that sends, the one that
/// takes, and how many cables.
fn sides(ui: &Ui) -> Vec<(u32, u32, usize)> {
    let offer = ui.app().join.shown.as_ref();
    offer.map_or_else(Vec::new, |offer| {
        (offer.pairs.iter())
            .map(|pair| (pair.from, pair.to, pair.cables.len()))
            .collect()
    })
}

/// An Arpeggiator under the room between a Chord Sequencer and a Voice
/// Assigner, with `units` grid steps on each side of that room.
fn room_for_an_arpeggiator(units: f32) -> (Vec<Placed>, Point) {
    let mut modules = row(&[&note::CHORD_SEQUENCER, &note::ARPEGGIATOR, &voice::ASSIGN], units);
    let place = Point::new(modules[1].1, modules[1].2);
    modules[1].2 = 300.0;
    (modules, place)
}

/// Drags tile 2 so that its corner lands `at` in the world.
fn drag_to(ui: &mut Ui, at: Point) {
    let from = header(ui, 2);
    let bounds = ui.app().session.scene.module(2).unwrap().bounds();
    let by = (at - bounds.position()) * ui.canvas().camera.zoom;
    let to = from + by;
    ui.move_to(from);
    ui.press();
    for step in 1..=8 {
        ui.move_to(from + by * (step as f32 / 8.0));
        ui.redraw();
    }
    ui.move_to(to);
    ui.redraw();
}

/// A tile dragged into the room between two others offers both sides once
/// it is let go, and one click makes all six cables in one undo step.
#[test]
fn a_drop_between_two_joins_both() {
    let (modules, place) = room_for_an_arpeggiator(4.0);
    let mut ui = open(&modules);
    drag_to(&mut ui, place);
    assert!(sides(&ui).is_empty(), "no button while the tile is held");
    ui.release();
    ui.redraw();
    assert_eq!(sides(&ui), [(1, 2, 3), (2, 3, 3)]);
    assert!(cables(&ui).is_empty());
    click_join(&mut ui);
    assert_eq!(cables(&ui).len(), 6);
    undo(&mut ui);
    assert!(cables(&ui).is_empty(), "one step takes both sides back");
}

/// A click that selects a tile between two others offers both sides. Escape
/// takes the button away with the tile still selected, and a second click
/// brings it back. A key that is not its own takes it away too.
#[test]
fn a_click_that_selects_offers_and_escape_leaves() {
    let modules = row(&[&note::CHORD_SEQUENCER, &note::ARPEGGIATOR, &voice::ASSIGN], 4.0);
    let mut ui = open(&modules);
    ui.centre_on(2);
    let at = header(&mut ui, 2);
    click(&mut ui, 2);
    assert_eq!(sides(&ui).len(), 2);
    assert!(ui.app().alerts.status().starts_with("Press J to join Chord Sequencer"));
    let place = button(&mut ui).unwrap();
    assert!(!place.expand(4.0).contains(at), "never under the pointer");
    assert!((place.center_x() - at.x).abs() < 1.0, "centred on the pointer");
    ui.tap(Key::Escape, Modifiers::NONE);
    ui.redraw();
    assert!(sides(&ui).is_empty());
    assert!(ui.app().session.selection.iter().eq(&[2]));
    ui.wake_after(REST);
    ui.redraw();
    assert!(sides(&ui).is_empty(), "it does not come back by itself");
    click(&mut ui, 2);
    assert_eq!(sides(&ui).len(), 2);
    ui.tap(Key::Down, Modifiers::NONE);
    ui.redraw();
    assert!(sides(&ui).is_empty());
    assert!(cables(&ui).is_empty());
}

/// J offers both sides first, and then each neighbour by itself.
#[test]
fn j_offers_both_sides_first() {
    let modules = row(&[&note::CHORD_SEQUENCER, &note::ARPEGGIATOR, &voice::ASSIGN], 4.0);
    let mut ui = open(&modules);
    select(&mut ui, &[2]);
    press_j(&mut ui);
    assert_eq!(sides(&ui), [(1, 2, 3), (2, 3, 3)]);
    assert!(
        ui.app()
            .alerts
            .status()
            .starts_with("Both sides, 1 of 3: Chord Sequencer to")
    );
    ui.tap(Key::Right, Modifiers::NONE);
    assert_eq!(sides(&ui).len(), 1);
    ui.tap(Key::Left, Modifiers::NONE);
    ui.tap(Key::Enter, Modifiers::NONE);
    assert_eq!(cables(&ui).len(), 6);
}

/// Two sides that would close a loop only together are not made together.
#[test]
fn two_sides_close_no_loop_together() {
    let app = crate::tests::app_with_text(&text(&[
        (&note::ARPEGGIATOR, 0.0, 0.0),
        (&note::ARPEGGIATOR, 1000.0, 0.0),
    ]));
    let pair = |from, to| kudelma_canvas::JoinPair {
        from,
        to,
        cables: app.join_check(from, to),
    };
    let (there, back) = (pair(1, 2), pair(2, 1));
    assert!(!there.cables.is_empty() && !back.cables.is_empty());
    assert!(app.join_together(std::slice::from_ref(&there)));
    assert!(!app.join_together(&[there, back]));
}

/// A sub-patch that passes a note straight on is part of the way round,
/// also while neither side has a cable yet.
#[test]
fn a_loop_through_a_plain_sub_patch_is_seen() {
    let arpeggiator = note::ARPEGGIATOR.kind();
    let (input, output) = (structure::INPUT.kind(), structure::OUTPUT.kind());
    let subpatch = kudelma_patch::SUBPATCH_KIND;
    let app = crate::tests::app_with_text(&format!(
        r#"Patch(version: 1, subpatches: {{"through": SubPatch(modules: [
            PatchModule(id: 1, kind: "{input}", label: Some("pitch")),
            PatchModule(id: 2, kind: "{input}", label: Some("gate")),
            PatchModule(id: 3, kind: "{output}", label: Some("pitch")),
            PatchModule(id: 4, kind: "{output}", label: Some("gate")),
        ], cables: [
            PatchCable(from: (1, "out"), to: (3, "in")),
            PatchCable(from: (2, "out"), to: (4, "in")),
        ])}}, modules: [
            PatchModule(id: 1, kind: "{arpeggiator}"),
            PatchModule(id: 2, kind: "{subpatch}", subpatch: Some("through")),
            PatchModule(id: 3, kind: "{arpeggiator}"),
        ], cables: [PatchCable(from: (3, "gate"), to: (1, "reset"))])"#
    ));
    let pair = |from, to| kudelma_canvas::JoinPair {
        from,
        to,
        cables: app.join_check(from, to),
    };
    let sides = [pair(1, 2), pair(2, 3)];
    for side in &sides {
        assert_eq!(side.cables.len(), 2, "each side is offered alone");
    }
    assert!(!app.join_together(&sides));
}

/// A Chord Sequencer with an Arpeggiator `apart` units to its right and
/// `down` units lower, the Arpeggiator clicked: whether Join is offered.
fn offered_at(apart: f32, down: f32) -> bool {
    let x = after(&note::CHORD_SEQUENCER, 0.0) + apart;
    let mut ui = open(&[(&note::CHORD_SEQUENCER, 0.0, 0.0), (&note::ARPEGGIATOR, x, down)]);
    ui.centre_on(2);
    click(&mut ui, 2);
    !sides(&ui).is_empty()
}

/// Clicks on the header of tile `id`.
fn click(ui: &mut Ui, id: u32) {
    let at = header(ui, id);
    ui.wake_after(REST);
    ui.move_to(at);
    ui.press();
    ui.release();
    ui.redraw();
}

/// The magnet reaches 200 units between the tiles, and 200 units up or down
/// between the ports, and no further.
#[test]
fn the_magnet_has_a_range() {
    assert!(offered_at(200.0, 0.0));
    assert!(!offered_at(220.0, 0.0));
    let ui = open(&[(&note::CHORD_SEQUENCER, 0.0, 0.0), (&note::ARPEGGIATOR, 1000.0, 0.0)]);
    let scene = &ui.app().session.scene;
    // The most level pair of the ports to join decides.
    let level = ui.app().join_check(1, 2).into_iter().map(|(output, input)| {
        let end = |module, output, index| scene.port_position(PortRef { module, output, index }).unwrap().y;
        end(2, false, input) - end(1, true, output)
    });
    let level: Vec<f32> = level.collect();
    assert!(
        level.iter().all(|y| *y == level[0]),
        "the test wants level ports: {level:?}"
    );
    let edge = ((200.0 - level[0]) / GRID).floor() * GRID;
    assert!(offered_at(100.0, edge));
    assert!(!offered_at(100.0, edge + GRID));
}

/// A module that fits and stands behind another one is not reached for.
#[test]
fn a_tile_between_blocks_the_magnet() {
    let far = after(&note::CHORD_SEQUENCER, 9.0);
    let start = after(&note::CHORD_SEQUENCER, 0.0);
    let patch = |between: bool| {
        let mut modules = vec![(&note::CHORD_SEQUENCER, 0.0, 0.0), (&note::ARPEGGIATOR, far, 0.0)];
        if between {
            modules.push((&structure::INPUT, start + GRID, 0.0));
        }
        let mut ui = open(&modules);
        ui.centre_on(2);
        click(&mut ui, 2);
        sides(&ui).len()
    };
    assert_eq!(patch(false), 1);
    assert_eq!(patch(true), 0);
}

/// Dropped with nothing near, a tile offers nothing, and no word is said.
#[test]
fn a_drop_far_from_all_offers_nothing() {
    let (modules, _) = room_for_an_arpeggiator(4.0);
    let mut ui = open(&modules);
    let start = ui.app().session.scene.module(2).unwrap().bounds().position();
    drag_to(&mut ui, start + kudelma_ui_core::Vector::new(0.0, 2.0 * GRID));
    ui.release();
    ui.redraw();
    assert!(sides(&ui).is_empty());
    assert!(!ui.app().alerts.status().contains("join"));
}

/// Another press takes the button away, and wires nothing.
#[test]
fn a_press_elsewhere_takes_the_button_away() {
    let modules = row(&[&note::CHORD_SEQUENCER, &note::ARPEGGIATOR, &voice::ASSIGN], 4.0);
    let mut ui = open(&modules);
    ui.centre_on(2);
    click(&mut ui, 2);
    assert_eq!(sides(&ui).len(), 2);
    let empty = ui.canvas().bounds;
    ui.move_to(Point::new(empty.x + 10.0, empty.y + empty.height - 10.0));
    ui.press();
    ui.release();
    ui.redraw();
    assert!(sides(&ui).is_empty());
    assert!(cables(&ui).is_empty());
}
