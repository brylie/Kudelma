//! The Multi-Lane Sequencer's face through the whole app: its panel beside
//! the outputs (panels.md, Beside the ports), each row's ring
//! (panel-widgets.md, Ring), the line-up readout, and its dimmed cells
//! (p2-modules.md, Multi-lane sequencer, Panel).

use super::*;
use loom_canvas::{Hit, PORT_HIT_RADIUS, PortRef};
use loom_core::{data_index, param};
use loom_modules::seq;

/// A patch of a sequencer and the transport, the sequencer centred at 100%
/// zoom, its rows at the lengths `lengths`, its steps one shared count of
/// 16 to a bar.
fn sequencer(lengths: [f32; 4]) -> (Ui, ModuleId) {
    let text = r#"Patch(version: 1, modules: [
        PatchModule(id: 1, kind: "loom.seq.lanes@1"),
        PatchModule(id: 2, kind: "loom.clock.transport@1"),
    ])"#;
    let mut ui = Ui::with_app(crate::tests::app_with_text(text));
    let id = ModuleId(1);
    let c = &mut ui.app_mut().session.controller;
    let rows = [
        param!(seq::LANES, "steps1"),
        param!(seq::LANES, "steps2"),
        param!(seq::LANES, "steps3"),
        param!(seq::LANES, "steps4"),
    ];
    for (row, length) in rows.into_iter().zip(lengths) {
        c.set_param(id, row.index(), length).unwrap();
    }
    c.set_param(id, param!(seq::LANES, "division").index(), 16.0).unwrap();
    ui.app_mut().commit();
    ui.centre_on(id.0);
    ui.zoom_canvas(1.0);
    (ui, id)
}

/// On the real tile, no widget meets the output column, and a press on an
/// output row finds the port. A press on the grid is in
/// `a_short_rows_dimmed_cells_edit_and_come_back`.
#[test]
fn the_face_stands_beside_the_outputs() {
    let (ui, id) = sequencer([16.0; 4]);
    let scene = &ui.app().session.scene;
    let tile = scene.module(id.0).expect("the tile");
    assert!(tile.panel.beside_ports);
    let column = tile.position.x + tile.width() - tile.output_column();
    for index in 0..tile.panel.widgets.len() {
        let bounds = tile.widget_bounds(index).expect("every widget is placed");
        assert!(
            bounds.x + bounds.width <= column,
            "widget {index} meets the output column"
        );
    }
    for output in [0, 5, 11] {
        assert_eq!(
            scene.hit(tile.output_position(output), PORT_HIT_RADIUS),
            Hit::Port(PortRef {
                module: id.0,
                output: true,
                index: output
            })
        );
    }
    // The outputs are grouped by row.
    let labels: Vec<_> = tile.outputs[..4].iter().map(|port| port.label.as_str()).collect();
    assert_eq!(labels, ["1 gate", "1 value", "1 accent", "2 gate"]);
}

/// Each row's Steps and Rate boxes stand level with its cells, under one
/// heading per column, and each keeps its own name (panels.md, Level with
/// a grid's rows).
#[test]
fn each_rows_length_and_rate_stand_level_with_its_cells() {
    let (mut ui, id) = sequencer([16.0; 4]);
    let tile = ui.app().session.scene.module(id.0).expect("the tile");
    let index = |name: &str| {
        seq::LANES
            .panel
            .widgets
            .iter()
            .position(|w| w.binds(name))
            .expect("the control")
    };
    let grid = seq::LANES
        .panel
        .widgets
        .iter()
        .position(|w| w.data_slot() == Some("pattern"))
        .expect("the grid");
    let rect = tile.widget_bounds(grid).expect("the grid is placed");
    let loom_canvas::WidgetViewKind::Grid(view) = &tile.panel.widgets[grid].kind else {
        panic!("the grid");
    };
    let place = loom_canvas::GridPlace::new(loom_ui_core::Point::new(rect.x, rect.y), 0);
    for (lane, (steps, rate)) in [
        ("steps1", "rate1"),
        ("steps2", "rate2"),
        ("steps3", "rate3"),
        ("steps4", "rate4"),
    ]
    .into_iter()
    .enumerate()
    {
        let cell = view.cell_rect(place, lane, 0).center().y;
        for name in [steps, rate] {
            let bounds = tile.widget_bounds(index(name)).expect("placed");
            // The box fills the widget's lower unit.
            let box_centre = bounds.y + bounds.height * 0.75;
            assert!(
                (box_centre - cell).abs() <= 2.0,
                "{name}: box at {box_centre}, cells at {cell}"
            );
        }
    }
    let labels: Vec<_> = ["steps1", "rate1", "steps2", "rate2"]
        .iter()
        .map(|name| tile.panel.widgets[index(name)].label.clone())
        .collect();
    assert_eq!(labels, ["Steps", "Rate", "", ""]);
    let tree = ui.a11y_tree();
    for name in ["Steps 1", "Steps 2", "Rate 1", "Rate 4"] {
        let _ = tree.node(name);
    }
}

