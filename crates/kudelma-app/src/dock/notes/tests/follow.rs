//! What the editor holds on to stays right when the phrase changes under it: a
//! value being typed, the selected notes, and the note the keys are on
//! (note-editor.md).

use super::fields::{go_to, tap};
use super::{at, can_undo, click, drag, pause, phrase, undo, velocities};
use crate::dock::editor_id;
use crate::dock::notes::fields::Field;
use crate::dock::tests::{note, opened};
use crate::ui_test::Ui;
use kudelma_core::{ModuleId, Note, Notes, SlotData};
use kudelma_ui_core::{Key, Modifiers};
use std::collections::BTreeSet;
use std::sync::Arc;

/// The note the keys are on, and the selected notes.
fn place(ui: &Ui) -> (Option<usize>, BTreeSet<usize>) {
    let view = &ui.app().session.dock.notes;
    (view.at, view.selected.clone())
}

/// Types 20 in Velocity, with no Enter.
fn typing_velocity(ui: &mut Ui) {
    go_to(ui, Field::Velocity);
    tap(ui, Key::Enter, Modifiers::NONE);
    let _ = ui.typewrite("20");
}

/// Makes `notes` the phrase, as a change from outside the editor does.
fn change_from_outside(ui: &mut Ui, notes: Vec<Note>) {
    let app = ui.app_mut();
    let slot = app.note_slot(1).expect("it holds notes");
    let (notes, _) = Notes::new(notes);
    app.begin_edit();
    app.put_unsent(ModuleId(1), slot, SlotData::Notes(Arc::new(notes)), false);
    // Any message settles the update.
    ui.send(crate::Message::Tick);
    let _ = ui.redraw();
}

/// A value typed with no Enter stays when the next press draws a note, and when
/// it drags one.
#[test]
fn a_typed_value_stays_when_a_press_edits_the_notes() {
    let mut ui = opened(vec![note(0.0, 0.0, 1.0)]);
    typing_velocity(&mut ui);
    let empty = at(&mut ui, 4.4, 2.0);
    click(&mut ui, empty);
    assert_eq!(phrase(&ui), [(0.0, 0.0, 1.0), (2.0, 4.0, 1.0)]);
    assert_eq!(velocities(&ui), [20, 70]);

    let mut ui = opened(vec![note(0.0, 0.0, 1.0)]);
    typing_velocity(&mut ui);
    let (from, to) = (at(&mut ui, 0.4, 0.0), at(&mut ui, 2.4, 3.0));
    drag(&mut ui, from, to);
    assert_eq!(phrase(&ui), [(3.0, 2.0, 1.0)]);
    assert_eq!(velocities(&ui), [20]);

    // It is for the note it was typed for, and not for the pressed one.
    let mut ui = opened(vec![note(0.0, 0.0, 1.0), note(3.0, 2.0, 1.0)]);
    typing_velocity(&mut ui);
    let (from, to) = (at(&mut ui, 2.4, 3.0), at(&mut ui, 4.4, 3.0));
    drag(&mut ui, from, to);
    assert_eq!(phrase(&ui), [(0.0, 0.0, 1.0), (3.0, 4.0, 1.0)]);
    assert_eq!(velocities(&ui), [20, 70]);
}

/// A press on an empty place of a full phrase draws nothing, and its drag
/// changes no other note.
#[test]
fn a_full_phrase_takes_no_note_and_keeps_its_own() {
    let full = (0..Notes::MAX_NOTES).map(|at| note(0.0, at as f32 * 0.01, 0.01));
    let mut ui = opened(full.collect());
    let before = phrase(&ui);
    let (from, to) = (at(&mut ui, 1.4, 4.0), at(&mut ui, 5.4, 4.0));
    drag(&mut ui, from, to);
    assert_eq!(phrase(&ui), before);
}

