//! The keyboard table of note-editor.md.

use super::{can_undo, phrase, snap, undo};
use crate::dock::notes::Snap;
use crate::dock::tests::{note, opened};
use crate::ui_test::Ui;
use kudelma_ui_core::{Key, Modifiers};

/// Presses and lets go of a key.
fn tap(ui: &mut Ui, key: Key, modifiers: Modifiers) {
    let _ = ui.tap(key, modifiers);
    let _ = ui.redraw();
}

/// A chord and two notes after it, not stored in the order they play.
fn chord() -> Ui {
    opened(vec![
        note(7.0, 4.0, 1.0),
        note(0.0, 0.0, 2.0),
        note(4.0, 0.0, 2.0),
        note(9.0, 6.0, 1.0),
    ])
}

/// The note the keys are on.
fn on(ui: &Ui) -> Option<usize> {
    ui.app().session.dock.notes.at
}

/// Left and Right go through the notes in time, and stay at the ends.
#[test]
fn left_and_right_go_through_the_notes_in_time() {
    let mut ui = chord();
    assert_eq!(on(&ui), Some(1), "the first note has the focus");
    let mut went = Vec::new();
    for _ in 0..4 {
        tap(&mut ui, Key::Right, Modifiers::NONE);
        went.push(on(&ui).unwrap());
    }
    assert_eq!(went, [2, 0, 3, 3]);
    tap(&mut ui, Key::Left, Modifiers::NONE);
    assert_eq!(on(&ui), Some(0));
    assert_eq!(ui.app().session.dock.notes.selected, [0].into());
}

/// Up and Down go through the notes that sound together, and no further.
#[test]
fn up_and_down_go_through_a_chord() {
    let mut ui = chord();
    tap(&mut ui, Key::Up, Modifiers::NONE);
    assert_eq!(on(&ui), Some(2));
    tap(&mut ui, Key::Up, Modifiers::NONE);
    assert_eq!(on(&ui), Some(2), "nothing sounds above it");
    tap(&mut ui, Key::Down, Modifiers::NONE);
    assert_eq!(on(&ui), Some(1));
}

/// Shift adds the next note, and the ends have keys of their own.
#[test]
fn shift_adds_and_the_ends_have_keys() {
    let mut ui = chord();
    tap(&mut ui, Key::Right, Modifiers::SHIFT);
    tap(&mut ui, Key::Right, Modifiers::SHIFT);
    assert_eq!(ui.app().session.dock.notes.selected, [0, 1, 2].into());
    let far = Modifiers::platform_shortcut();
    for (key, modifiers, to) in [
        (Key::End, Modifiers::NONE, 3),
        (Key::Home, Modifiers::NONE, 1),
        (Key::Right, far, 3),
        (Key::Left, far, 1),
    ] {
        tap(&mut ui, key, modifiers);
        assert_eq!(on(&ui), Some(to), "{key:?}");
    }
}

/// `+` adds a note after this one and holds it. The arrows then move it by a
/// step or a row, and Escape lets go before it leaves.
#[test]
fn plus_adds_a_note_and_the_arrows_move_it() {
    let mut ui = opened(vec![note(4.0, 0.0, 1.0)]);
    let _ = ui.typewrite("+");
    let _ = ui.redraw();
    assert_eq!(phrase(&ui), [(4.0, 0.0, 1.0), (4.0, 1.0, 1.0)]);
    assert!(ui.app().session.dock.notes.held);
    tap(&mut ui, Key::Right, Modifiers::NONE);
    tap(&mut ui, Key::Up, Modifiers::NONE);
    assert_eq!(phrase(&ui)[1], (5.0, 2.0, 1.0));
    tap(&mut ui, Key::Right, Modifiers::ALT);
    assert_eq!(phrase(&ui)[1], (5.0, 2.0, 2.0));
    tap(&mut ui, Key::Left, Modifiers::ALT);
    assert_eq!(phrase(&ui)[1], (5.0, 2.0, 1.0));
    tap(&mut ui, Key::Left, Modifiers::SHIFT);
    assert_eq!(phrase(&ui)[1], (5.0, 1.9, 1.0), "a tenth of a step");
    tap(&mut ui, Key::Escape, Modifiers::NONE);
    assert!(!ui.app().session.dock.notes.held);
    assert!(ui.app().dock_has_focus());
    tap(&mut ui, Key::Escape, Modifiers::NONE);
    assert!(ui.app().canvas_has_focus());
}

/// `+` in an empty phrase adds middle C at the start.
#[test]
fn plus_starts_an_empty_phrase() {
    let mut ui = opened(Vec::new());
    let _ = ui.typewrite("=");
    let _ = ui.redraw();
    assert_eq!(phrase(&ui), [(0.0, 0.0, 1.0)]);
}

