//! The note editor through the headless `Ui`: each gesture of the pointer and
//! each key, and that each is one undo step (note-editor.md).

use super::layout::Layout;
use super::{SEMITONES, Snap};
use crate::dock::tests::{note, notes_of, opened};
use crate::dock::{Message as DockMessage, editor_id};
use crate::ui_test::{Input, Ui};
use kudelma_core::Note;
use kudelma_ui::Layer;
use kudelma_ui_core::{Key, Modifiers, Point, PointerEvent, ScrollDelta};
use std::time::Duration;

mod copies;
mod fields;
mod follow;
mod gestures;
mod keys;
mod learn;
mod many;
mod rows;
mod strip;
mod words;

/// The layout of the editor on screen.
fn layout(ui: &mut Ui) -> Layout {
    let bounds = ui.box_of(&editor_id());
    Layout::new(&ui.app().session.dock.notes, &ui.app().phrase().unwrap().rows, bounds)
}

/// Where a time and a pitch are on screen.
fn at(ui: &mut Ui, time: f32, pitch: f32) -> Point {
    let layout = layout(ui);
    Point::new(layout.x(time), layout.y(pitch))
}

/// The notes as whole semitones, starts, and lengths.
fn shape(notes: &[Note]) -> Vec<(f32, f32, f32)> {
    let round = |value: f32| (value * 1000.0).round() / 1000.0;
    let each = notes.iter();
    each.map(|note| (round(note.pitch * SEMITONES), round(note.start), round(note.length)))
        .collect()
}

/// The notes of module 1, as [`shape`] gives them.
fn phrase(ui: &Ui) -> Vec<(f32, f32, f32)> {
    shape(&notes_of(ui, 1))
}

/// Drags from one place to another in several moves, and lets go.
fn drag(ui: &mut Ui, from: Point, to: Point) {
    let _ = ui.drag(from, to, 6);
    let _ = ui.redraw();
}

/// Clicks at a place.
fn click(ui: &mut Ui, place: Point) {
    let _ = ui.move_to(place);
    let _ = ui.press();
    let _ = ui.release();
    let _ = ui.redraw();
}

/// Turns the wheel by `steps`, up when more than 0.
fn wheel(ui: &mut Ui, steps: f32) {
    let delta = ScrollDelta::Lines { x: 0.0, y: steps };
    let _ = ui.step(&[Input::pointer(PointerEvent::Scrolled(delta))]);
    let _ = ui.redraw();
}

/// Waits until a next click is no double-click.
fn pause(ui: &mut Ui) {
    ui.wait(Duration::from_millis(600));
}

/// Undoes one step.
fn undo(ui: &mut Ui) {
    let _ = ui.tap(Key::Character('z'), Modifiers::platform_shortcut());
    let _ = ui.redraw();
}

/// True while there is a step to undo.
fn can_undo(ui: &Ui) -> bool {
    ui.app().session.edits.history.undo_step().is_some()
}

/// Sets Snap.
fn snap(ui: &mut Ui, snap: Snap) {
    let message = super::Message::Snap(snap.place());
    ui.send(crate::Message::Dock(DockMessage::Notes(message)));
}

/// A click on an empty place draws a note of one Snap step in its cell, as one
/// undo step.
#[test]
fn a_click_draws_one_snap_step() {
    let mut ui = opened(Vec::new());
    let place = at(&mut ui, 2.4, 4.0);
    click(&mut ui, place);
    assert_eq!(phrase(&ui), [(4.0, 2.0, 1.0)]);
    undo(&mut ui);
    assert_eq!(phrase(&ui), []);
    assert!(!can_undo(&ui), "drawing was one step");
}

/// A drag on an empty place draws a note as long as the drag, as one step.
#[test]
fn a_drag_draws_a_note_as_long_as_itself() {
    let mut ui = opened(Vec::new());
    let (from, to) = (at(&mut ui, 1.2, 0.0), at(&mut ui, 3.4, 0.0));
    drag(&mut ui, from, to);
    assert_eq!(phrase(&ui), [(0.0, 1.0, 3.0)]);
    undo(&mut ui);
    assert_eq!(phrase(&ui), []);
    assert!(!can_undo(&ui));
}

/// A drawn note is no longer than any other way can make one.
#[test]
fn a_drawn_note_has_the_longest_length_too() {
    use super::edits::LATEST;
    let mut ui = opened(vec![note(0.0, 0.0, LATEST)]);
    ui.app_mut().session.dock.notes.span = LATEST * 1.2;
    let _ = ui.redraw();
    let (from, to) = (at(&mut ui, 1.0, 3.0), at(&mut ui, LATEST * 1.1, 3.0));
    drag(&mut ui, from, to);
    let drawn = phrase(&ui)[1];
    assert_eq!((drawn.0, drawn.2), (3.0, LATEST));
}