/// After an undo that brings a note back, and after its redo, the selection is on the same note as
/// before, and Delete removes that one.
#[test]
fn an_undo_leaves_the_selection_on_its_note() {
    let mut ui = opened(vec![note(0.0, 0.0, 1.0), note(4.0, 1.0, 1.0), note(7.0, 2.0, 1.0)]);
    tap(&mut ui, Key::Delete, Modifiers::NONE);
    assert_eq!(phrase(&ui), [(4.0, 1.0, 1.0), (7.0, 2.0, 1.0)]);
    assert_eq!(place(&ui), (Some(0), [0].into()));
    undo(&mut ui);
    assert_eq!(phrase(&ui).len(), 3);
    assert_eq!(place(&ui), (Some(1), [1].into()), "still on E4");
    let mut redo = Modifiers::platform_shortcut();
    redo.shift = true;
    tap(&mut ui, Key::Character('z'), redo);
    assert_eq!(phrase(&ui).len(), 2);
    assert_eq!(place(&ui), (Some(0), [0].into()), "a redo too");
    undo(&mut ui);
    assert_eq!(place(&ui), (Some(1), [1].into()));
    tap(&mut ui, Key::Delete, Modifiers::NONE);
    assert_eq!(phrase(&ui), [(0.0, 0.0, 1.0), (7.0, 2.0, 1.0)]);
}

/// An undo that takes the note away leaves the keys on none, with the focus in
/// the editor: Enter holds nothing, and an arrow goes to the first note.
#[test]
fn an_undo_of_a_new_note_leaves_the_keys_on_none() {
    let mut ui = opened(vec![note(0.0, 0.0, 1.0)]);
    let _ = ui.typewrite("+");
    let _ = ui.redraw();
    assert_eq!(place(&ui), (Some(1), [1].into()));
    undo(&mut ui);
    assert_eq!(place(&ui), (None, [].into()));
    assert!(ui.app().notes_have_focus());
    let status = ui.app().ui_snapshot().status;
    assert!(!status.contains("Holding"), "{status}");
    tap(&mut ui, Key::Enter, Modifiers::NONE);
    assert!(!ui.app().session.dock.notes.held);
    tap(&mut ui, Key::Right, Modifiers::NONE);
    assert_eq!(place(&ui), (Some(0), [0].into()));
}

/// An undo of a move keeps the moved note selected, and held.
#[test]
fn an_undo_of_a_move_keeps_its_note() {
    let mut ui = opened(vec![note(0.0, 0.0, 1.0), note(4.0, 1.0, 1.0)]);
    tap(&mut ui, Key::Enter, Modifiers::NONE);
    tap(&mut ui, Key::Up, Modifiers::NONE);
    assert_eq!(phrase(&ui)[0], (1.0, 0.0, 1.0));
    undo(&mut ui);
    assert_eq!(phrase(&ui)[0], (0.0, 0.0, 1.0));
    assert_eq!(place(&ui), (Some(0), [0].into()));
    assert!(ui.app().session.dock.notes.held);
}

/// Escape while a note is drawn gives back the place the keys had.
#[test]
fn escape_while_drawing_gives_the_place_back() {
    let mut ui = opened(vec![note(0.0, 0.0, 1.0), note(4.0, 1.0, 1.0)]);
    tap(&mut ui, Key::Right, Modifiers::NONE);
    let (from, to) = (at(&mut ui, 4.4, 2.0), at(&mut ui, 6.4, 2.0));
    let _ = ui.move_to(from);
    let _ = ui.press();
    let _ = ui.move_to(to);
    let _ = ui.redraw();
    assert_eq!(place(&ui), (Some(2), [2].into()));
    tap(&mut ui, Key::Escape, Modifiers::NONE);
    let _ = ui.release();
    assert_eq!(place(&ui), (Some(1), [1].into()));
    tap(&mut ui, Key::Left, Modifiers::NONE);
    assert_eq!(place(&ui).0, Some(0));
}

