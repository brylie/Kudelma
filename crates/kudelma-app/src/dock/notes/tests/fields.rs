//! The number fields and the keys of the velocity bars (note-editor.md).

use super::{can_undo, phrase, undo, velocities};
use crate::dock::below_id;
use crate::dock::notes::Below;
use crate::dock::notes::fields::{Field, length_text, read_length, read_start, start_text};
use crate::dock::tests::{note, opened};
use crate::ui_test::Ui;
use kudelma_ui_core::{Key, Modifiers, Point};
use std::time::Duration;

/// Presses and lets go of a key.
pub(super) fn tap(ui: &mut Ui, key: Key, modifiers: Modifiers) {
    let _ = ui.tap(key, modifiers);
    let _ = ui.hold(Modifiers::NONE);
    let _ = ui.redraw();
}

/// Goes from the notes to `field` with Tab.
pub(super) fn go_to(ui: &mut Ui, field: Field) {
    for _ in 0..8 {
        if ui.app().focus.as_ref() == Some(&field.id()) {
            return;
        }
        tap(ui, Key::Tab, Modifiers::NONE);
    }
    panic!("Tab does not reach {field:?}");
}

/// Types `text` in `field`, over what it holds, and presses Enter.
pub(super) fn type_in(ui: &mut Ui, field: Field, text: &str) {
    go_to(ui, field);
    tap(ui, Key::Enter, Modifiers::NONE);
    let _ = ui.typewrite(text);
    tap(ui, Key::Enter, Modifiers::NONE);
}

/// The bars of the loop.
fn bars(ui: &Ui) -> u32 {
    ui.app().phrase().expect("a phrase").bars
}

/// A start and a length read back as they are written.
#[test]
fn times_read_back_as_they_are_written() {
    for (start, text) in [(0.0, "1.1.1"), (5.5, "2.2.3"), (4.25, "2.1.2"), (0.125, "1.1.1.50")] {
        assert_eq!(start_text(start, 4.0, 1.0), text);
        assert_eq!(read_start(text, 4.0, 1.0), Some(start));
    }
    assert_eq!(read_start("3", 4.0, 1.0), Some(8.0));
    for wrong in ["", "0", "1.5", "1.1.5", "1.1.1.100", "1.1.1.1.1", "x"] {
        assert_eq!(read_start(wrong, 4.0, 1.0), None, "{wrong}");
    }
    for (length, text) in [
        (0.5, "1/8"),
        (1.5, "1.5 beats"),
        (1.0, "1 beat"),
        (4.0, "4 beats"),
        (5.0, "5 beats"),
        (0.33, "0.33 beats"),
    ] {
        assert_eq!(length_text(length, 1.0), text);
        assert_eq!(read_length(text, 1.0), Some(length));
    }
    assert_eq!(read_length("2", 1.0), Some(2.0), "a number alone is in beats");
    assert_eq!(read_length("3/2", 1.0), Some(6.0), "a share of a whole note");
    for wrong in ["0", "1/0", "-1", "x"] {
        assert_eq!(read_length(wrong, 1.0), None, "{wrong}");
    }
}

/// Every value a drag can set can be typed, each as one undo step.
#[test]
fn every_value_can_be_typed() {
    let mut ui = opened(vec![note(0.0, 0.0, 1.0)]);
    type_in(&mut ui, Field::Note, "E4");
    assert_eq!(phrase(&ui), [(4.0, 0.0, 1.0)]);
    type_in(&mut ui, Field::Start, "2.2.3");
    assert_eq!(phrase(&ui), [(4.0, 5.5, 1.0)]);
    type_in(&mut ui, Field::Length, "1/8");
    assert_eq!(phrase(&ui), [(4.0, 5.5, 0.5)]);
    type_in(&mut ui, Field::Velocity, "35");
    assert_eq!(velocities(&ui), [35]);
    type_in(&mut ui, Field::Chance, "60%");
    assert_eq!(chances(&ui), [60]);
    for _ in 0..5 {
        assert!(can_undo(&ui));
        undo(&mut ui);
    }
    assert_eq!((phrase(&ui), velocities(&ui)), (vec![(0.0, 0.0, 1.0)], vec![70]));
    assert!(!can_undo(&ui), "five steps");
}

