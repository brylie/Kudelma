//! What a row is for, chosen on the Multi-Lane Sequencer's real tile
//! (p2-modules.md, The row's type).

use crate::Message;
use crate::canvas::View;
use crate::grid_edits::step_drag_tests::{cell, grid, sequencer, step, undo};
use crate::ui_test::Ui;
use kudelma_core::ModuleId;
use kudelma_core::{Step, param};
use kudelma_modules::seq;
use kudelma_ui_core::{Key, Modifiers, Point};
use std::time::Duration;

/// Gate, Pitch, and Value, as `type1` to `type4` hold them.
const GATE: f32 = 0.0;
const PITCH: f32 = 1.0;
const VALUE: f32 = 2.0;

/// The type parameters, row 1's first.
fn types() -> [usize; 4] {
    [
        param!(seq::LANES, "type1"),
        param!(seq::LANES, "type2"),
        param!(seq::LANES, "type3"),
        param!(seq::LANES, "type4"),
    ]
    .map(|key| key.index())
}

/// Row `row`'s type now, counted from 0.
fn type_of(ui: &Ui, id: ModuleId, row: usize) -> f32 {
    ui.app().session.controller.graph().node(id).unwrap().params[types()[row]]
}

/// Every step of row `row`.
fn steps(ui: &Ui, id: ModuleId, row: usize) -> Vec<Step> {
    (0..64).map(|at| step(ui, id, row, at)).collect()
}

/// Gives the keys to row `row`'s list.
fn focus_list(ui: &mut Ui, id: ModuleId, row: usize) -> usize {
    let name = seq::LANES.params[types()[row]].name;
    let widgets = seq::LANES.panel.widgets;
    let list = widgets.iter().position(|w| w.binds(name)).expect("the row's list");
    ui.app_mut().a11y.request_in(View::Canvas, Some((id.0, list)));
    let _ = ui.redraw();
    assert_eq!(ui.canvas_focused_control(), Some((id.0, list)));
    list
}

/// Chooses the type `down` places down from row `row`'s own, with the keys
/// of a select list.
fn choose(ui: &mut Ui, id: ModuleId, row: usize, down: usize) {
    focus_list(ui, id, row);
    ui.tap(Key::Enter, Modifiers::NONE);
    for _ in 0..down {
        ui.tap(Key::Down, Modifiers::NONE);
    }
    ui.tap(Key::Enter, Modifiers::NONE);
}

/// A click on the row's label opens its list, and a click on a choice sets
/// the type.
#[test]
fn a_click_on_the_label_opens_the_list() {
    let (mut ui, id) = sequencer();
    let label = ui.control(id.0, "type2");
    ui.move_to(label);
    ui.press();
    ui.release();
    let _ = ui.redraw();
    let painted = ui.view_text(View::Canvas, &[]).expect("the canvas");
    let lines: Vec<(&str, Point)> = painted
        .iter()
        .filter_map(|piece| match piece {
            kudelma_ui::paint::testing::Painted::Text { text, run } => Some((text.as_str(), run.anchor)),
            _ => None,
        })
        .collect();
    let at = |words: &str| lines.iter().find(|line| line.0 == words).map(|line| line.1);
    assert!(at("a note of the scale").is_some(), "Pitch");
    assert!(at("a level for each step").is_some(), "Value");
    let gate = at("hits, each with a level").expect("the open list says what each type is for");
    ui.move_to(gate);
    ui.press();
    ui.release();
    assert_eq!(type_of(&ui, id, 1), GATE);
}