/// When the number fields go, because their note did, the focus goes to the
/// editor, so the arrows do not resize the dock.
#[test]
fn the_focus_goes_to_the_editor_when_the_fields_go() {
    let mut ui = opened(vec![note(0.0, 0.0, 1.0)]);
    let _ = ui.typewrite("+");
    let _ = ui.redraw();
    tap(&mut ui, Key::Enter, Modifiers::NONE);
    go_to(&mut ui, Field::Start);
    let height = ui.app().dock_height();
    undo(&mut ui);
    assert_eq!(phrase(&ui).len(), 1);
    assert_eq!(ui.app().focus.as_ref(), Some(&editor_id()));
    tap(&mut ui, Key::Up, Modifiers::NONE);
    assert_eq!(ui.app().dock_height(), height);
    assert_eq!(place(&ui).0, Some(0), "the arrow goes to the first note");
}

/// A change from outside keeps the selection on its notes where they are still
/// there, and clears it where one is not.
#[test]
fn a_change_from_outside_never_moves_the_selection_to_another_note() {
    let (c, e, g) = (note(0.0, 0.0, 1.0), note(4.0, 1.0, 1.0), note(7.0, 2.0, 1.0));
    let mut ui = opened(vec![c, e, g]);
    tap(&mut ui, Key::Right, Modifiers::NONE);
    tap(&mut ui, Key::Right, Modifiers::SHIFT);
    assert_eq!(place(&ui), (Some(2), [1, 2].into()));
    change_from_outside(&mut ui, vec![g, c, e]);
    assert_eq!(place(&ui), (Some(0), [0, 2].into()));
    change_from_outside(&mut ui, vec![c, e]);
    assert_eq!(place(&ui), (None, [].into()), "G4 is gone");
}

/// Two selected notes that change places keep the keys on their own note.
#[test]
fn the_keys_follow_a_note_to_a_place_that_was_selected() {
    let (c, e, g) = (note(0.0, 0.0, 1.0), note(4.0, 1.0, 1.0), note(7.0, 2.0, 1.0));
    let mut ui = opened(vec![c, e, g]);
    ui.app_mut().session.dock.notes.selected = [0, 1].into();
    ui.app_mut().session.dock.notes.at = Some(0);
    change_from_outside(&mut ui, vec![e, c, g]);
    assert_eq!(place(&ui), (Some(1), [0, 1].into()));
}

/// A note that was moved onto another one like it comes back alone: the
/// selection does not go to the one that stayed.
#[test]
fn an_undo_does_not_take_a_note_that_stayed() {
    let mut ui = opened(vec![note(0.0, 0.0, 1.0), note(0.0, 1.0, 1.0)]);
    let (from, to) = (at(&mut ui, 0.4, 0.0), at(&mut ui, 1.4, 0.0));
    drag(&mut ui, from, to);
    assert_eq!(phrase(&ui), [(0.0, 1.0, 1.0), (0.0, 1.0, 1.0)]);
    undo(&mut ui);
    assert_eq!(phrase(&ui), [(0.0, 0.0, 1.0), (0.0, 1.0, 1.0)]);
    assert_eq!(place(&ui), (Some(0), [0].into()));
}

/// A question that opens in the middle of a drag gives the drag up.
#[test]
fn a_question_gives_up_a_drag() {
    let mut ui = opened(vec![note(0.0, 0.0, 1.0)]);
    let (from, to) = (at(&mut ui, 0.4, 0.0), at(&mut ui, 3.4, 5.0));
    let _ = ui.move_to(from);
    let _ = ui.press();
    let _ = ui.move_to(to);
    let _ = ui.redraw();
    assert_eq!(phrase(&ui), [(5.0, 3.0, 1.0)]);
    ask(&mut ui);
    let _ = ui.release();
    assert_eq!(phrase(&ui), [(0.0, 0.0, 1.0)]);
    assert!(!can_undo(&ui));

    // The dock's edge goes back too.
    let mut ui = opened(vec![note(0.0, 0.0, 1.0)]);
    let height = ui.app().dock_height();
    let edge = ui.box_of(&crate::dock::edge_id()).center();
    let _ = ui.move_to(edge);
    let _ = ui.press();
    let _ = ui.move_to(kudelma_ui_core::Point::new(edge.x, edge.y - 40.0));
    let _ = ui.redraw();
    assert_ne!(ui.app().dock_height(), height);
    ask(&mut ui);
    let _ = ui.release();
    assert_eq!(ui.app().dock_height(), height);
}

