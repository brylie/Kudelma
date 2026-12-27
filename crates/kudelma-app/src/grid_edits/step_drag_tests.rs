//! One drag makes a step, on the Multi-Lane Sequencer's real tile
//! (panel-widgets.md, Step grid, Pointer).

use crate::Message;
use crate::canvas::View;
use crate::ui_test::Ui;
use kudelma_core::ModuleId;
use kudelma_core::{SlotData, Step, data_index};
use kudelma_modules::seq;
use kudelma_ui_core::{Key, Modifiers, Point};
use std::time::Duration;

/// The row the tests edit: a Gate row, whose steps all start off.
const ROW: usize = 0;
/// The step the tests edit.
const STEP: usize = 2;

/// The sequencer alone, centred.
pub(crate) fn sequencer() -> (Ui, ModuleId) {
    let text = r#"Patch(version: 1, modules: [PatchModule(id: 1, kind: "core.seq.lanes@1")])"#;
    let mut ui = Ui::with_app(crate::tests::app_with_text(text));
    let id = ModuleId(1);
    ui.centre_on(id.0);
    (ui, id)
}

/// The grid's index among the panel's widgets.
pub(crate) fn grid() -> usize {
    let widgets = seq::LANES.panel.widgets;
    widgets
        .iter()
        .position(|w| w.data_slot() == Some("pattern") && w.shows_grid().is_none())
        .expect("the step grid")
}

/// The middle of the cell `(lane, step)`, in the window.
pub(crate) fn cell(ui: &mut Ui, id: ModuleId, lane: usize, step: usize) -> Point {
    let at = {
        let tile = ui.app().session.scene.module(id.0).expect("the tile");
        let rect = tile.widget_bounds(grid()).expect("the grid is placed");
        let kudelma_canvas::WidgetViewKind::Grid(view) = &tile.panel.widgets[grid()].kind else {
            panic!("the grid");
        };
        let place = kudelma_canvas::GridPlace::new(Point::new(rect.x, rect.y), 0);
        view.cell_rect(place, lane, step).center()
    };
    ui.canvas().to_window(at)
}

/// What the step `(lane, step)` holds in the patch.
pub(crate) fn step(ui: &Ui, id: ModuleId, lane: usize, step: usize) -> Step {
    let node = ui.app().session.controller.graph().node(id).unwrap();
    let data = match node.data(data_index!(seq::LANES, "pattern")) {
        None | Some(SlotData::Empty) => SlotData::played_default(&seq::LANES.data[data_index!(seq::LANES, "pattern")]),
        Some(data) => data.clone(),
    };
    match data {
        SlotData::Pattern(pattern) => pattern.step(lane, step),
        _ => Step::default(),
    }
}

/// `from`, moved by whole pixels.
fn moved(from: Point, x: f32, y: f32) -> Point {
    Point::new(from.x + x, from.y + y)
}

/// Undoes one step.
pub(crate) fn undo(ui: &mut Ui) {
    ui.send(Message::Undo);
}

/// A drag up on an empty step sets its value and turns it on, and one undo
/// takes both back.
#[test]
fn a_drag_up_on_an_empty_step_turns_it_on() {
    let (mut ui, id) = sequencer();
    let empty = step(&ui, id, ROW, STEP);
    let from = cell(&mut ui, id, ROW, STEP);
    ui.drag(from, moved(from, 0.0, -100.0), 4);
    let held = step(&ui, id, ROW, STEP);
    assert!(held.value > 0.3, "{held:?}");
    assert!(held.on, "the step plays: {held:?}");
    undo(&mut ui);
    assert_eq!(step(&ui, id, ROW, STEP), empty, "one step back");
}

/// Escape during the drag brings back the gate and the value.
#[test]
fn escape_in_the_drag_brings_both_back() {
    let (mut ui, id) = sequencer();
    let empty = step(&ui, id, ROW, STEP);
    let from = cell(&mut ui, id, ROW, STEP);
    ui.move_to(from);
    ui.press();
    ui.move_to(moved(from, 0.0, -20.0));
    ui.move_to(moved(from, 0.0, -100.0));
    let _ = ui.redraw();
    assert!(step(&ui, id, ROW, STEP).on, "the drag turned it on");
    ui.tap(Key::Escape, Modifiers::NONE);
    ui.release();
    assert_eq!(step(&ui, id, ROW, STEP), empty);
}

