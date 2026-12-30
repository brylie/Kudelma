//! In learn mode the note editor changes nothing, and says why: it may be open
//! since before the mode began (midi-learn.md, Making a mapping).

use super::fields::{go_to, tap, type_in};
use super::*;
use crate::dock::notes::Message;
use crate::dock::notes::fields::Field;
use crate::ui_test::Ui;
use kudelma_canvas::SAFE_HINT;

/// Turns learn mode on or off.
fn toggle_learn(ui: &mut Ui) {
    ui.send(crate::Message::Learn(crate::learn::Message::Toggle));
    let _ = ui.redraw();
}

/// The editor with three notes and the keys on the first, and learn mode on
/// when `learning`.
fn three(learning: bool) -> Ui {
    let mut ui = opened(vec![note(0.0, 0.0, 1.0), note(4.0, 2.0, 1.0), note(7.0, 4.0, 1.0)]);
    if learning {
        toggle_learn(&mut ui);
    }
    ui
}

/// What the module holds: its notes to the last bit, its length, and how many
/// steps Undo can take back.
fn held(ui: &Ui) -> (Vec<Note>, u32, usize) {
    let bars = ui.app().phrase().expect("a phrase").bars;
    (notes_of(ui, 1), bars, ui.app().session.edits.history.len())
}

/// What the status line says.
fn status(ui: &Ui) -> String {
    ui.app().ui_snapshot().status
}

/// Does `act` with learn mode off, where it changes the phrase, and on, where it
/// changes nothing and the line says why.
fn is_refused(what: &str, act: impl Fn(&mut Ui)) {
    for learning in [false, true] {
        let mut ui = three(learning);
        let before = held(&ui);
        ui.app_mut().alerts.say(String::new());
        act(&mut ui);
        pause(&mut ui);
        let _ = ui.redraw();
        assert_eq!(held(&ui) == before, learning, "{what}, learning: {learning}");
        assert_eq!(status(&ui) == SAFE_HINT, learning, "{what}: {}", status(&ui));
    }
}

/// No press or drag of the pointer changes a note, its velocity, or the loop.
#[test]
fn the_pointer_changes_nothing() {
    is_refused("a click on an empty place", |ui| {
        let place = at(ui, 1.5, 9.0);
        click(ui, place);
    });
    is_refused("a drag of a note", |ui| {
        let (from, to) = (at(ui, 0.3, 0.0), at(ui, 1.3, 2.0));
        drag(ui, from, to);
    });
    is_refused("a double-click on a note", |ui| {
        let place = at(ui, 0.3, 0.0);
        click(ui, place);
        click(ui, place);
    });
    is_refused("a drag of a velocity bar", |ui| {
        let layout = layout(ui);
        let x = layout.x(0.0) + 1.0;
        let y = |share: f32| layout.below.y + layout.below.height * (1.0 - share);
        drag(ui, Point::new(x, y(0.4)), Point::new(x, y(0.2)));
    });
    is_refused("a drag of the loop's end", |ui| {
        let layout = layout(ui);
        let y = layout.notes.y - 4.0;
        let end = ui.app().phrase().expect("a phrase").end();
        drag(ui, Point::new(layout.x(end), y), Point::new(layout.x(end * 0.5), y));
    });
}

/// No key changes a note, and no key takes hold of one.
#[test]
fn the_keys_change_nothing() {
    let shortcut = Modifiers::platform_shortcut();
    is_refused("Delete", |ui| tap(ui, Key::Delete, Modifiers::NONE));
    is_refused("cut", |ui| tap(ui, Key::Character('x'), shortcut));
    is_refused("repeat", |ui| tap(ui, Key::Character('d'), shortcut));
    is_refused("plus", |ui| {
        let _ = ui.typewrite("+");
    });
    is_refused("a held note", |ui| {
        tap(ui, Key::Enter, Modifiers::NONE);
        tap(ui, Key::Up, Modifiers::NONE);
        if ui.app().session.learn.is_on() {
            assert!(!ui.app().session.dock.notes.held);
            // Up went to another note, so ask once more.
            tap(ui, Key::Enter, Modifiers::NONE);
        }
    });
}

/// No number field changes a note: not by an arrow, by typing, or by a screen
/// reader.
#[test]
fn the_fields_change_nothing() {
    is_refused("an arrow", |ui| {
        go_to(ui, Field::Note);
        tap(ui, Key::Up, Modifiers::NONE);
    });
    is_refused("a typed value", |ui| type_in(ui, Field::Velocity, "35"));
    is_refused("the loop's length", |ui| {
        tap(ui, Key::Tab, Modifiers::SHIFT);
        tap(ui, Key::Right, Modifiers::NONE);
        assert_eq!(ui.app().focus, Some(Field::Loop.id()));
        tap(ui, Key::Up, Modifiers::NONE);
    });
    is_refused("a screen reader's step", |ui| {
        ui.a11y_action(&Field::Note.id(), accesskit::Action::Increment);
    });
}