/// The second click of a double-click on an empty place keeps the note that
/// the first one drew.
#[test]
fn a_double_click_on_an_empty_place_leaves_a_note() {
    let mut ui = opened(Vec::new());
    let place = at(&mut ui, 0.5, 0.0);
    click(&mut ui, place);
    click(&mut ui, place);
    assert_eq!(phrase(&ui), [(0.0, 0.0, 1.0)]);
}

/// A drag of a note moves it in time and in pitch, as one step, and a click on
/// it changes nothing.
#[test]
fn a_drag_moves_a_note() {
    let mut ui = opened(vec![note(0.0, 0.5, 2.0), note(7.0, 4.0, 1.0)]);
    let from = at(&mut ui, 1.0, 0.0);
    click(&mut ui, from);
    assert!(!can_undo(&ui), "a click is no edit");
    pause(&mut ui);
    let to = at(&mut ui, 2.7, 3.0);
    drag(&mut ui, from, to);
    // Its start goes to the grid: 0.5 + 1.7 is nearest to 2.
    assert_eq!(phrase(&ui), [(3.0, 2.0, 2.0), (7.0, 4.0, 1.0)]);
    undo(&mut ui);
    assert_eq!(phrase(&ui)[0], (0.0, 0.5, 2.0));
    assert!(!can_undo(&ui));
}

/// A drag straight up keeps the time of a note that is off the grid.
#[test]
fn a_drag_straight_up_keeps_the_time() {
    let mut ui = opened(vec![note(0.0, 0.3, 2.0)]);
    let (from, to) = (at(&mut ui, 1.0, 0.0), at(&mut ui, 1.0, 2.0));
    drag(&mut ui, from, to);
    assert_eq!(phrase(&ui), [(2.0, 0.3, 2.0)]);
}

/// A drag of a note's end changes its length, as one step.
#[test]
fn a_drag_of_the_end_changes_the_length() {
    let mut ui = opened(vec![note(0.0, 1.0, 1.0)]);
    let mut from = at(&mut ui, 2.0, 0.0);
    from.x -= 4.0;
    let to = at(&mut ui, 4.1, 0.0);
    drag(&mut ui, from, to);
    assert_eq!(phrase(&ui), [(0.0, 1.0, 3.0)]);
    undo(&mut ui);
    assert_eq!(phrase(&ui), [(0.0, 1.0, 1.0)]);
    assert!(!can_undo(&ui));
}

/// All the selected notes move, and grow, by the same amount.
#[test]
fn the_selected_notes_change_together() {
    let mut ui = opened(vec![note(0.0, 0.0, 1.0), note(4.0, 2.0, 1.0), note(7.0, 4.0, 1.0)]);
    let first = at(&mut ui, 0.4, 0.0);
    click(&mut ui, first);
    let _ = ui.tap(Key::Right, Modifiers::SHIFT);
    let _ = ui.hold(Modifiers::NONE);
    let _ = ui.redraw();
    let to = at(&mut ui, 1.4, 1.0);
    drag(&mut ui, first, to);
    assert_eq!(phrase(&ui), [(1.0, 1.0, 1.0), (5.0, 3.0, 1.0), (7.0, 4.0, 1.0)]);
    let mut end = at(&mut ui, 2.0, 1.0);
    end.x -= 4.0;
    let to = at(&mut ui, 3.0, 1.0);
    drag(&mut ui, end, to);
    assert_eq!(phrase(&ui), [(1.0, 1.0, 2.0), (5.0, 3.0, 2.0), (7.0, 4.0, 1.0)]);
}

/// The shortcut key turns snapping the other way: off while Snap is on, and on
/// while it is off.
#[test]
fn the_shortcut_key_turns_snapping_the_other_way() {
    for (choice, snaps) in [(Snap::Beat, false), (Snap::Off, true)] {
        let mut ui = opened(vec![note(0.0, 0.0, 2.0)]);
        snap(&mut ui, choice);
        let (from, to) = (at(&mut ui, 1.0, 0.0), at(&mut ui, 2.3, 0.0));
        let _ = ui.move_to(from);
        let _ = ui.press();
        let _ = ui.hold(Modifiers::platform_shortcut());
        let _ = ui.move_to(to);
        let _ = ui.release();
        let _ = ui.redraw();
        let start = phrase(&ui)[0].1;
        assert_eq!(start.fract() == 0.0, snaps, "{choice:?}: {start}");
        assert!((start - 1.3).abs() < 0.35, "{start}");
    }
}