/// A row with an edit keeps every step through a change of type and back,
/// and each change is one undo step.
#[test]
fn an_edited_row_keeps_its_steps() {
    let (mut ui, id) = sequencer();
    let from = cell(&mut ui, id, 1, 5);
    ui.move_to(from);
    ui.press();
    ui.release();
    ui.wait(Duration::from_secs(2));
    let edited = steps(&ui, id, 1);
    assert!(!edited[5].on && edited[4].on, "one rest");
    choose(&mut ui, id, 1, 1);
    assert_eq!(type_of(&ui, id, 1), VALUE);
    assert_eq!(steps(&ui, id, 1), edited);
    focus_list(&mut ui, id, 1);
    ui.tap(Key::Up, Modifiers::NONE);
    assert_eq!((type_of(&ui, id, 1), steps(&ui, id, 1)), (PITCH, edited.clone()));
    undo(&mut ui);
    assert_eq!(type_of(&ui, id, 1), VALUE, "one step back");
    undo(&mut ui);
    assert_eq!(
        (type_of(&ui, id, 1), steps(&ui, id, 1)),
        (PITCH, edited),
        "and one more"
    );
}

/// A row that nobody has edited takes the new type's starting steps, in the
/// type's own undo step: a Pitch row that becomes a Gate row is empty, and a
/// Gate row that becomes a Pitch row plays every step.
#[test]
fn a_row_nobody_edited_takes_the_new_types_steps() {
    let (mut ui, id) = sequencer();
    let on = vec![
        Step {
            on: true,
            ..Step::DEFAULT
        };
        64
    ];
    let off = vec![Step::DEFAULT; 64];
    assert_eq!((steps(&ui, id, 0), steps(&ui, id, 1)), (off.clone(), on.clone()));
    choose(&mut ui, id, 0, 1);
    assert_eq!((type_of(&ui, id, 0), steps(&ui, id, 0)), (PITCH, on.clone()));
    undo(&mut ui);
    assert_eq!(
        (type_of(&ui, id, 0), steps(&ui, id, 0)),
        (GATE, off.clone()),
        "one step"
    );
    focus_list(&mut ui, id, 1);
    ui.tap(Key::Home, Modifiers::NONE);
    ui.app_mut().set_param(id.0, types()[1], GATE);
    assert_eq!(steps(&ui, id, 1), off, "the other way");
    assert_eq!(steps(&ui, id, 2), on, "the other rows stay");
    // A step of the row now resets to its new type's start.
    let reset = kudelma_canvas::GridEdit::Reset { lane: 1, step: 3 };
    ui.send(Message::Canvas(kudelma_canvas::CanvasEvent::GridEdit {
        module: id.0,
        widget: grid(),
        edit: reset,
        moving: false,
        shows: kudelma_canvas::GridAttribute::Value,
    }));
    assert_eq!(steps(&ui, id, 1), off);
}

/// A change of type removes no cable, and the jack's hover text follows it.
#[test]
fn a_new_type_keeps_the_cables() {
    let text = r#"Patch(version: 1, modules: [
        PatchModule(id: 1, kind: "core.seq.lanes@1"),
        PatchModule(id: 2, kind: "core.osc.oscillator@1"),
    ], cables: [PatchCable(from: (1, "value2"), to: (2, "pitch"))])"#;
    let mut ui = Ui::with_app(crate::tests::app_with_text(text));
    let id = ModuleId(1);
    ui.centre_on(id.0);
    let cables = |ui: &Ui| ui.app().session.controller.graph().cables().count();
    let says = |ui: &Ui| {
        let tile = ui.app().session.scene.module(id.0).unwrap();
        let port = tile.outputs.iter().find(|port| port.label == "Row 2 value").unwrap();
        port.hover_title().to_owned()
    };
    assert_eq!(cables(&ui), 1);
    assert_eq!(says(&ui), "Row 2 value: a note of the scale");
    choose(&mut ui, id, 1, 1);
    assert_eq!(cables(&ui), 1);
    assert_eq!(says(&ui), "Row 2 value: a level from 0 to 1");
}