/// The keys of a field change all the selected notes by the same amount, and a
/// group of them is one undo step, also while the group is still open.
#[test]
fn the_keys_of_a_field_change_the_selected_notes() {
    let mut ui = opened(vec![note(0.0, 0.0, 1.0), note(4.0, 1.0, 1.0), note(7.0, 2.0, 1.0)]);
    tap(&mut ui, Key::Right, Modifiers::SHIFT);
    go_to(&mut ui, Field::Note);
    for _ in 0..3 {
        tap(&mut ui, Key::Up, Modifiers::NONE);
    }
    assert_eq!(phrase(&ui), [(3.0, 0.0, 1.0), (7.0, 1.0, 1.0), (7.0, 2.0, 1.0)]);
    undo(&mut ui);
    assert_eq!(phrase(&ui), [(0.0, 0.0, 1.0), (4.0, 1.0, 1.0), (7.0, 2.0, 1.0)]);
    assert!(!can_undo(&ui), "one step");
}

/// A text that is no value stays in its field at Enter, Escape drops it, and
/// neither changes a note.
#[test]
fn a_text_that_is_no_value_changes_nothing() {
    let mut ui = opened(vec![note(0.0, 0.0, 1.0)]);
    type_in(&mut ui, Field::Note, "H4");
    assert_eq!(ui.app().field_draft(), Some(Field::Note.id()));
    tap(&mut ui, Key::Escape, Modifiers::NONE);
    assert_eq!(ui.app().field_draft(), None);
    assert_eq!(phrase(&ui), [(0.0, 0.0, 1.0)]);
    assert!(!can_undo(&ui));
}

/// Leaving a field sets what was typed in it.
#[test]
fn leaving_a_field_sets_it() {
    let mut ui = opened(vec![note(0.0, 0.0, 1.0)]);
    go_to(&mut ui, Field::Velocity);
    tap(&mut ui, Key::Enter, Modifiers::NONE);
    let _ = ui.typewrite("20");
    tap(&mut ui, Key::Tab, Modifiers::SHIFT);
    assert_eq!(velocities(&ui), [20]);
}

/// Length in the title bar sets the loop's bars, typed or by a key.
#[test]
fn the_length_field_sets_the_loop() {
    let mut ui = opened(vec![note(0.0, 5.0, 1.0)]);
    tap(&mut ui, Key::Tab, Modifiers::SHIFT);
    tap(&mut ui, Key::Right, Modifiers::NONE);
    assert_eq!(ui.app().focus, Some(Field::Loop.id()));
    tap(&mut ui, Key::Up, Modifiers::NONE);
    let _ = ui.wake_after(Duration::from_millis(600));
    assert_eq!(bars(&ui), 3);
    tap(&mut ui, Key::Enter, Modifiers::NONE);
    let _ = ui.typewrite("8");
    tap(&mut ui, Key::Enter, Modifiers::NONE);
    assert_eq!(bars(&ui), 8);
    undo(&mut ui);
    assert_eq!(bars(&ui), 3);
    undo(&mut ui);
    assert_eq!(bars(&ui), 2);
    assert_eq!(phrase(&ui), [(0.0, 5.0, 1.0)]);
}

/// Tab goes from the notes to their velocity bars, where Up and Down change the
/// velocity and Left and Right the note, and Shift+Tab goes back.
#[test]
fn the_keys_change_a_velocity_on_its_bar() {
    let mut ui = opened(vec![note(0.0, 0.0, 1.0), note(4.0, 1.0, 1.0)]);
    tap(&mut ui, Key::Tab, Modifiers::NONE);
    assert!(ui.app().notes_have_focus());
    assert!(
        ui.app()
            .ui_snapshot()
            .status
            .starts_with("Up and Down set the velocity")
    );
    tap(&mut ui, Key::Up, Modifiers::NONE);
    assert_eq!(velocities(&ui), [71, 70]);
    tap(&mut ui, Key::Right, Modifiers::NONE);
    tap(&mut ui, Key::Down, Modifiers::platform_shortcut());
    assert_eq!(velocities(&ui), [71, 60]);
    tap(&mut ui, Key::Tab, Modifiers::SHIFT);
    assert!(ui.app().ui_snapshot().status.starts_with("+ adds a note"));
    tap(&mut ui, Key::Up, Modifiers::NONE);
    assert_eq!(velocities(&ui), [71, 60], "on the notes Up goes to another note");
}