/// Shift and a click on a note add it to the selection, and take it away.
#[test]
fn shift_and_a_click_select_more() {
    let mut ui = opened(vec![note(0.0, 0.0, 1.0), note(4.0, 2.0, 1.0)]);
    let second = at(&mut ui, 2.4, 4.0);
    let _ = ui.hold(Modifiers::SHIFT);
    click(&mut ui, second);
    assert_eq!(ui.app().session.dock.notes.selected, [0, 1].into());
    click(&mut ui, second);
    assert_eq!(ui.app().session.dock.notes.selected, [0].into());
    assert!(!can_undo(&ui));
}

/// Shift and a drag on an empty place add every note the box touches, while it
/// is drawn. It is no edit, and Escape puts the selection back.
#[test]
fn shift_and_a_drag_select_with_a_box() {
    let notes = vec![
        note(0.0, 0.0, 1.0),
        note(4.0, 2.0, 1.0),
        note(5.0, 4.0, 2.0),
        note(9.0, 6.0, 1.0),
    ];
    let mut ui = opened(notes.clone());
    let selected = |ui: &Ui| ui.app().session.dock.notes.selected.iter().copied().collect::<Vec<_>>();
    let (from, to) = (at(&mut ui, 1.5, 3.0), at(&mut ui, 4.5, 6.0));
    let _ = ui.hold(Modifiers::SHIFT);
    let _ = ui.move_to(from);
    let _ = ui.press();
    let _ = ui.move_to(to);
    let _ = ui.redraw();
    assert_eq!(selected(&ui), [0, 1, 2], "the first was selected before");
    let edge = kudelma_style::DARK.canvas.marquee_edge;
    let dashes = |ui: &mut Ui| {
        ui.painted_quads(Layer::Panels)
            .iter()
            .filter(|quad| quad.fill == edge)
            .count()
    };
    let drawn = dashes(&mut ui);
    assert!(drawn > 20, "the box shows");
    // Back over the last one: it is out again.
    let less = at(&mut ui, 3.5, 6.0);
    let _ = ui.move_to(less);
    let _ = ui.redraw();
    assert_eq!(selected(&ui), [0, 1]);
    let _ = ui.release();
    let _ = ui.redraw();
    assert_eq!(selected(&ui), [0, 1]);
    assert!(dashes(&mut ui) < drawn, "the box is gone");
    let _ = ui.move_to(from);
    let _ = ui.press();
    let _ = ui.move_to(to);
    let _ = ui.tap(Key::Escape, Modifiers::SHIFT);
    let _ = ui.release();
    let _ = ui.redraw();
    assert_eq!(selected(&ui), [0, 1], "Escape puts it back");
    assert_eq!(notes_of(&ui, 1), notes);
    assert!(!can_undo(&ui));
}

/// A double-click removes a note, as one step.
#[test]
fn a_double_click_removes_a_note() {
    let mut ui = opened(vec![note(0.0, 0.0, 1.0), note(4.0, 2.0, 1.0)]);
    let second = at(&mut ui, 2.4, 4.0);
    click(&mut ui, second);
    click(&mut ui, second);
    assert_eq!(phrase(&ui), [(0.0, 0.0, 1.0)]);
    undo(&mut ui);
    assert_eq!(phrase(&ui).len(), 2);
    assert!(!can_undo(&ui));
}

/// Escape during a drag puts the notes back, and leaves no step.
#[test]
fn escape_gives_up_a_drag() {
    let mut ui = opened(vec![note(0.0, 0.0, 1.0)]);
    let (from, to) = (at(&mut ui, 0.4, 0.0), at(&mut ui, 3.4, 5.0));
    let _ = ui.move_to(from);
    let _ = ui.press();
    let _ = ui.move_to(to);
    let _ = ui.redraw();
    assert_eq!(phrase(&ui), [(5.0, 3.0, 1.0)]);
    let _ = ui.tap(Key::Escape, Modifiers::NONE);
    let _ = ui.redraw();
    let _ = ui.release();
    assert_eq!(phrase(&ui), [(0.0, 0.0, 1.0)]);
    assert!(!can_undo(&ui));
    assert!(ui.app().dock_has_focus(), "Escape ended only the drag");
}