/// Selecting, copying, scrolling, zooming, and closing work as always.
#[test]
fn looking_and_closing_still_work() {
    let mut ui = three(true);
    let before = held(&ui);
    let place = at(&mut ui, 2.3, 4.0);
    click(&mut ui, place);
    assert_eq!(ui.app().session.dock.notes.at, Some(1), "a click selects");
    tap(&mut ui, Key::Right, Modifiers::NONE);
    assert_eq!(ui.app().session.dock.notes.at, Some(2), "a key selects");
    tap(&mut ui, Key::Character('a'), Modifiers::platform_shortcut());
    assert_eq!(ui.app().session.dock.notes.selected.len(), 3);
    tap(&mut ui, Key::Character('c'), Modifiers::platform_shortcut());
    assert!(ui.clipboard().is_some(), "a copy changes no note");
    let span = ui.app().session.dock.notes.span;
    tap(&mut ui, Key::Character('='), Modifiers::platform_shortcut());
    assert!(ui.app().session.dock.notes.span < span, "a key zooms");
    let _ = ui.move_to(place);
    let view = ui.app().session.dock.notes.clone();
    wheel(&mut ui, 3.0);
    assert_ne!(ui.app().session.dock.notes, view, "the wheel scrolls");
    assert_eq!(held(&ui), before);
    tap(&mut ui, Key::Enter, Modifiers::platform_shortcut());
    assert_eq!(ui.app().session.dock.shown, None, "it closes");
}

/// A drag on its way when the mode begins ends there: what it did stays, as one
/// undo step, and the rest of the drag does nothing. A knob's drag does the same.
#[test]
fn a_drag_ends_where_it_is_as_the_mode_begins() {
    let mut ui = three(false);
    let (from, to, far) = (at(&mut ui, 0.3, 0.0), at(&mut ui, 1.3, 0.0), at(&mut ui, 3.3, 0.0));
    let (before, _, steps) = held(&ui);
    let _ = ui.move_to(from);
    let _ = ui.press();
    let _ = ui.move_to(to);
    let _ = ui.redraw();
    let moved = notes_of(&ui, 1);
    assert_ne!(moved, before);
    toggle_learn(&mut ui);
    let _ = ui.move_to(far);
    let _ = ui.release();
    let _ = ui.redraw();
    assert_eq!(notes_of(&ui, 1), moved);
    assert_eq!(status(&ui), SAFE_HINT);
    assert_eq!(held(&ui).2, steps + 1, "one step");
    undo(&mut ui);
    assert_eq!(notes_of(&ui, 1), before);
}

/// A field that is open when the mode begins closes with no change, as a knob's
/// does, and the keys let go of a note they hold.
#[test]
fn an_open_field_and_a_held_note_are_let_go() {
    let mut ui = three(false);
    tap(&mut ui, Key::Enter, Modifiers::NONE);
    assert!(ui.app().session.dock.notes.held);
    go_to(&mut ui, Field::Note);
    let before = held(&ui);
    tap(&mut ui, Key::Enter, Modifiers::NONE);
    let _ = ui.typewrite("E4");
    assert!(ui.app().field_draft().is_some());
    toggle_learn(&mut ui);
    assert_eq!(ui.app().field_draft(), None);
    assert!(!ui.app().session.dock.notes.held);
    assert_eq!(held(&ui), before);
}

/// Escape on the notes or on a number field ends the mode, as the words say, and
/// then edits work.
#[test]
fn escape_ends_the_mode_from_the_dock() {
    let mut ui = three(true);
    go_to(&mut ui, Field::Note);
    tap(&mut ui, Key::Escape, Modifiers::NONE);
    assert!(!ui.app().session.learn.is_on(), "from a field");
    let mut ui = three(true);
    tap(&mut ui, Key::Escape, Modifiers::NONE);
    assert!(!ui.app().session.learn.is_on(), "from the notes");
    assert_eq!(ui.app().session.dock.shown, Some(1), "the dock stays open");
    let before = held(&ui);
    let place = at(&mut ui, 1.5, 9.0);
    click(&mut ui, place);
    assert_ne!(held(&ui), before);
}

/// A paste or a cut that was asked for before the mode began changes nothing
/// when the clipboard answers after it.
#[test]
fn a_late_answer_of_the_clipboard_changes_nothing() {
    is_refused("a late paste", |ui| {
        tap(ui, Key::Character('c'), Modifiers::platform_shortcut());
        let text = ui.clipboard().expect("the note").to_string();
        let app = ui.app();
        let answer = Message::Pasted {
            module: app.phrase().expect("a phrase").module,
            generation: app.generation,
            text: kudelma_ui::ClipboardText::Text(text),
        };
        ui.send(crate::Message::Dock(crate::dock::Message::Notes(answer)));
    });
    for learning in [false, true] {
        let mut ui = three(false);
        let before = held(&ui).0;
        ui.app_mut().notes_message(Message::Copy(true));
        if learning {
            ui.app_mut().learn_message(crate::learn::Message::Toggle);
        }
        ui.app_mut().answer_write(kudelma_ui::ClipboardWritten::Accepted);
        assert_eq!(held(&ui).0 == before, learning, "a late cut, learning: {learning}");
        assert_eq!(status(&ui) == SAFE_HINT, learning, "{}", status(&ui));
    }
}
