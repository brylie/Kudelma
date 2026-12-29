//! The strip of the whole loop, and Follow (note-editor.md, What it shows).

use super::super::layout::Layout;
use super::super::strip::Strip;
use super::{at, click, drag, layout, wheel};
use crate::dock::tests::{note, opened};
use crate::dock::{Message as DockMessage, dock_id, editor_id, follow_id};
use crate::style::DOCK;
use crate::ui_test::Ui;
use kudelma_ui_core::{Key, Modifiers, Point};
use std::time::Duration;

/// The dock on a phrase of 16 bars with a note in the first and the last one,
/// so half of it is in view.
fn long() -> Ui {
    let mut ui = opened(vec![note(0.0, 0.0, 1.0), note(5.0, 60.0, 1.0)]);
    let bars = super::super::Message::Bars { bars: 16, first: true };
    ui.send(crate::Message::Dock(DockMessage::Notes(bars)));
    ui.send(crate::Message::Dock(DockMessage::Notes(
        super::super::Message::BarsDone,
    )));
    ui.app_mut().fit_notes();
    let _ = ui.redraw();
    ui
}

/// The strip on screen.
fn strip(ui: &mut Ui) -> Strip {
    let layout = layout(ui);
    let phrase = ui.app().phrase().expect("a phrase");
    Strip::new(&phrase, &layout, &ui.app().session.dock.notes).expect("there is room for it")
}

/// The time at the left edge of the view.
pub(super) fn from(ui: &Ui) -> f32 {
    ui.app().session.dock.notes.from
}

/// True while Follow is on.
pub(super) fn follows(ui: &Ui) -> bool {
    ui.app().session.dock.notes.follow
}

/// Plays `seconds`, and shows the frames after it, as a window does.
pub(super) fn play(ui: &mut Ui, seconds: f32) {
    let rate = ui.app().session.controller.config().sample_rate;
    ui.app_mut().run_engine((rate * seconds) as usize);
    let _ = ui.redraw();
    let next = ui.now() + Duration::from_millis(16);
    let _ = ui.animation_frame(next);
    // What the frame found is sent at a deadline that is due at once.
    let _ = ui.wake_after(Duration::ZERO);
    let _ = ui.redraw();
}

/// The strip shows the notes of the whole loop, and its window is as wide as
/// the share in view. A drag of the window moves the view with it, and stops at
/// the ends.
#[test]
fn a_drag_of_the_window_moves_the_view() {
    let mut ui = long();
    let shown = strip(&mut ui);
    let window = shown.window();
    let share = window.width / shown.rect.width;
    assert!((share - 0.52).abs() < 0.001, "8 of 16 bars and a little: {share}");
    let phrase = ui.app().phrase().unwrap();
    assert_eq!(shown.notes(&phrase).len(), 2, "also the note out of view");
    let press = window.center();
    drag(&mut ui, press, Point::new(press.x + shown.rect.width * 0.25, press.y));
    assert!((from(&ui) - 16.0).abs() < 0.2, "a quarter of 64: {}", from(&ui));
    let press = strip(&mut ui).window().center();
    drag(&mut ui, press, Point::new(press.x + 5000.0, press.y));
    let end = layout(&mut ui).x(64.0);
    let notes = layout(&mut ui).notes;
    assert!(
        end < notes.x + notes.width && end > notes.x + notes.width * 0.9,
        "{end}"
    );
    let press = strip(&mut ui).window().center();
    drag(&mut ui, press, Point::new(press.x - 5000.0, press.y));
    assert_eq!(from(&ui), 0.0);
}

/// A click on the strip beside the window brings the middle of the view there.
#[test]
fn a_click_on_the_strip_goes_there() {
    let mut ui = long();
    let rect = strip(&mut ui).rect;
    click(&mut ui, Point::new(rect.x + rect.width * 0.625, rect.center_y()));
    let view = &ui.app().session.dock.notes;
    let middle = view.from + view.span * 0.5;
    assert!((middle - 40.0).abs() < 0.2, "{middle}");
}

/// The window of a long loop zoomed far in keeps a width that can be taken
/// hold of.
#[test]
fn the_window_never_gets_too_narrow() {
    let mut ui = long();
    ui.app_mut().session.dock.notes.span = 0.1;
    let shown = strip(&mut ui);
    assert_eq!(shown.window().width, DOCK.window);
    ui.app_mut().session.dock.notes.from = 63.9;
    let window = strip(&mut ui).window();
    assert!(window.x + window.width <= shown.rect.x + shown.rect.width + 0.01);
}