/// A change of Snap changes no note.
#[test]
fn a_change_of_snap_moves_no_notes() {
    let notes = vec![note(0.5, 0.3, 0.7)];
    let mut ui = opened(notes.clone());
    for choice in Snap::ALL {
        snap(&mut ui, *choice);
        assert_eq!(ui.app().session.dock.notes.snap, *choice);
        assert_eq!(notes_of(&ui, 1), notes);
    }
    assert!(!can_undo(&ui));
}

/// The wheel scrolls the rows, with Shift time, and with the shortcut key it
/// zooms time around the pointer.
#[test]
fn the_wheel_scrolls_and_zooms() {
    let mut ui = opened(vec![note(0.0, 0.0, 1.0)]);
    let place = at(&mut ui, 4.0, 0.0);
    let _ = ui.move_to(place);
    wheel(&mut ui, 1.0);
    let before = layout(&mut ui).semitone(place.y);
    assert!(before > 0.0, "the rows went down");
    let _ = ui.hold(Modifiers::SHIFT);
    wheel(&mut ui, -1.0);
    let time = layout(&mut ui).time(place.x);
    assert!(time > 4.0, "time went left: {time}");
    let _ = ui.hold(Modifiers::platform_shortcut());
    let width = layout(&mut ui).per_quarter();
    wheel(&mut ui, 1.0);
    assert!(layout(&mut ui).per_quarter() > width, "it shows less time");
    let still = layout(&mut ui).time(place.x);
    assert!((still - time).abs() < 0.01, "around the pointer: {time}, {still}");
}

/// The whole phrase is in view when the dock opens, also one of two octaves,
/// and a drawn note keeps its name out of rows too low for it.
#[test]
fn a_phrase_is_in_view_when_it_opens() {
    let notes = vec![note(-12.0, 0.0, 2.0), note(9.0, 6.0, 2.0)];
    let mut ui = opened(notes.clone());
    let layout = layout(&mut ui);
    for drawn in &notes {
        let bar = layout.note(drawn);
        let shown = super::layout::cut(bar, layout.notes).expect("it is in view");
        assert!((shown.height - bar.height).abs() < 0.01 && (shown.width - bar.width).abs() < 0.01);
    }
    let texts = ui.painted_texts(Layer::Panels);
    assert!(texts.iter().any(|(text, _)| text == "2.4"), "the ruler has every beat");
    assert!(
        texts.iter().all(|(text, _)| text != "3"),
        "the end line's grip is there"
    );
}

/// The now line moves with the phrase, and with reduced motion once a beat.
#[test]
fn the_now_line_moves_once_a_beat_with_reduced_motion() {
    for reduced in [false, true] {
        let mut ui = opened(vec![note(0.0, 0.0, 8.0)]);
        if reduced {
            ui.system_motion(kudelma_ui::Motion::Reduce);
        }
        // 1.3 s at 120 BPM is 2.6 beats.
        let rate = ui.app().session.controller.config().sample_rate;
        ui.app_mut().run_engine((rate * 1.3) as usize);
        let _ = ui.redraw();
        let layout = layout(&mut ui);
        let now = kudelma_style::DARK.faces.now;
        let quads = ui.painted_quads(Layer::Panels);
        let line = quads
            .iter()
            .find(|quad| quad.fill == now && quad.rect.width == crate::style::DOCK.ring && quad.rect.height > 100.0);
        let time = layout.time(line.expect("the line is drawn").rect.x);
        let expected = if reduced { 2.0 } else { 2.6 };
        assert!((time - expected).abs() < 0.05, "{reduced}: {time}");
    }
}

/// Every row starts and ends on a whole pixel, at any zoom and place.
#[test]
fn rows_are_whole_pixels() {
    let mut view = super::View::default();
    let plain = kudelma_core::ScaleTables::DEFAULT;
    let ladder = std::rc::Rc::new(super::rows::Rows::new(&plain.tuning, *plain.view(0).scale));
    let bounds = kudelma_ui_core::Rect::new(Point::new(0.0, 411.0), kudelma_ui_core::Size::new(900.0, 263.0));
    for (rows, middle) in [(40.0, 0.3), (17.7, 7.21), (13.0, -4.75), (1.0, 2.6)] {
        (view.rows, view.middle) = (rows, middle);
        let layout = super::layout::Layout::new(&view, &ladder, bounds);
        assert_eq!(layout.row_height, layout.row_height.floor());
        for at in layout.rows() {
            let top = layout.y(ladder.row(at).semitone) - layout.row_height * 0.5;
            assert!((top - top.round()).abs() < 0.01, "{at} with {rows} rows: {top}");
        }
    }
}