/// Opens a question over the window.
fn ask(ui: &mut Ui) {
    let question = crate::question::Question::error("A question".to_string());
    ui.app_mut().overlays.ask(question);
    let _ = ui.redraw();
    assert!(ui.app().overlays.question.is_some(), "the question is open");
}

/// Of two notes on one place the selected one is drawn on top, and a press takes
/// that one.
#[test]
fn a_press_takes_the_selected_note_of_two() {
    let mut ui = opened(vec![note(0.0, 0.0, 2.0), note(0.0, 1.0, 2.0)]);
    let alone = at(&mut ui, 0.3, 0.0);
    click(&mut ui, alone);
    assert_eq!(place(&ui).0, Some(0));
    pause(&mut ui);
    let (both, to) = (at(&mut ui, 1.3, 0.0), at(&mut ui, 1.3, 3.0));
    drag(&mut ui, both, to);
    assert_eq!(phrase(&ui), [(3.0, 0.0, 2.0), (0.0, 1.0, 2.0)]);
}

/// Typing in a field that the probe menu covers changes nothing.
#[test]
fn a_field_under_a_menu_changes_nothing() {
    let mut ui = opened(vec![note(0.0, 0.0, 1.0)]);
    go_to(&mut ui, Field::Velocity);
    let out = ui.output(1, "pitch");
    let _ = ui.move_to(out);
    for event in [
        kudelma_ui_core::PointerEvent::Pressed(kudelma_ui_core::PointerButton::Right),
        kudelma_ui_core::PointerEvent::Released(kudelma_ui_core::PointerButton::Right),
    ] {
        ui.step(&[crate::ui_test::Input::pointer(event)]);
    }
    let _ = ui.redraw();
    assert!(ui.app().overlays.probe_menu().is_some(), "the menu is open");
    ui.send(crate::Message::Dock(crate::dock::Message::Notes(
        crate::dock::notes::Message::Type(Field::Velocity, "20".into()),
    )));
    ui.send(crate::Message::Dock(crate::dock::Message::Notes(
        crate::dock::notes::Message::Enter,
    )));
    let _ = ui.redraw();
    assert_eq!(velocities(&ui), [70]);
}

/// The page that turns as the phrase plays leaves alone what is being typed, and
/// so do the switches of the title row.
#[test]
fn what_changes_no_note_leaves_the_typed_text() {
    use crate::dock::notes::Message;
    let mut ui = opened(vec![note(0.0, 0.0, 1.0)]);
    typing_velocity(&mut ui);
    for message in [Message::Page, Message::Follow, Message::OnlyScale(true)] {
        ui.send(crate::Message::Dock(crate::dock::Message::Notes(message)));
    }
    let _ = ui.redraw();
    assert_eq!(velocities(&ui), [70]);
    assert!(ui.app().session.dock.notes.draft.is_some(), "still typing");
}

/// The zoom keys turn Follow off, as every other way to change the view does.
#[test]
fn the_zoom_keys_turn_follow_off() {
    let mut ui = opened(vec![note(0.0, 0.0, 1.0)]);
    assert!(ui.app().session.dock.notes.follow);
    let _ = ui.tap(Key::Character('='), Modifiers::platform_shortcut());
    let _ = ui.redraw();
    assert!(!ui.app().session.dock.notes.follow);
}