/// Each row's ring is an image named for its row whose value says the step
/// playing out of the row's length, read from the running module: four
/// shared steps in, a row of 12 is on step 5 of 12. A new length shows at
/// once.
#[test]
fn a_rows_ring_says_its_step_out_of_its_length() {
    let (mut ui, id) = sequencer([16.0, 12.0, 16.0, 16.0]);
    let ring = |ui: &mut Ui| {
        let tree = ui.a11y_tree();
        let node = tree.node("Row 2 cycle");
        (node.role(), node.value().map(str::to_owned))
    };
    assert_eq!(ring(&mut ui), (accesskit::Role::Image, Some("not playing".into())));
    ui.app_mut().session.controller.set_running(true).unwrap();
    // At 120 BPM in 4/4 a bar is 2 s, so a step of 16 to a bar is 6000
    // frames; 27000 frames are in the fifth step.
    ui.app_mut().process(27_000);
    ui.send(crate::Message::Canvas(loom_canvas::CanvasEvent::VisibleDisplays(vec![
        id.0,
    ])));
    let on = ui.app().watched_lights().expect("the rings are watched");
    ui.send(crate::Message::Lights(on.read()));
    // A live value reaches the tree with its build, at most every
    // `LIVE_INTERVAL`.
    let _ = ui.redraw();
    let _ = ui.wake_after(loom_ui::LIVE_INTERVAL);
    assert_eq!(ring(&mut ui).1.as_deref(), Some("step 5 of 12"));
    let steps2 = param!(seq::LANES, "steps2").index();
    ui.set_value(id.0, steps2, 13.0);
    assert_eq!(ring(&mut ui).1.as_deref(), Some("step 5 of 13"));
}

/// On the sequencer's own grid, a row's cells past its length are dimmed,
/// stay editable, and come back unchanged when the row lengthens.
#[test]
fn a_short_rows_dimmed_cells_edit_and_come_back() {
    let (mut ui, id) = sequencer([16.0, 5.0, 16.0, 16.0]);
    let grid = seq::LANES
        .panel
        .widgets
        .iter()
        .position(|w| w.data_slot() == Some("pattern"))
        .expect("the grid");
    let shown = |ui: &Ui| {
        ui.app()
            .session
            .data_widgets
            .views()
            .grid(id.0, grid)
            .cloned()
            .expect("the grid")
    };
    let data = shown(&ui);
    assert_eq!((data.drawn(1), data.played(1)), (16, 5));
    assert!(data.past_length(1, 6) && !data.past_length(1, 4));
    // A press on row 2's step 7, past the length, flips its gate.
    let at = {
        let tile = ui.app().session.scene.module(id.0).expect("the tile");
        let rect = tile.widget_bounds(grid).expect("the grid is placed");
        let loom_canvas::WidgetViewKind::Grid(view) = &tile.panel.widgets[grid].kind else {
            panic!("the grid");
        };
        let place = loom_canvas::GridPlace::new(loom_ui_core::Point::new(rect.x, rect.y), 0);
        view.cell_rect(place, 1, 6).center()
    };
    // A new sequencer's slot holds its default, rows 2 and 3 full of
    // gates, so the grid is what says the gate's state.
    let on = |ui: &Ui| shown(ui).lanes[1][6].on;
    let was = on(&ui);
    let at = ui.canvas().to_window(at);
    ui.move_to(at);
    ui.press();
    ui.release();
    assert_ne!(on(&ui), was, "a press flips a dimmed gate");
    // The cell's node says it does not play.
    let cell = crate::a11y::tree::tile_id(id.0)
        .with("grid")
        .with("pattern")
        .with("lane")
        .with(1u64)
        .with(6u64);
    let tree = ui.a11y_tree();
    let description = tree.node_by_id(&cell).description().unwrap_or_default().to_owned();
    assert!(description.contains(loom_canvas::PAST_LENGTH), "{description}");
    // At a length of 8 it plays, as the press left it.
    ui.set_value(id.0, param!(seq::LANES, "steps2").index(), 8.0);
    let data = shown(&ui);
    assert_eq!(data.played(1), 8);
    assert!(!data.past_length(1, 6));
    assert_eq!(data.lanes[1][6].on, !was);
}

/// The pattern with its attributes (accent, chance, repeat) saves and
/// reloads unchanged, and a cell edit is one undo step (p2-modules.md,
/// Multi-lane sequencer; module-data.md).
#[test]
fn the_pattern_saves_reloads_and_undoes_one_edit_at_a_time() {
    let mut ui = Ui::open("polymeter.ron");
    let id = ModuleId(2);
    let slot = data_index!(seq::LANES, "pattern");
    let pattern = |app: &crate::App| format!("{:?}", app.session.controller.graph().node(id).unwrap().data(slot));
    let before = pattern(ui.app());
    assert!(
        before.contains("accent") || before.contains("chance"),
        "the example has attributes"
    );
    let text = ui.app().current_patch().to_ron().expect("the patch saves");
    let reloaded = crate::tests::app_with_text(&text);
    assert_eq!(pattern(&reloaded), before, "it reloads unchanged");
    // A press on row 1's step 2 turns its gate on; one Undo takes it back.
    ui.centre_on(id.0);
    ui.zoom_canvas(1.0);
    let grid = seq::LANES
        .panel
        .widgets
        .iter()
        .position(|w| w.data_slot() == Some("pattern"))
        .expect("the grid");
    let at = {
        let tile = ui.app().session.scene.module(id.0).expect("the tile");
        let rect = tile.widget_bounds(grid).expect("the grid is placed");
        let loom_canvas::WidgetViewKind::Grid(view) = &tile.panel.widgets[grid].kind else {
            panic!("the grid");
        };
        let place = loom_canvas::GridPlace::new(loom_ui_core::Point::new(rect.x, rect.y), 0);
        view.cell_rect(place, 0, 1).center()
    };
    let at = ui.canvas().to_window(at);
    ui.move_to(at);
    ui.press();
    ui.release();
    assert_ne!(pattern(ui.app()), before, "the press edits the pattern");
    let _ = ui.app_mut().send(Message::Undo);
    assert_eq!(pattern(ui.app()), before, "one Undo takes the edit back");
}
