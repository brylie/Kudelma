//! The rows of the two gesture tables of note-editor.md, in the parts that the
//! other tests of the editor do not reach.

use super::fields::{chances, tap};
use super::{at, can_undo, click, drag, head, layout, phrase, snap, undo, velocities};
use crate::dock::notes::fields::Field;
use crate::dock::notes::{Below, Snap};
use crate::dock::tests::{note, opened};
use crate::ui_test::Ui;
use kudelma_ui_core::{Key, Modifiers, Point};

/// The same drag with the shortcut key held from its press to its end.
fn drag_with_the_shortcut(ui: &mut Ui, from: Point, to: Point) {
    let _ = ui.hold(Modifiers::platform_shortcut());
    drag(ui, from, to);
    let _ = ui.hold(Modifiers::NONE);
}

/// Three notes with the first two selected.
fn two_selected() -> Ui {
    let mut ui = opened(vec![note(0.0, 0.0, 1.0), note(4.0, 2.0, 1.0), note(7.0, 4.0, 1.0)]);
    tap(&mut ui, Key::Right, Modifiers::SHIFT);
    ui
}

/// With Snap Off a click draws a note of one beat, where it was clicked.
#[test]
fn a_click_with_snap_off_draws_one_beat() {
    let mut ui = opened(Vec::new());
    snap(&mut ui, Snap::Off);
    let place = at(&mut ui, 2.4, 4.0);
    click(&mut ui, place);
    let drawn = phrase(&ui);
    assert_eq!((drawn.len(), drawn[0].0, drawn[0].2), (1, 4.0, 1.0));
    assert!((drawn[0].1 - 2.4).abs() < 0.01, "no grid holds it: {drawn:?}");
}

/// The shortcut key turns snapping the other way as a note is drawn, and as its
/// end is dragged, and not only as it moves.
#[test]
fn the_shortcut_key_turns_snapping_for_every_drag() {
    for (choice, snaps) in [(Snap::Beat, false), (Snap::Off, true)] {
        let mut ui = opened(Vec::new());
        snap(&mut ui, choice);
        let (from, to) = (at(&mut ui, 1.3, 0.0), at(&mut ui, 3.4, 0.0));
        drag_with_the_shortcut(&mut ui, from, to);
        let (_, start, length) = phrase(&ui)[0];
        if snaps {
            assert_eq!((start, length), (1.0, 3.0), "{choice:?}");
        } else {
            assert!(
                (start - 1.3).abs() < 0.01 && (length - 2.1).abs() < 0.02,
                "{start} {length}"
            );
        }

        let mut ui = opened(vec![note(0.0, 1.0, 1.0)]);
        snap(&mut ui, choice);
        let mut from = at(&mut ui, 2.0, 0.0);
        from.x -= 4.0;
        let to = Point::new(at(&mut ui, 3.4, 0.0).x - 4.0, from.y);
        drag_with_the_shortcut(&mut ui, from, to);
        let length = phrase(&ui)[0].2;
        if snaps {
            assert_eq!(length, 2.0, "{choice:?}");
        } else {
            assert!((length - 2.4).abs() < 0.02, "{length}");
        }
    }
}

/// A drag of several notes, of their ends, or of their bars is one undo step for
/// all of them.
#[test]
fn a_drag_of_several_notes_is_one_undo_step() {
    type Places = fn(&mut Ui) -> (Point, Point);
    let drags: [(&str, Places); 3] = [
        ("move", |ui| (at(ui, 0.4, 0.0), at(ui, 1.4, 2.0))),
        ("resize", |ui| {
            let mut from = at(ui, 1.0, 0.0);
            from.x -= 4.0;
            (from, at(ui, 3.0, 0.0))
        }),
        ("bars", |ui| {
            let from = head(ui, 0);
            (from, Point::new(from.x, layout(ui).share_y(0.3)))
        }),
    ];
    for (name, places) in drags {
        let mut ui = two_selected();
        let before = (phrase(&ui), velocities(&ui));
        let (from, to) = places(&mut ui);
        drag(&mut ui, from, to);
        let after = (phrase(&ui), velocities(&ui));
        let changed = |at: usize| before.0[at] != after.0[at] || before.1[at] != after.1[at];
        assert_eq!([0, 1, 2].map(changed), [true, true, false], "{name}");
        undo(&mut ui);
        assert_eq!((phrase(&ui), velocities(&ui)), before, "{name}");
        assert!(!can_undo(&ui), "{name}: one step");
    }
}

/// A drag of the strip's window, and a click beside it, change the view and not
/// the phrase, so there is nothing to undo.
#[test]
fn a_drag_of_the_strip_is_no_edit() {
    let mut ui = opened(vec![note(0.0, 0.0, 1.0)]);
    ui.app_mut().session.dock.notes.span = 2.0;
    let _ = ui.redraw();
    let strip = layout(&mut ui).strip;
    let place = |share: f32| Point::new(strip.x + strip.width * share, strip.center_y());
    drag(&mut ui, place(0.1), place(0.5));
    assert!(ui.app().session.dock.notes.from > 2.0, "the view went on");
    click(&mut ui, place(0.1));
    assert_eq!(phrase(&ui), [(0.0, 0.0, 1.0)]);
    assert!(!can_undo(&ui));
}

