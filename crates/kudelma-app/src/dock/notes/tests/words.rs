//! What a screen reader is given of the notes.

use crate::dock::notes::words;
use crate::dock::tests::{note, opened};
use crate::dock::{dock_id, editor_id};
use crate::ui_test::Ui;
use accesskit::{Action, Role};
use kudelma_core::Note;
use kudelma_ui_core::{IdKey, Key, Modifiers};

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

/// The box Below is a button that says its choice, and what a press does.
#[test]
fn the_two_way_box_says_its_choice() {
    let mut ui = opened(vec![note(0.0, 0.0, 1.0)]);
    let id = crate::dock::below_id();
    for (name, says) in [
        ("Below: Velocity", "Press for Chance."),
        ("Below: Chance", "Press for Velocity."),
    ] {
        let tree = ui.a11y_tree();
        let choice = tree.node_by_id(&id);
        assert_eq!((choice.role(), choice.name()), (Role::Button, Some(name)));
        assert_eq!(choice.description(), Some(says));
        ui.a11y_action(&id, Action::Click);
        let _ = ui.redraw();
    }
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

/// A screen reader's Click on a note plays it, as a press of the pointer does.
/// Its Focus, and a Click on a velocity bar, play nothing.
#[test]
fn a_screen_reader_s_click_plays_the_note() {
    let part = |path: Vec<IdKey>| path.into_iter().fold(editor_id(), |id, key| id.with(key));
    for (path, action, plays) in [
        (words::path(1), Action::Focus, false),
        (words::path(1), Action::Click, true),
        (words::bar_path(0), Action::Click, false),
    ] {
        let mut ui = super::stopped(vec![note(0.0, 0.0, 1.0), note(4.0, 2.0, 1.0)]);
        // The bars are in the tree while the keys are on one.
        let _ = ui.tap(Key::Tab, Modifiers::NONE);
        let _ = ui.redraw();
        ui.a11y_action(&part(path), action);
        assert_eq!(super::struck(&mut ui), plays, "{action:?}");
    }
}

/// Focus on a velocity goes to its bar, and Focus on a note comes back from the
/// bars.
#[test]
fn a_screen_reader_goes_between_a_note_and_its_velocity() {
    let mut ui = opened(vec![note(0.0, 0.0, 1.0), note(4.0, 2.0, 1.0)]);
    let place = |ui: &Ui| (ui.app().session.dock.notes.at, ui.app().session.dock.notes.below);
    let part = |path: Vec<IdKey>| path.into_iter().fold(editor_id(), |id, key| id.with(key));
    ui.a11y_action(&part(words::path(0)), Action::Focus);
    let _ = ui.redraw();
    // The bar is in the tree while the keys are on it.
    let _ = ui.tap(Key::Tab, Modifiers::NONE);
    let _ = ui.redraw();
    ui.a11y_action(&part(words::bar_path(0)), Action::Focus);
    let _ = ui.redraw();
    assert_eq!(place(&ui), (Some(0), true));
    ui.a11y_action(&part(words::path(1)), Action::Focus);
    let _ = ui.redraw();
    assert_eq!(place(&ui), (Some(1), false));
}

/// A screen reader hears what each key did, and the line goes on saying that the
/// keys hold a note. A refusal keeps the line.
#[test]
fn what_a_key_did_is_spoken() {
    let heard = |ui: &Ui| {
        let alerts = &ui.app().alerts;
        assert!(alerts.spoken().is_some(), "{:?} is spoken", alerts.status());
        (alerts.status().to_string(), alerts.spoken_words().map(str::to_string))
    };
    let mut ui = opened(vec![note(0.0, 1.0, 1.0)]);
    let press = |ui: &mut Ui, key: Key| {
        let _ = ui.tap(key, Modifiers::NONE);
        let _ = ui.redraw();
    };
    press(&mut ui, Key::Right);
    press(&mut ui, Key::Enter);
    let (line, words) = heard(&ui);
    assert!(line.starts_with("Holding C4"), "{line}");
    assert_eq!(words.as_deref(), Some(words::HELD));
    press(&mut ui, Key::Up);
    let (line, words) = heard(&ui);
    assert!(
        line.starts_with("Holding C#4") || line.starts_with("Holding C♯4"),
        "{line}"
    );
    assert!(!words.expect("the move").starts_with("Holding"));
    press(&mut ui, Key::Enter);
    assert_eq!(heard(&ui), (words::LET_GO.to_string(), None));

    // Over a whole bar, 64 to a step, as each note's words name the notes that start
    // with it.
    let full = (0..kudelma_core::Notes::MAX_NOTES).map(|i| note(0.0, (i % 16) as f32 * 0.25, 0.25));
    let mut ui = opened(full.collect());
    let _ = ui.typewrite("+");
    let _ = ui.redraw();
    assert_eq!(heard(&ui).0, crate::dock::notes::FULL);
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