/// The rows of a wide phrase are low in a low dock, and grow with it up to
/// their full height.
#[test]
fn rows_grow_with_the_dock() {
    let mut ui = opened(vec![note(-10.0, 0.0, 1.0), note(10.0, 1.0, 1.0)]);
    let mut heights = Vec::new();
    for height in [160.0, 456.0, 768.0] {
        ui.resize(1400.0, 1200.0);
        ui.send(crate::Message::Dock(crate::dock::Message::Height(height)));
        let _ = ui.redraw();
        heights.push(layout(&mut ui).row_height);
    }
    assert_eq!(heights[0], crate::style::DOCK.row_min);
    assert!(heights[0] < heights[1] && heights[1] < heights[2], "{heights:?}");
    assert_eq!(heights[2], crate::style::DOCK.row);
}

/// A note above the rows has a mark at the top, and one below at the bottom.
/// Near ones share a mark, and a note in view has none.
#[test]
fn notes_out_of_view_have_marks() {
    let mut ui = opened(vec![
        note(0.0, 0.0, 1.0),
        note(50.0, 1.0, 1.0),
        note(51.0, 1.01, 1.0),
        note(50.0, 5.0, 1.0),
        note(-50.0, 2.0, 1.0),
    ]);
    ui.app_mut().session.dock.notes.middle = 0.0;
    let layout = layout(&mut ui);
    let phrase = ui.app().phrase().unwrap();
    let above = super::draw::marks(&phrase, &layout, |at| at == 2, true);
    let below = super::draw::marks(&phrase, &layout, |at| at == 2, false);
    assert_eq!(above, [(layout.x(1.0).round(), true), (layout.x(5.0).round(), false)]);
    assert_eq!(below, [(layout.x(2.0).round(), false)]);
}

/// A press in the room before bar 1 draws at the start, not before it.
#[test]
fn a_click_before_the_start_draws_at_the_start() {
    let mut ui = opened(Vec::new());
    let layout = layout(&mut ui);
    assert_eq!(layout.x(0.0), layout.notes.x + crate::style::DOCK.lead);
    let _ = ui.move_to(Point::new(layout.notes.x + 2.0, layout.y(0.0)));
    let _ = ui.press();
    let _ = ui.release();
    assert_eq!(notes_of(&ui, 1).first().map(|note| note.start), Some(0.0));
}

/// The note the keys are on has a whole row in view on each side.
#[test]
fn the_note_the_keys_are_on_has_room_around_it() {
    for pitch in [30.0, -30.0] {
        let mut ui = opened(vec![note(0.0, 0.0, 1.0), note(pitch, 1.0, 1.0)]);
        let _ = ui.tap(Key::Right, Modifiers::NONE);
        let _ = ui.tap(Key::Right, Modifiers::NONE);
        let _ = ui.redraw();
        let layout = layout(&mut ui);
        assert_eq!(ui.app().session.dock.notes.at, Some(1));
        let (y, room) = (layout.y(pitch), layout.row_height * 1.5 - 1.0);
        assert!(y - room >= layout.notes.y, "above {pitch}");
        assert!(y + room <= layout.notes.y + layout.notes.height, "below {pitch}");
    }
}

/// Whether a note sounds on the Note Cycle, after a little of the engine.
fn sounds(ui: &mut Ui) -> bool {
    ui.app_mut().run_engine(256);
    let controller = &ui.app().session.controller;
    let gate = kudelma_core::display!(kudelma_modules::seq::NOTE_CYCLE, "gate");
    controller
        .display(kudelma_core::ModuleId(1), gate.index())
        .is_some_and(|gate| gate > 0.0)
}

/// Stops the transport, and lets every note end.
fn stopped(notes: Vec<Note>) -> Ui {
    let mut ui = opened(notes);
    let _ = ui.tap(Key::Space, Modifiers::NONE);
    for _ in 0..2 {
        ui.app_mut().run_engine(24_000);
    }
    assert!(!sounds(&mut ui), "nothing sounds before");
    ui
}