/// Shift+Left adds the note before, as Shift+Right adds the one after.
#[test]
fn shift_and_left_add_the_note_before() {
    let mut ui = opened(vec![note(0.0, 0.0, 1.0), note(4.0, 2.0, 1.0), note(7.0, 4.0, 1.0)]);
    tap(&mut ui, Key::End, Modifiers::NONE);
    tap(&mut ui, Key::Left, Modifiers::SHIFT);
    let view = &ui.app().session.dock.notes;
    assert_eq!((view.at, view.selected.clone()), (Some(1), [1, 2].into()));
}

/// While Snap is Off a held note goes by a sixteenth, and with Shift by a tenth
/// of that. Down goes one row down.
#[test]
fn a_held_note_goes_finer_with_shift_while_snap_is_off() {
    let mut ui = opened(vec![note(0.0, 1.0, 1.0)]);
    snap(&mut ui, Snap::Off);
    tap(&mut ui, Key::Enter, Modifiers::NONE);
    for (key, modifiers, then) in [
        (Key::Right, Modifiers::SHIFT, (0.0, 1.025, 1.0)),
        (Key::Left, Modifiers::SHIFT, (0.0, 1.0, 1.0)),
        (Key::Left, Modifiers::NONE, (0.0, 0.75, 1.0)),
        (Key::Right, Modifiers::ALT, (0.0, 0.75, 1.25)),
        (Key::Down, Modifiers::NONE, (-1.0, 0.75, 1.25)),
    ] {
        tap(&mut ui, key, modifiers);
        assert_eq!(phrase(&ui), [then], "{key:?} {modifiers:?}");
    }
}

/// Tab goes from the notes to the bars under them, and then to each number field
/// in the order they stand.
#[test]
fn tab_goes_to_the_bars_and_then_to_each_field() {
    let mut ui = opened(vec![note(0.0, 0.0, 1.0)]);
    tap(&mut ui, Key::Tab, Modifiers::NONE);
    assert!(ui.app().notes_have_focus() && ui.app().session.dock.notes.below);
    for field in [Field::Note, Field::Start, Field::Length, Field::Velocity, Field::Chance] {
        tap(&mut ui, Key::Tab, Modifiers::NONE);
        assert_eq!(ui.app().focus, Some(field.id()));
    }
}

/// On the bars Up and Down go by 1%, with Shift by a tenth of that, and with the
/// shortcut key by 10%, for a velocity and for a chance.
#[test]
fn the_keys_of_the_bars_go_by_three_steps() {
    let mut half = note(0.0, 0.0, 1.0);
    (half.velocity, half.chance) = (0.5, 0.5);
    for shows in [Below::Velocity, Below::Chance] {
        let mut ui = opened(vec![half]);
        ui.app_mut().session.dock.notes.shows = shows;
        tap(&mut ui, Key::Tab, Modifiers::NONE);
        let mut thousandths = 500;
        for (modifiers, step) in [
            (Modifiers::NONE, 10),
            (Modifiers::SHIFT, 1),
            (Modifiers::platform_shortcut(), 100),
        ] {
            for (key, by) in [(Key::Up, step), (Key::Up, step), (Key::Down, -step)] {
                tap(&mut ui, key, modifiers);
                thousandths += by;
                let is = shows.of(&crate::dock::tests::notes_of(&ui, 1)[0]) * 1000.0;
                assert_eq!(is.round() as i32, thousandths, "{shows:?} {modifiers:?}");
            }
        }
        let other = match shows {
            Below::Velocity => chances(&ui),
            Below::Chance => velocities(&ui),
        };
        assert_eq!(other, [50], "{shows:?} changes nothing else");
    }
}

/// The zoom keys work on the bars too, and leave the velocity.
#[test]
fn the_zoom_keys_zoom_from_the_bars() {
    let mut ui = opened(vec![note(0.0, 0.0, 1.0)]);
    tap(&mut ui, Key::Tab, Modifiers::NONE);
    let was = layout(&mut ui).per_quarter();
    tap(&mut ui, Key::Character('='), Modifiers::platform_shortcut());
    let near = layout(&mut ui).per_quarter();
    assert!(near > was);
    tap(&mut ui, Key::Character('-'), Modifiers::platform_shortcut());
    assert!(layout(&mut ui).per_quarter() < near);
    assert_eq!(velocities(&ui), [70]);
    assert!(ui.app().session.dock.notes.below, "the keys stay on the bars");
}

/// Escape goes back to the patch from the notes and from the bars, and the dock
/// stays open.
#[test]
fn escape_leaves_the_dock_open() {
    for tabs in [0, 1] {
        let mut ui = opened(vec![note(0.0, 0.0, 1.0)]);
        for _ in 0..tabs {
            tap(&mut ui, Key::Tab, Modifiers::NONE);
        }
        tap(&mut ui, Key::Escape, Modifiers::NONE);
        assert!(ui.app().canvas_has_focus(), "{tabs}");
        assert_eq!(ui.app().session.dock.shown, Some(1), "{tabs}");
    }
}
