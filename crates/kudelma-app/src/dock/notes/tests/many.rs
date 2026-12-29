//! The longest phrase, of 1,024 notes, as it scrolls and zooms while it plays
//! (note-editor.md, acceptance criteria).

use super::super::layout::{Layout, cut};
use super::strip::{follows, from, play};
use super::{at, bars, can_undo, layout, phrase, undo, wheel};
use crate::dock::Message as DockMessage;
use crate::dock::notes::Message;
use crate::dock::tests::{note, notes_of, opened};
use crate::ui_test::Ui;
use kudelma_core::{Note, Notes};
use kudelma_style::DARK;
use kudelma_ui::Layer;
use kudelma_ui_core::{Modifiers, Rect};

/// The bars of the phrase.
const BARS: u32 = 16;
/// The quarter notes of the phrase.
const QUARTERS: f32 = 64.0;

/// A chord of four notes at every sixteenth of 16 bars. The chords go up and
/// down, so a scroll takes notes out of view above and below.
fn full() -> Vec<Note> {
    let chords = 0..Notes::MAX_NOTES / 4;
    chords
        .flat_map(|chord| {
            let root = (chord * 5 % 24) as f32 - 12.0;
            [0.0, 4.0, 7.0, 11.0].map(|above| note(root + above, chord as f32 * 0.25, 0.2))
        })
        .collect()
}

/// The dock on that phrase, from its start.
fn opened_full() -> Ui {
    let mut ui = opened(full());
    for message in [
        Message::Bars {
            bars: BARS,
            first: true,
        },
        Message::BarsDone,
    ] {
        ui.send(crate::Message::Dock(DockMessage::Notes(message)));
    }
    ui.app_mut().fit_notes();
    let _ = ui.redraw();
    ui
}

/// The part of `note` that `layout` has to show, or none where it is out of view.
fn shown(layout: &Layout, note: &Note) -> Option<Rect> {
    let bar = layout.note(note);
    cut(bar, layout.notes).filter(|_| layout.out_of_view(bar).is_none())
}

/// The picture has a bar for each note in view, and no other: green for one that
/// sounds. The notes that sound are those that the now line is on. Returns how
/// many notes are in view, and how many of them sound.
fn assert_picture(ui: &mut Ui, notes: &[Note], when: &str) -> (usize, usize) {
    let layout = layout(ui);
    let now = ui.app().phrase_now();
    let mut expected = Vec::new();
    for (at, note) in notes.iter().enumerate() {
        let sounds = now.sounds(at);
        if sounds {
            // The read-out can be a block older than the end of a note.
            let on = note.start - 0.02..note.start + note.length + 0.02;
            assert!(on.contains(&now.place), "{when}: {note:?} at {}", now.place);
        }
        if let Some(rect) = shown(&layout, note) {
            expected.push((rect, sounds));
        }
    }
    let colours = [DARK.roles.pitch, DARK.roles.light_on];
    let quads = ui.painted_quads(Layer::Panels);
    // The bars under the notes and the strip have other corners.
    let mut drawn: Vec<(Rect, bool)> = quads
        .iter()
        .filter(|quad| quad.radius == DARK.faces.notes.radius && colours.contains(&quad.fill))
        .filter(|quad| cut(quad.rect, layout.notes).is_some())
        .map(|quad| (quad.rect, quad.fill == DARK.roles.light_on))
        .collect();
    let order = |a: &(Rect, bool), b: &(Rect, bool)| a.0.x.total_cmp(&b.0.x).then(a.0.y.total_cmp(&b.0.y));
    expected.sort_by(order);
    drawn.sort_by(order);
    assert_eq!(drawn, expected, "{when}");
    (expected.len(), expected.iter().filter(|(_, sounds)| *sounds).count())
}

/// 1,024 notes scroll and zoom while they play. After each step the picture has
/// the notes in view and no other, those under the now line are green, a zoom
/// keeps the time under the pointer, and the phrase goes on and does not change.
#[test]
fn a_full_phrase_scrolls_and_zooms_while_it_plays() {
    let mut ui = opened_full();
    let notes = notes_of(&ui, 1);
    assert_eq!(notes.len(), Notes::MAX_NOTES);
    let place = at(&mut ui, 8.0, 0.0);
    let _ = ui.move_to(place);
    let (mut last, mut heard, mut views) = (0.0, 0, Vec::new());
    let (rows, time, zoom) = (Modifiers::NONE, Modifiers::SHIFT, Modifiers::platform_shortcut());
    let steps = [
        (rows, 2.0),
        (rows, -4.0),
        (zoom, 3.0),
        (time, -3.0),
        (zoom, -12.0),
        (time, 4.0),
        (zoom, 12.0),
        (time, -200.0),
        (time, 200.0),
        (zoom, 60.0),
        (zoom, -60.0),
    ];
    for (step, (modifiers, by)) in steps.into_iter().enumerate() {
        let when = format!("step {step}");
        let _ = ui.hold(modifiers);
        let under = layout(&mut ui).time(place.x);
        wheel(&mut ui, by);
        let _ = ui.hold(Modifiers::NONE);
        let still = layout(&mut ui).time(place.x);
        if modifiers == zoom && from(&ui) > 0.0 {
            assert!((still - under).abs() < 0.02, "{when}: {under}, {still}");
        }
        assert_eq!(follows(&ui), step < 2, "{when}: only the rows keep Follow on");
        let left = from(&ui);
        play(&mut ui, 0.3);
        assert_eq!(from(&ui), left, "{when}: playing moves no view that was scrolled");
        let now = ui.app().phrase_now().place;
        assert!(now > last && now < QUARTERS, "{when}: it goes on, {last} to {now}");
        last = now;
        let (in_view, sounding) = assert_picture(&mut ui, &notes, &when);
        heard += sounding;
        views.push(in_view);
    }
    assert!(heard > 0, "a note in view sounded");
    assert!(
        views.iter().any(|count| *count > 700),
        "most of them at once: {views:?}"
    );
    assert!(views.iter().any(|count| *count < 20), "and a few: {views:?}");
    assert_eq!(notes_of(&ui, 1), notes);
    assert_eq!(phrase(&ui).len(), Notes::MAX_NOTES);
    // The one step is the 16 bars, from before the first wheel.
    undo(&mut ui);
    assert!(bars(&ui) != BARS && !can_undo(&ui), "the wheel is no edit");
}

/// Follow turns the pages of a full phrase to its end and back to its start, and
/// each page has its notes.
#[test]
fn follow_goes_through_a_full_phrase() {
    let mut ui = opened_full();
    let notes = notes_of(&ui, 1);
    let mut pages = vec![from(&ui)];
    // 34 s is the loop of 32 s at 120 BPM, and a little of the next round.
    for step in 0..17 {
        play(&mut ui, 2.0);
        assert!(follows(&ui));
        let (now, view) = (ui.app().phrase_now().place, &ui.app().session.dock.notes);
        assert!((view.from..view.from + view.span).contains(&now), "{step}: {now}");
        let (in_view, _) = assert_picture(&mut ui, &notes, &format!("step {step}"));
        assert!(in_view > 0, "{step}");
        if pages.last() != Some(&from(&ui)) {
            pages.push(from(&ui));
        }
    }
    assert!(pages.len() >= 3 && *pages.last().unwrap() < 2.0, "{pages:?}");
}