/// The strip shows wherever the number fields do and a little room is left, and
/// at every height the app and the picture agree on how high the notes are.
#[test]
fn the_strip_goes_before_the_fields() {
    let mut ui = long();
    let mut last = 0.0;
    for height in DOCK.min_height as u32..=DOCK.height as u32 {
        ui.send(crate::Message::Dock(DockMessage::Height(height as f32)));
        let _ = ui.redraw();
        assert_eq!(ui.box_of(&dock_id()).height, height as f32);
        let bounds = ui.box_of(&editor_id());
        let layout = Layout::new(&ui.app().session.dock.notes, &ui.app().phrase().unwrap().rows, bounds);
        assert_eq!(layout.notes.height, ui.app().notes_height(), "at {height}");
        if layout.strip.height > 0.0 {
            assert!(ui.app().fields_show(), "at {height}");
        }
        assert!(layout.strip.height >= last, "it comes once, at {height}");
        last = layout.strip.height;
    }
    assert!(last > 0.0);
}

/// While Follow is on, the page turns as the now line leaves the view, and the
/// line comes to the left quarter.
#[test]
fn follow_turns_the_page() {
    let mut ui = long();
    // At 120 BPM, 33.28 quarter notes show.
    play(&mut ui, 16.0);
    assert_eq!(from(&ui), 0.0, "the line is still in view");
    play(&mut ui, 1.0);
    let span = ui.app().session.dock.notes.span;
    assert!((from(&ui) - (34.0 - span * 0.25)).abs() < 0.2, "{}", from(&ui));
    assert!(follows(&ui));
}

/// The page does not turn during a drag, which would take the note from under
/// the pointer. It turns after it.
#[test]
fn the_page_waits_for_the_end_of_a_drag() {
    let mut ui = long();
    let place = at(&mut ui, 0.4, 0.0);
    let _ = ui.move_to(place);
    let _ = ui.press();
    play(&mut ui, 17.0);
    assert_eq!(from(&ui), 0.0);
    let _ = ui.release();
    play(&mut ui, 0.1);
    assert!(from(&ui) > 20.0, "{}", from(&ui));
}

/// A look elsewhere in time turns Follow off: the wheel through time, a zoom,
/// the strip, and a key that goes to a note out of view. A scroll of the rows
/// does not.
#[test]
fn a_look_elsewhere_turns_follow_off() {
    type Look = fn(&mut Ui);
    let looks: [(&str, bool, Look); 5] = [
        ("rows", true, |ui| wheel(ui, 1.0)),
        ("time", false, |ui| {
            let _ = ui.hold(Modifiers::SHIFT);
            wheel(ui, -1.0);
        }),
        ("zoom", false, |ui| {
            let _ = ui.hold(Modifiers::platform_shortcut());
            wheel(ui, 1.0);
        }),
        ("strip", false, |ui| {
            let window = strip(ui).window().center();
            drag(ui, window, Point::new(window.x + 100.0, window.y));
        }),
        ("key", false, |ui| {
            let _ = ui.tap(Key::End, Modifiers::NONE);
        }),
    ];
    for (name, stays, look) in looks {
        let mut ui = long();
        let place = at(&mut ui, 4.0, 0.0);
        let _ = ui.move_to(place);
        assert!(follows(&ui), "on at first");
        look(&mut ui);
        assert_eq!(follows(&ui), stays, "{name}");
    }
}

/// The Follow switch turns it on again, and the now line comes into view at
/// once.
#[test]
fn the_switch_turns_follow_on_again() {
    let mut ui = long();
    let toggle = |ui: &mut Ui| {
        let switch = ui.box_of(&follow_id()).center();
        click(ui, switch);
    };
    toggle(&mut ui);
    assert!(!follows(&ui));
    play(&mut ui, 20.0);
    assert_eq!(from(&ui), 0.0, "off, the view stays");
    toggle(&mut ui);
    assert!(follows(&ui));
    assert!(from(&ui) > 20.0);
}

/// The strip has the now line too, over its full height, also while the playing
/// place is out of view.
#[test]
fn the_strip_has_the_now_line() {
    let mut ui = long();
    ui.send(crate::Message::Dock(DockMessage::Notes(super::super::Message::Follow)));
    // 20 s at 120 BPM is beat 40, and the view shows 33.
    play(&mut ui, 20.0);
    let strip = strip(&mut ui);
    let quads = ui.painted_quads(kudelma_ui::Layer::Panels);
    let now = kudelma_style::DARK.faces.now;
    let mut lines = quads
        .iter()
        .filter(|quad| quad.fill == now && quad.rect.width == crate::style::RULE);
    let line = lines.next().expect("the line is on the strip").rect;
    assert_eq!((line.y, line.height), (strip.rect.y, strip.rect.height));
    assert!((strip.time(line.x) - 40.0).abs() < 0.2, "{}", strip.time(line.x));
    assert!(strip.time(line.x) > from(&ui) + ui.app().session.dock.notes.span);
}
