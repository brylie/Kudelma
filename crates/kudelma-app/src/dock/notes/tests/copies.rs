//! Select all, copy, cut, paste, and repeat (note-editor.md, With the
//! keyboard), each edit one undo step.

use super::{can_undo, phrase, snap, undo};
use crate::dock::notes::{FULL, Snap, copies::NO_NOTES};
use crate::dock::tests::{note, notes_of, opened};
use crate::dock::{Message as DockMessage, editor_id};
use crate::ui_test::Ui;
use kudelma_core::Notes;
use kudelma_ui_core::{Key, Modifiers};

/// The shortcut key and `letter`.
fn press(ui: &mut Ui, letter: char) {
    let _ = ui.tap(Key::Character(letter), Modifiers::platform_shortcut());
    let _ = ui.hold(Modifiers::NONE);
    let _ = ui.redraw();
}

/// The selected notes.
fn selected(ui: &Ui) -> Vec<usize> {
    ui.app().session.dock.notes.selected.iter().copied().collect()
}

/// The status line.
fn status(ui: &Ui) -> String {
    ui.app().alerts.status().to_string()
}

/// Ctrl+A selects every note, and the keys stay on theirs.
#[test]
fn select_all() {
    let mut ui = opened(vec![note(0.0, 0.0, 1.0), note(4.0, 1.0, 1.0), note(7.0, 2.0, 1.0)]);
    let _ = ui.tap(Key::Right, Modifiers::NONE);
    press(&mut ui, 'a');
    assert_eq!(selected(&ui), [0, 1, 2]);
    assert_eq!(ui.app().session.dock.notes.at, Some(1));
    assert!(!can_undo(&ui));
}

/// A repeat goes by whole Snap steps, so notes that end before the line, or
/// begin after it, keep time. With Snap off it follows at once.
#[test]
fn a_repeat_keeps_time() {
    for (choice, start) in [
        (Snap::Beat, 3.5),
        (Snap::Bar, 4.5),
        (Snap::Length("1/8", 6), 3.0),
        (Snap::Off, 2.75),
    ] {
        let mut ui = opened(vec![note(0.0, 0.5, 1.0), note(4.0, 1.5, 1.25)]);
        snap(&mut ui, choice);
        press(&mut ui, 'a');
        press(&mut ui, 'd');
        let copies = [(0.0, start, 1.0), (4.0, start + 1.0, 1.25)];
        assert_eq!(phrase(&ui)[2..], copies, "{choice:?}");
        assert_eq!(selected(&ui), [2, 3], "the copies, for the next repeat");
        assert_eq!(status(&ui), "2 notes repeated.");
        undo(&mut ui);
        assert_eq!(phrase(&ui).len(), 2);
        assert!(!can_undo(&ui), "one step");
    }
}

/// Copy changes nothing, and paste puts the notes after the selected ones, as
/// one step, with their velocity.
#[test]
fn copy_and_paste() {
    let mut loud = note(4.0, 1.0, 1.0);
    loud.velocity = 0.9;
    let mut ui = opened(vec![note(0.0, 0.0, 1.0), loud, note(7.0, 2.0, 2.0)]);
    let _ = ui.tap(Key::Right, Modifiers::NONE);
    press(&mut ui, 'c');
    assert_eq!(status(&ui), "Note copied.");
    assert!(!can_undo(&ui));
    let _ = ui.tap(Key::Right, Modifiers::NONE);
    press(&mut ui, 'v');
    assert_eq!(phrase(&ui)[3], (4.0, 4.0, 1.0), "after the last note");
    assert_eq!(notes_of(&ui, 1)[3].velocity, 0.9);
    assert_eq!(selected(&ui), [3]);
    assert_eq!(status(&ui), "Note pasted.");
    let _ = ui.tap(Key::Left, Modifiers::NONE);
    let _ = ui.redraw();
    assert!(
        status(&ui).starts_with("+ adds a note"),
        "the next key brings the hint back"
    );
    undo(&mut ui);
    assert_eq!(phrase(&ui).len(), 3);
    assert!(!can_undo(&ui));
}

/// Notes go from one tile to another. In a phrase with nothing selected they
/// keep their places.
#[test]
fn a_paste_in_another_tile_keeps_the_places() {
    let mut ui = opened(vec![note(0.0, 1.5, 1.0), note(4.0, 3.0, 1.0)]);
    press(&mut ui, 'a');
    press(&mut ui, 'x');
    ui.send(crate::Message::Dock(DockMessage::Choose(1)));
    let _ = ui.redraw();
    ui.focus(&editor_id());
    press(&mut ui, 'a');
    let _ = ui.tap(Key::Delete, Modifiers::NONE);
    let _ = ui.redraw();
    assert_eq!(notes_of(&ui, 2), []);
    press(&mut ui, 'v');
    assert_eq!(notes_of(&ui, 2), [note(0.0, 1.5, 1.0), note(4.0, 3.0, 1.0)]);
}

/// Cut copies and takes the notes out, as one step.
#[test]
fn cut_takes_the_notes_out() {
    let mut ui = opened(vec![note(0.0, 0.0, 1.0), note(4.0, 1.0, 1.0)]);
    press(&mut ui, 'x');
    assert_eq!(phrase(&ui), [(4.0, 1.0, 1.0)]);
    assert_eq!(status(&ui), "Note cut.");
    let text = ui.clipboard().expect("the note").to_string();
    assert_eq!(
        text,
        "Notes(notes: [\n    Note(pitch: 0.0, start: 0.0, length: 1.0, velocity: 0.7),\n])\n"
    );
    undo(&mut ui);
    assert_eq!(phrase(&ui).len(), 2);
    assert!(!can_undo(&ui));
}

/// With nothing selected, copy leaves the clipboard as it is. Text that is no
/// notes, or an empty clipboard, pastes nothing and says so.
#[test]
fn nothing_to_copy_or_to_paste() {
    let mut ui = opened(Vec::new());
    for text in [None, Some("hello"), Some("Notes(notes: [])"), Some("Curve(points: [])")] {
        ui.set_clipboard(text.map(str::to_string));
        for letter in ['c', 'x', 'd'] {
            press(&mut ui, letter);
        }
        assert_eq!(ui.clipboard(), text);
        press(&mut ui, 'v');
        assert_eq!(status(&ui), NO_NOTES);
    }
    assert_eq!(phrase(&ui), []);
    assert!(!can_undo(&ui));
}

/// A repeat that would go over the most notes a phrase has changes nothing.
#[test]
fn a_repeat_past_the_most_notes_is_refused() {
    let many = (0..Notes::MAX_NOTES * 3 / 5).map(|at| note(0.0, at as f32 * 0.1, 0.1));
    let mut ui = opened(many.collect());
    press(&mut ui, 'a');
    press(&mut ui, 'd');
    assert_eq!(phrase(&ui).len(), Notes::MAX_NOTES * 3 / 5);
    assert_eq!(status(&ui), FULL);
    assert!(!can_undo(&ui));
}