/// The chances in hundredths.
pub(super) fn chances(ui: &Ui) -> Vec<i32> {
    let notes = crate::dock::tests::notes_of(ui, 1);
    notes.iter().map(|note| (note.chance * 100.0).round() as i32).collect()
}

/// The box Below makes the bars show the chances: by a click, and by Up and
/// Down. A drag of a bar, its keys, and a ramp then change the chance, and no
/// velocity.
#[test]
fn the_bars_show_and_set_the_chances() {
    let mut ui = opened(vec![note(0.0, 0.0, 1.0), note(4.0, 1.0, 1.0), note(7.0, 2.0, 1.0)]);
    let shows = |ui: &Ui| ui.app().session.dock.notes.shows;
    let choice = ui.box_of(&below_id()).center();
    super::click(&mut ui, choice);
    assert_eq!(shows(&ui), Below::Chance);
    tap(&mut ui, Key::Tab, Modifiers::SHIFT);
    for _ in 0..4 {
        tap(&mut ui, Key::Right, Modifiers::NONE);
    }
    assert_eq!(ui.app().focus, Some(below_id()));
    tap(&mut ui, Key::Up, Modifiers::NONE);
    assert_eq!(shows(&ui), Below::Velocity);
    for _ in 0..2 {
        tap(&mut ui, Key::Down, Modifiers::NONE);
        assert_eq!(shows(&ui), Below::Chance);
    }
    for (key, then) in [(Key::Space, Below::Velocity), (Key::Enter, Below::Chance)] {
        tap(&mut ui, key, Modifiers::NONE);
        assert_eq!(shows(&ui), then, "{key:?} changes to the other");
    }
    let layout = super::layout(&mut ui);
    let head = Point::new(layout.x(0.0), layout.share_y(1.0));
    super::drag(&mut ui, head, Point::new(head.x, layout.share_y(0.6)));
    assert_eq!(chances(&ui), [60, 100, 100]);
    assert!(ui.app().ui_snapshot().status.starts_with("Up and Down set the chance"));
    tap(&mut ui, Key::Down, Modifiers::platform_shortcut());
    assert_eq!(chances(&ui), [50, 100, 100]);
    let _ = ui.hold(Modifiers::ALT);
    let (from, to) = (
        Point::new(layout.x(1.0), layout.share_y(0.2)),
        Point::new(layout.x(2.0), layout.share_y(0.4)),
    );
    super::drag(&mut ui, from, to);
    let _ = ui.hold(Modifiers::NONE);
    assert_eq!(chances(&ui), [50, 20, 40]);
    assert_eq!(velocities(&ui), [70; 3]);
    for _ in 0..3 {
        undo(&mut ui);
    }
    assert_eq!(chances(&ui), [100; 3]);
    assert!(!can_undo(&ui), "three steps");
}

/// A note is filled up to its chance, in an outline as large as the note.
#[test]
fn a_note_is_filled_up_to_its_chance() {
    let mut half = note(0.0, 0.0, 2.0);
    half.chance = 0.5;
    let mut ui = opened(vec![half]);
    let bar = super::layout(&mut ui).note(&half);
    let colour = kudelma_style::DARK.roles.pitch;
    let quads = ui.painted_quads(kudelma_ui::Layer::Panels);
    let at = |quad: &&kudelma_ui::paint::Quad| (quad.rect.x - bar.x).abs() < 0.01 && quad.rect.width == bar.width;
    let outline = quads
        .iter()
        .filter(at)
        .find(|quad| quad.border == colour)
        .expect("the outline");
    let filled = quads
        .iter()
        .filter(at)
        .find(|quad| quad.fill == colour)
        .expect("the fill");
    assert_eq!(outline.rect.height, bar.height);
    let inside = bar.height - crate::style::RULE * 2.0;
    assert!((filled.rect.height - inside * 0.5).abs() < 0.01);
    let foot = filled.rect.y + filled.rect.height;
    assert!(
        (foot - bar.y - bar.height + crate::style::RULE).abs() < 0.01,
        "from below"
    );
}