/// Without a hold the arrows move no note, and Enter takes hold and lets go.
#[test]
fn enter_takes_hold_and_lets_go() {
    let mut ui = opened(vec![note(0.0, 2.0, 1.0)]);
    tap(&mut ui, Key::Right, Modifiers::NONE);
    tap(&mut ui, Key::Up, Modifiers::NONE);
    assert_eq!(phrase(&ui), [(0.0, 2.0, 1.0)]);
    tap(&mut ui, Key::Enter, Modifiers::NONE);
    tap(&mut ui, Key::Left, Modifiers::NONE);
    assert_eq!(phrase(&ui), [(0.0, 1.0, 1.0)]);
    tap(&mut ui, Key::Enter, Modifiers::NONE);
    tap(&mut ui, Key::Left, Modifiers::NONE);
    assert_eq!(phrase(&ui), [(0.0, 1.0, 1.0)]);
}

/// A key held down moves a note many times, and is one undo step.
#[test]
fn a_held_key_is_one_undo_step() {
    let mut ui = opened(vec![note(0.0, 0.0, 1.0)]);
    tap(&mut ui, Key::Enter, Modifiers::NONE);
    for repeat in [false, true, true, true] {
        let _ = ui.key_down(Key::Right, repeat);
    }
    let _ = ui.key_up(Key::Right);
    let _ = ui.redraw();
    assert_eq!(phrase(&ui), [(0.0, 4.0, 1.0)]);
    ui.wait(std::time::Duration::from_secs(1));
    let _ = ui.redraw();
    undo(&mut ui);
    assert_eq!(phrase(&ui), [(0.0, 0.0, 1.0)]);
    assert!(!can_undo(&ui));
}

/// The keys go by Snap, and by a sixteenth while it is off.
#[test]
fn a_key_goes_by_snap() {
    for (choice, step) in [
        (Snap::Bar, 4.0),
        (Snap::Length("1/8 triplet", 4), 0.333),
        (Snap::Off, 0.25),
    ] {
        let mut ui = opened(vec![note(0.0, 0.0, 1.0)]);
        snap(&mut ui, choice);
        tap(&mut ui, Key::Enter, Modifiers::NONE);
        tap(&mut ui, Key::Right, Modifiers::NONE);
        assert_eq!(phrase(&ui)[0].1, step, "{choice:?}");
    }
}

/// Delete removes the selected notes as one step, and goes on to the note
/// after them.
#[test]
fn delete_removes_the_selected_notes() {
    let mut ui = chord();
    tap(&mut ui, Key::Right, Modifiers::SHIFT);
    tap(&mut ui, Key::Delete, Modifiers::NONE);
    assert_eq!(phrase(&ui), [(7.0, 4.0, 1.0), (9.0, 6.0, 1.0)]);
    assert_eq!(on(&ui), Some(0), "the note after them");
    undo(&mut ui);
    assert_eq!(phrase(&ui).len(), 4);
    assert!(!can_undo(&ui));
}

/// Space starts and stops the transport, and changes no selection.
#[test]
fn space_plays_and_stops() {
    let mut ui = chord();
    let runs = |ui: &Ui| {
        let controller = &ui.app().session.controller;
        let transport = controller.graph().node(controller.transport_module().unwrap()).unwrap();
        transport.params[kudelma_core::param_index!(kudelma_modules::transport::TRANSPORT, "run")] >= 0.5
    };
    let before = runs(&ui);
    tap(&mut ui, Key::Space, Modifiers::NONE);
    assert_eq!(runs(&ui), !before);
    tap(&mut ui, Key::Space, Modifiers::NONE);
    assert_eq!(runs(&ui), before);
    assert_eq!(on(&ui), Some(1));
}

/// While the keys hold a note, the line says what they do, and the note has
/// an arrowhead on each side. Both go as Enter lets go.
#[test]
fn a_held_note_shows_that_it_is_held() {
    let mut ui = opened(vec![note(0.0, 1.0, 1.0)]);
    let quads = |ui: &mut Ui| {
        let _ = ui.redraw();
        ui.painted_quads(kudelma_ui::Layer::Panels).len()
    };
    let _ = ui.tap(Key::Right, Modifiers::NONE);
    let before = quads(&mut ui);
    let _ = ui.tap(Key::Enter, Modifiers::NONE);
    let held = quads(&mut ui);
    assert_eq!(held - before, 4 * crate::style::DOCK.arrow as usize);
    assert!(ui.app().ui_snapshot().status.starts_with("Arrows move the note"));
    let _ = ui.tap(Key::Enter, Modifiers::NONE);
    assert_eq!(quads(&mut ui), before);
    assert!(!ui.app().ui_snapshot().status.starts_with("Arrows move the note"));
}
