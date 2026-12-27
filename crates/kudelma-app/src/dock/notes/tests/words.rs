//! What a screen reader is given of the notes.

use crate::dock::notes::words;
use crate::dock::tests::{note, opened};
use crate::dock::{dock_id, editor_id};
use accesskit::{Action, Role};
use kudelma_core::Note;
use kudelma_ui_core::{Key, Modifiers};

/// The examples of the specification, word for word.
#[test]
fn a_note_is_said_as_the_specification_has_it() {
    let said = |pitch: f32, start: f32, length: f32, velocity: f32, chance: f32| {
        let drawn = Note {
            velocity,
            chance,
            ..note(pitch, start, length)
        };
        words::note(&drawn, 4.0, 1.0)
    };
    assert_eq!(
        said(9.0, 5.5, 0.5, 0.5, 1.0),
        "A4, bar 2 beat 2 and a half, one eighth long, velocity 50%."
    );
    assert_eq!(
        said(11.0, 6.0, 2.0, 0.7, 0.6),
        "B4, bar 2 beat 3, 2 beats long, velocity 70%, chance 60%."
    );
    assert_eq!(said(0.0, 0.0, 4.0, 0.6, 1.0), "C4, bar 1, 4 beats long, velocity 60%.");
    assert_eq!(words::moved(&note(11.0, 6.0, 1.0), 4.0, 1.0), "B4, bar 2 beat 3.");
}

/// The dock is a region with the tile's name. The notes are options of a list
/// in the order they play, with the chord a note is in, and the focus is on the
/// one the keys are on.
#[test]
fn the_tree_has_each_note_in_order() {
    let mut ui = opened(vec![note(4.0, 0.0, 4.0), note(0.0, 0.0, 4.0), note(12.0, 0.0, 4.0)]);
    let tree = ui.a11y_tree();
    let dock = tree.node_by_id(&dock_id());
    assert_eq!(dock.role(), Role::Region);
    let name = dock.name().unwrap().to_string();
    assert!(name.starts_with("Notes of Note Cycle"), "{name}");
    let list = tree.node_by_id(&editor_id());
    assert_eq!(list.role(), Role::ListBox);
    let first = tree.node_by_id(&editor_id().with("note").with(1_u64));
    assert_eq!(first.role(), Role::ListBoxOption);
    assert_eq!(
        first.name(),
        Some("C4, bar 1, 4 beats long, velocity 70%. Starts with E4 and C5.")
    );
    assert_eq!(ui.app().focus.as_ref(), Some(&editor_id().with("note").with(1_u64)));
}

/// A screen reader's Focus and Click on a note go to it.
#[test]
fn a_screen_reader_reaches_a_note() {
    for action in [Action::Focus, Action::Click] {
        let mut ui = opened(vec![note(0.0, 0.0, 1.0), note(4.0, 2.0, 1.0)]);
        let _ = ui.tap(Key::Escape, Modifiers::NONE);
        let _ = ui.redraw();
        ui.a11y_action(&editor_id().with("note").with(1_u64), action);
        let _ = ui.redraw();
        assert_eq!(ui.app().session.dock.notes.at, Some(1), "{action:?}");
    }
}

/// Each chord names its own notes only, also for notes that are stored in
/// another order than they play.
#[test]
fn each_chord_names_its_own_notes() {
    let mut ui = opened(vec![
        note(7.0, 2.0, 1.0),
        note(0.0, 0.0, 1.0),
        note(4.0, 2.0, 1.0),
        note(9.0, 4.0, 1.0),
        note(5.0, 0.0, 1.0),
    ]);
    let tree = ui.a11y_tree();
    let ends = |at: u64| {
        let node = tree.node_by_id(&editor_id().with("note").with(at));
        let name = node.name().unwrap().to_string();
        name.split_once(" Starts with ").map(|(_, with)| with.to_string())
    };
    let with: Vec<_> = (0..5).map(ends).collect();
    assert_eq!(
        with.iter().map(Option::as_deref).collect::<Vec<_>>(),
        [Some("E4."), Some("F4."), Some("G4."), None, Some("C4.")]
    );
}