/// A drawn note sounds while the transport is stopped, and so does one that
/// goes to another row. One that moves in time only does not.
#[test]
fn hear_plays_a_drawn_and_a_moved_note() {
    let mut ui = stopped(Vec::new());
    let place = at(&mut ui, 2.2, 3.0);
    click(&mut ui, place);
    assert!(sounds(&mut ui), "a drawn note");
    ui.app_mut().run_engine(24_000);
    assert!(!sounds(&mut ui), "it ends by itself");
    pause(&mut ui);
    let (from, later) = (at(&mut ui, 2.4, 3.0), at(&mut ui, 4.4, 3.0));
    let _ = ui.move_to(from);
    let _ = ui.press();
    assert!(sounds(&mut ui), "the press");
    ui.app_mut().run_engine(24_000);
    let _ = ui.move_to(later);
    assert!(!sounds(&mut ui), "a move in time");
    let _ = ui.release();
    pause(&mut ui);
    let (from, higher) = (at(&mut ui, 4.4, 3.0), at(&mut ui, 4.4, 5.0));
    let _ = ui.move_to(from);
    let _ = ui.press();
    ui.app_mut().run_engine(24_000);
    let _ = ui.move_to(higher);
    assert!(sounds(&mut ui), "a move to another row");
    let _ = ui.release();
}

/// Whether a note began since the last look, once it has ended again.
fn struck(ui: &mut Ui) -> bool {
    let _ = ui.redraw();
    let struck = sounds(ui);
    ui.app_mut().run_engine(24_000);
    assert!(!sounds(ui), "it ends by itself");
    struck
}

/// A press on a note plays it, also when it is selected already, so a player can
/// click through a melody. Shift and a click plays the note it adds and not the one
/// it takes away. A press on a velocity bar plays nothing.
#[test]
fn a_press_on_a_note_plays_it() {
    let mut ui = stopped(vec![note(0.0, 0.0, 1.0), note(4.0, 2.0, 1.0)]);
    let (one, two) = (at(&mut ui, 0.4, 0.0), at(&mut ui, 2.4, 4.0));
    let before = phrase(&ui);
    for place in [two, one, one] {
        click(&mut ui, place);
        assert!(struck(&mut ui), "a press");
        pause(&mut ui);
    }
    let shift = |ui: &mut Ui, place: Point| {
        let _ = ui.hold(Modifiers::SHIFT);
        click(ui, place);
        let _ = ui.hold(Modifiers::NONE);
    };
    shift(&mut ui, two);
    assert!(struck(&mut ui), "Shift adds it");
    shift(&mut ui, two);
    assert!(!struck(&mut ui), "Shift takes it away");
    let bar = head(&mut ui, 1);
    click(&mut ui, bar);
    assert!(!struck(&mut ui), "a velocity bar");
    assert_eq!(phrase(&ui), before, "no note moved");
}

/// A box and Select all choose many notes at once, so they play none.
#[test]
fn a_box_and_select_all_play_nothing() {
    let mut ui = stopped(vec![note(0.0, 0.0, 1.0), note(4.0, 2.0, 1.0)]);
    let (from, to) = (at(&mut ui, 1.5, 2.0), at(&mut ui, 4.5, 6.0));
    let _ = ui.hold(Modifiers::SHIFT);
    let _ = ui.move_to(from);
    let _ = ui.press();
    let _ = ui.move_to(to);
    assert!(!struck(&mut ui), "a box");
    let _ = ui.release();
    let _ = ui.hold(Modifiers::NONE);
    assert!(ui.app().session.dock.notes.selected.contains(&1));
    let _ = ui.tap(Key::Character('a'), Modifiers::platform_shortcut());
    assert_eq!(ui.app().session.dock.notes.selected, [0, 1].into());
    assert!(!struck(&mut ui), "Select all");
}

/// The arrows play the note they come to, along the phrase and in a chord. At the
/// end of the phrase they stay on their note, and it is not struck again.
#[test]
fn the_arrows_play_the_note_they_reach() {
    let mut ui = stopped(vec![note(0.0, 0.0, 1.0), note(4.0, 0.0, 1.0), note(7.0, 2.0, 1.0)]);
    let _ = ui.tap(Key::Home, Modifiers::NONE);
    let _ = struck(&mut ui);
    let first = ui.app().session.dock.notes.at;
    for (key, plays) in [
        (Key::Up, true),
        (Key::Down, true),
        (Key::Right, true),
        (Key::Right, true),
        (Key::Right, false),
        (Key::Left, true),
    ] {
        let _ = ui.tap(key, Modifiers::NONE);
        assert_eq!(struck(&mut ui), plays, "{key:?}");
    }
    assert_ne!(ui.app().session.dock.notes.at, first);
}