/// A click still flips the step, and turning it off keeps its value.
#[test]
fn a_click_flips_and_keeps_the_value() {
    let (mut ui, id) = sequencer();
    let from = cell(&mut ui, id, ROW, STEP);
    ui.drag(from, moved(from, 0.0, -100.0), 4);
    let set = step(&ui, id, ROW, STEP);
    ui.wait(Duration::from_secs(2));
    ui.move_to(from);
    ui.press();
    ui.release();
    assert_eq!(step(&ui, id, ROW, STEP), Step { on: false, ..set });
}

/// A drag down to 0 leaves the step on, at 0: one that was set, and one that
/// was empty at 0 from the start.
#[test]
fn a_drag_down_to_0_leaves_the_step_on() {
    let (mut ui, id) = sequencer();
    let from = cell(&mut ui, id, ROW, STEP);
    ui.drag(from, moved(from, 0.0, 60.0), 4);
    let on_at_0 = Step {
        on: true,
        value: 0.0,
        ..Step::DEFAULT
    };
    assert_eq!(step(&ui, id, ROW, STEP), on_at_0, "from 0");
    ui.wait(Duration::from_secs(2));
    ui.drag(from, moved(from, 0.0, -100.0), 4);
    ui.wait(Duration::from_secs(2));
    ui.drag(from, moved(from, 0.0, 300.0), 8);
    assert_eq!(step(&ui, id, ROW, STEP), on_at_0, "from a value");
}

/// Alt-drag across the row writes values and leaves the rhythm alone, the
/// pressed step too.
#[test]
fn an_alt_drag_leaves_the_rhythm_alone() {
    let (mut ui, id) = sequencer();
    let from = cell(&mut ui, id, ROW, STEP);
    let to = cell(&mut ui, id, ROW, STEP + 4);
    ui.hold(Modifiers::ALT);
    ui.drag(from, to, 6);
    ui.hold(Modifiers::NONE);
    for at in STEP..=STEP + 4 {
        let held = step(&ui, id, ROW, at);
        assert!(held.value > 0.2 && !held.on, "step {at}: {held:?}");
    }
}

/// From the keyboard, Enter takes the value and changes nothing; the first
/// change turns the step on.
#[test]
fn the_first_change_from_the_keyboard_turns_the_step_on() {
    let (mut ui, id) = sequencer();
    let empty = step(&ui, id, ROW, 0);
    ui.app_mut().a11y.request_in(View::Canvas, Some((id.0, grid())));
    let _ = ui.redraw();
    ui.tap(Key::Enter, Modifiers::NONE);
    ui.tap(Key::Enter, Modifiers::NONE);
    assert_eq!(step(&ui, id, ROW, 0), empty, "Enter alone changes nothing");
    ui.tap(Key::Up, Modifiers::NONE);
    let held = step(&ui, id, ROW, 0);
    assert!(held.on && held.value > 0.0, "{held:?}");
}

/// "Set value…" and a screen reader's Set value make the same edit, and it
/// is one undo step. In the Chance view the same edit leaves the gate alone.
#[test]
fn a_value_that_is_typed_or_spoken_turns_the_step_on() {
    let (mut ui, id) = sequencer();
    let empty = step(&ui, id, ROW, STEP);
    let value = |shows| {
        Message::Canvas(kudelma_canvas::CanvasEvent::GridEdit {
            module: id.0,
            widget: grid(),
            edit: kudelma_canvas::GridEdit::Value {
                lane: ROW,
                step: STEP,
                value: 0.25,
            },
            moving: false,
            shows,
        })
    };
    ui.send(value(kudelma_canvas::GridAttribute::Chance));
    let held = step(&ui, id, ROW, STEP);
    assert_eq!(held, Step { chance: 0.25, ..empty }, "a chance turns nothing on");
    undo(&mut ui);
    ui.send(value(kudelma_canvas::GridAttribute::Value));
    let on = Step {
        on: true,
        value: 0.25,
        ..empty
    };
    assert_eq!(step(&ui, id, ROW, STEP), on);
    undo(&mut ui);
    assert_eq!(step(&ui, id, ROW, STEP), empty, "one step back");
}