/// The larger view has the same lists beside its first rows: they take the
/// keys before the grid, change the row, and Tab goes round the dialog.
#[test]
fn the_larger_view_has_the_lists() {
    let (mut ui, id) = sequencer();
    ui.send(Message::OpenLarger {
        tile: id.0,
        widget: grid(),
    });
    let _ = ui.redraw();
    let shown = |ui: &Ui| {
        let tile = ui.app().session.larger.scene.module(id.0).expect("the view");
        (0..tile.panel.widgets.len())
            .filter(|&at| tile.widget_bounds(at).is_some())
            .collect::<Vec<_>>()
    };
    let widgets = shown(&ui);
    assert_eq!(widgets.len(), 5, "four lists and the grid");
    let tile = ui.app().session.larger.scene.module(id.0).unwrap();
    let kudelma_canvas::WidgetViewKind::Grid(view) = &tile.panel.widgets[grid()].kind else {
        panic!("the grid");
    };
    let rect = tile.widget_bounds(grid()).unwrap();
    for (lane, &list) in widgets.iter().take(4).enumerate() {
        let list = tile.widget_bounds(list).unwrap();
        let name = view.name_rect(rect.position(), lane, 0);
        assert!(
            (list.center_y() - name.center_y()).abs() < 0.01,
            "level with row {lane}"
        );
        assert!(
            list.x + list.width <= view.lane_origin(rect.position(), lane, 0).x + 0.01,
            "clear of the cells"
        );
    }
    // Every block's words stand in one column, the lists' included.
    let painted = ui.view_text(View::Larger, &[]).expect("the larger view");
    let words: Vec<f32> = painted
        .iter()
        .filter_map(|piece| match piece {
            kudelma_ui::paint::testing::Painted::Text { text, run } if text == "Pitch" => Some(run.anchor.x),
            _ => None,
        })
        .collect();
    assert_eq!(words.len(), 4, "row 2 in four blocks");
    assert!(words.iter().all(|x| (x - words[0]).abs() < 0.01), "{words:?}");
    // Shift-Tab from the grid goes to row 4's list, and changes it there.
    ui.tap(Key::Tab, Modifiers::SHIFT);
    ui.tap(Key::Down, Modifiers::NONE);
    assert_eq!(type_of(&ui, id, 3), PITCH);
    // Past the first list is Close, and Tab from there comes to it.
    for _ in 0..4 {
        ui.tap(Key::Tab, Modifiers::SHIFT);
    }
    assert_eq!(ui.runtime().focused(), Some(&crate::larger::close_id()));
    ui.tap(Key::Tab, Modifiers::NONE);
    ui.tap(Key::Down, Modifiers::NONE);
    assert_eq!(type_of(&ui, id, 0), PITCH);
}

/// A screen reader hears the row and the type on the list and on the row's
/// group, and what each choice sends.
#[test]
fn a_reader_hears_the_row_the_type_and_the_new_choice() {
    let (mut ui, id) = sequencer();
    let list = |ui: &mut Ui| {
        let tree = ui.a11y_tree();
        let canvas = tree.node("Patch canvas");
        let list = canvas.node("Row 2 type");
        assert_eq!(list.role(), accesskit::Role::ComboBox);
        let kind = list.value().expect("the type").to_owned();
        let group = format!("Row 2, {kind}");
        let names = tree.names();
        assert!(
            names.iter().any(|name| name.starts_with(&group)),
            "{group} in {names:?}"
        );
        kind
    };
    assert_eq!(list(&mut ui), "Pitch");
    focus_list(&mut ui, id, 1);
    ui.tap(Key::Enter, Modifiers::NONE);
    {
        let tree = ui.a11y_tree();
        let choice = tree.node("Patch canvas").node("Pitch");
        assert_eq!(choice.role(), accesskit::Role::ListBoxOption);
        assert_eq!(choice.description(), Some("a note of the scale"));
    }
    ui.tap(Key::Down, Modifiers::NONE);
    ui.tap(Key::Enter, Modifiers::NONE);
    assert_eq!(list(&mut ui), "Value");
}