/// The keys sound a note as the pointer does: as `+` adds it, and as Up moves
/// it. With Hear off neither does.
#[test]
fn hear_follows_the_keys_and_its_switch() {
    for hear in [true, false] {
        let mut ui = stopped(vec![note(0.0, 4.0, 1.0)]);
        if !hear {
            let switch = ui.box_of(&crate::dock::hear_id()).center();
            click(&mut ui, switch);
            let _ = ui.tap(Key::Tab, Modifiers::NONE);
            let _ = ui.redraw();
        }
        assert_eq!(ui.app().session.dock.notes.hear, hear);
        let _ = ui.typewrite("+");
        assert_eq!(sounds(&mut ui), hear, "a note is added");
        ui.app_mut().run_engine(24_000);
        let _ = ui.tap(Key::Up, Modifiers::NONE);
        assert_eq!(sounds(&mut ui), hear, "it goes up a row");
    }
}

/// Where the head of note `at`'s velocity bar is.
fn head(ui: &mut Ui, at: usize) -> Point {
    let notes = notes_of(ui, 1);
    let layout = layout(ui);
    let end = ui.app().phrase().expect("a phrase").end();
    Point::new(layout.bars(&notes, end)[at], layout.share_y(notes[at].velocity))
}

/// The velocities of the phrase, in hundredths.
fn velocities(ui: &Ui) -> Vec<i32> {
    let each = notes_of(ui, 1);
    each.iter().map(|note| (note.velocity * 100.0).round() as i32).collect()
}

/// A drag of a velocity bar sets it, in one undo step, and changes nothing else
/// of the note. The bars of a chord are side by side, so each can be taken.
#[test]
fn a_drag_of_a_velocity_bar_sets_it() {
    let mut ui = opened(vec![note(0.0, 0.0, 1.0), note(4.0, 0.0, 1.0)]);
    let before = phrase(&ui);
    let from = head(&mut ui, 1);
    let to = layout(&mut ui).share_y(0.2);
    drag(&mut ui, from, Point::new(from.x, to));
    assert_eq!(velocities(&ui), [70, 20]);
    assert_eq!(phrase(&ui), before);
    undo(&mut ui);
    assert_eq!(velocities(&ui), [70, 70]);
    assert!(!can_undo(&ui), "one step");
}

/// The bars of all selected notes change by the same amount, up to the top.
#[test]
fn the_selected_velocities_change_together() {
    let mut ui = opened(vec![note(0.0, 0.0, 1.0), note(4.0, 1.0, 1.0), note(7.0, 2.0, 1.0)]);
    let _ = ui.tap(Key::Right, Modifiers::SHIFT);
    let _ = ui.hold(Modifiers::NONE);
    let _ = ui.redraw();
    let from = head(&mut ui, 0);
    let to = layout(&mut ui).share_y(0.5);
    drag(&mut ui, from, Point::new(from.x, to));
    assert_eq!(velocities(&ui), [50, 50, 70]);
}

/// Where one of the selected notes comes to a limit, they all stop there, so the
/// differences between them stay.
#[test]
fn the_selected_notes_stop_together() {
    use super::Below;
    use super::edits::{LATEST, raised, resized};
    let all = [0, 1].into();
    let both = [note(0.0, 0.0, 1.0), note(4.0, 0.0, 2.0)];
    let lengths = |by: f32| {
        resized(&both, &all, by)
            .iter()
            .map(|note| note.length)
            .collect::<Vec<_>>()
    };
    assert_eq!(lengths(-1.0), [0.0625, 1.0625]);
    assert_eq!(lengths(LATEST), [LATEST - 1.0, LATEST]);
    let mut loud = both;
    (loud[0].velocity, loud[1].velocity) = (0.25, 0.75);
    let velocities = |by: f32| {
        raised(&loud, &all, Below::Velocity, by)
            .iter()
            .map(|note| note.velocity)
            .collect::<Vec<_>>()
    };
    assert_eq!(velocities(0.5), [0.5, 1.0]);
    assert_eq!(velocities(-0.5), [0.0, 0.5]);
    // A length that a patch has past a limit stays there.
    let past = [note(0.0, 0.0, 2.0 * LATEST), note(4.0, 0.0, 0.01)];
    assert_eq!(resized(&past, &all, 1.0), past);
    assert_eq!(resized(&past, &all, -1.0), past);
}

/// With Alt, a drag across the bars makes a straight line of them.
#[test]
fn alt_draws_a_ramp_of_velocities() {
    let mut ui = opened((0..5_u8).map(|at| note(0.0, f32::from(at), 1.0)).collect());
    let layout = layout(&mut ui);
    let (from, to) = (
        Point::new(layout.x(1.0), layout.share_y(0.2)),
        Point::new(layout.x(3.0), layout.share_y(1.0)),
    );
    let _ = ui.hold(Modifiers::ALT);
    drag(&mut ui, from, to);
    let _ = ui.hold(Modifiers::NONE);
    assert_eq!(velocities(&ui), [70, 20, 60, 100, 70]);
    undo(&mut ui);
    assert_eq!(velocities(&ui), [70; 5]);
}