/// With several notes selected the row says how many, since its fields show one
/// of them.
#[test]
fn the_row_says_how_many_notes_are_selected() {
    let mut ui = opened(vec![note(0.0, 0.0, 1.0), note(4.0, 1.0, 1.0)]);
    let says = |ui: &mut Ui| {
        let texts = ui.painted_texts(kudelma_ui::Layer::Panels);
        texts.iter().any(|(text, _)| text == "2 notes selected")
    };
    assert!(!says(&mut ui));
    let both = crate::dock::notes::Message::Select {
        notes: [0, 1].into(),
        at: Some(0),
        hear: false,
    };
    ui.send(crate::Message::Dock(crate::dock::Message::Notes(both)));
    let _ = ui.redraw();
    assert!(says(&mut ui));
}

/// A note can start past the longest loop, as a drag or a key can put it there,
/// and a key on its field then goes on from that place.
#[test]
fn a_start_past_the_longest_loop_can_be_typed() {
    let mut ui = opened(vec![note(0.0, 0.0, 1.0)]);
    type_in(&mut ui, Field::Start, "65.3.1");
    type_in(&mut ui, Field::Length, "300");
    assert_eq!(phrase(&ui), [(0.0, 258.0, 300.0)]);
    ui.focus(&crate::dock::editor_id());
    type_in(&mut ui, Field::Start, "99999.1.1");
    assert_eq!(phrase(&ui), [(0.0, 258.0, 300.0)], "far past any loop");
    tap(&mut ui, Key::Escape, Modifiers::NONE);
    go_to(&mut ui, Field::Start);
    tap(&mut ui, Key::Down, Modifiers::NONE);
    assert_eq!(phrase(&ui), [(0.0, 257.0, 300.0)], "one step back from it");
    tap(&mut ui, Key::Up, Modifiers::NONE);
    tap(&mut ui, Key::Up, Modifiers::NONE);
    assert_eq!(phrase(&ui), [(0.0, 259.0, 300.0)], "and on past where it was");
    go_to(&mut ui, Field::Length);
    tap(&mut ui, Key::Up, Modifiers::NONE);
    assert_eq!(phrase(&ui), [(0.0, 259.0, 301.0)]);
}

/// Every way to change a note stops at one latest place, but a note that a patch
/// has later still stays there.
#[test]
fn a_drag_and_a_field_have_one_latest_place() {
    use crate::dock::notes::edits::{LATEST, after, drawn, moved, resized};
    let all = [0].into();
    let near = [note(0.0, LATEST - 1.0, 1.0)];
    assert_eq!(moved(&near, &all, 5.0, 0.0)[0].start, LATEST);
    assert_eq!(resized(&near, &all, 2.0 * LATEST)[0].length, LATEST);
    assert_eq!(drawn(0.0, 2.0 * LATEST, 1.0).start, LATEST);
    assert_eq!(after(Some(&note(0.0, LATEST, 4.0)), 0.0, 1.0).start, LATEST);
    let far = [note(0.0, 2.0 * LATEST, 1.0)];
    assert_eq!(moved(&far, &all, 5.0, 0.0), far);
    assert_eq!(moved(&far, &all, -5.0, 0.0)[0].start, 2.0 * LATEST - 5.0);

    let mut ui = opened(near.to_vec());
    type_in(&mut ui, Field::Start, "2501.1.1");
    assert_eq!(phrase(&ui)[0].1, LATEST);
    ui.focus(&crate::dock::editor_id());
    go_to(&mut ui, Field::Start);
    tap(&mut ui, Key::Up, Modifiers::NONE);
    assert_eq!(phrase(&ui)[0].1, LATEST);
}