/// The bars of the loop.
fn bars(ui: &Ui) -> u32 {
    ui.app().phrase().expect("a phrase").bars
}

/// A drag of the loop's end sets its length in whole bars, in one undo step, and
/// leaves every note. Escape puts it back.
#[test]
fn a_drag_of_the_end_line_sets_the_length() {
    let mut ui = opened(vec![note(0.0, 5.0, 1.0)]);
    let notes = phrase(&ui);
    let grip = |ui: &mut Ui| {
        let end = ui.app().phrase().unwrap().end();
        layout(ui).end_grip(end).expect("the end is in view").position()
    };
    let from = grip(&mut ui);
    let from = Point::new(from.x + 3.0, from.y + 6.0);
    let to = Point::new(at(&mut ui, 4.0, 0.0).x + 3.0, from.y);
    drag(&mut ui, from, to);
    assert_eq!((bars(&ui), phrase(&ui)), (1, notes.clone()));
    undo(&mut ui);
    assert_eq!(bars(&ui), 2);
    assert!(!can_undo(&ui), "one step");
    let _ = ui.move_to(from);
    let _ = ui.press();
    let _ = ui.move_to(to);
    assert_eq!(bars(&ui), 1);
    let _ = ui.tap(Key::Escape, Modifiers::NONE);
    let _ = ui.release();
    assert_eq!((bars(&ui), phrase(&ui)), (2, notes));
    assert!(!can_undo(&ui), "nothing to undo");
}

/// The bars of notes that start together stand side by side, and closer where
/// the next note starts soon: none passes its start.
#[test]
fn bars_side_by_side_stop_at_the_next_note() {
    let chord = |start: f32| [0.0, 4.0, 7.0].map(|pitch| note(pitch, start, 1.0));
    let notes = [chord(0.0).to_vec(), vec![note(0.0, 0.02, 1.0)], chord(4.0).to_vec()].concat();
    let mut ui = opened(notes.clone());
    let layout = layout(&mut ui);
    let xs = layout.bars(&notes, 8.0);
    let next = layout.x(0.02);
    assert!(next - xs[0] < crate::style::DOCK.head[0], "there is little room");
    assert!(
        xs[0] < xs[1] && xs[1] < xs[2] && xs[2] < next && xs[3] == next,
        "{xs:?}"
    );
    assert_eq!(xs[5] - xs[4], crate::style::DOCK.head[0]);
}

/// The bars of a last chord stop at the end of the loop, as at a next note, and
/// each can still be taken. Those of a chord after the end have their full room.
#[test]
fn the_bars_of_the_last_chord_stay_in_the_loop() {
    let chord = |start: f32| [0.0, 4.0, 7.0].map(|pitch| note(pitch, start, 0.05));
    let mut ui = opened([chord(7.9), chord(8.0)].concat());
    let (end, wide) = (8.0, crate::style::DOCK.head[0]);
    assert_eq!(ui.app().phrase().unwrap().end(), end);
    let line = layout(&mut ui).x(end);
    let xs = [0, 1, 2, 3, 4].map(|at| head(&mut ui, at).x);
    assert!(line - xs[0] < wide * 2.0, "there is no room for three");
    assert!(xs[0] < xs[1] && xs[1] < xs[2] && xs[2] < line, "{xs:?} {line}");
    assert_eq!(xs[4] - xs[3], wide);
    let mut ui = opened(chord(7.9).to_vec());
    let last = head(&mut ui, 2);
    let stems = ui.painted_quads(Layer::Panels);
    let stem = crate::style::DOCK.stem;
    let drawn = |x: f32| {
        let left = x.round() - stem * 0.5;
        stems.iter().any(|quad| quad.rect.x == left && quad.rect.width == stem)
    };
    assert!(drawn(last.x), "the last bar is drawn where it is taken");
    click(&mut ui, last);
    let view = &ui.app().session.dock.notes;
    assert_eq!((view.at, view.selected.clone()), (Some(2), [2].into()));
    let to = Point::new(last.x, layout(&mut ui).share_y(0.2));
    drag(&mut ui, last, to);
    assert_eq!(velocities(&ui), [70, 70, 20]);
}
