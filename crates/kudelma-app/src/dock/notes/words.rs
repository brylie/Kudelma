//! What a screen reader is told of the notes (note-editor.md, What a screen
//! reader says).

use super::edits::Below;
use super::layout::{Layout, cut};
use super::{Phrase, edits};
use crate::App;
use kudelma_core::Note;
use kudelma_ui::CustomNodes;
use kudelma_ui::access::{Access, Action, Role, States, Value};
use kudelma_ui_core::{IdKey, Rect, Size};
use std::hash::{Hash, Hasher};

/// What Enter says as it takes hold of a note.
pub(super) const HELD: &str = "Held. The arrow keys move it.";
/// What it says as it lets go.
pub(super) const LET_GO: &str = "Let go.";

/// The path of note `at` under the editor.
pub(super) fn path(at: usize) -> Vec<IdKey> {
    vec!["note".into(), (at as u64).into()]
}

/// The path of note `at`'s bar under the editor.
pub(super) fn bar_path(at: usize) -> Vec<IdKey> {
    vec!["bar".into(), (at as u64).into()]
}

/// How loud a note is, or how often it plays: "Velocity 71%."
pub(super) fn share(of: Below, note: &Note) -> String {
    format!("{} {}%.", of.name(), (of.of(note) * 1000.0).round() / 10.0)
}

/// A number of beats with up to two decimals, and a half as a word.
fn number(value: f32) -> String {
    let hundredths = (value * 100.0).round() / 100.0;
    let whole = hundredths.floor();
    if hundredths - whole == 0.5 {
        return if whole == 0.0 {
            "half".to_string()
        } else {
            format!("{whole} and a half")
        };
    }
    format!("{hundredths}")
}

/// A time in quarter notes: "bar 2 beat 2 and a half", or "bar 1" at its start.
fn place(time: f32, bar: f32, beat: f32) -> String {
    let bars = (time / bar + 1e-4).floor();
    let beats = number((time - bars * bar).max(0.0) / beat + 1.0);
    if beats == "1" {
        format!("bar {}", bars + 1.0)
    } else {
        format!("bar {} beat {beats}", bars + 1.0)
    }
}

/// A length in quarter notes: "one eighth long", or "2 beats long".
pub(super) fn length(length: f32, beat: f32) -> String {
    let near = |quarters: f32| (length - quarters).abs() < 1e-3;
    if near(0.5) {
        return "one eighth long".to_string();
    }
    if near(0.25) {
        return "one sixteenth long".to_string();
    }
    match number(length / beat).as_str() {
        "1" => "1 beat long".to_string(),
        "half" => "half a beat long".to_string(),
        beats => format!("{beats} beats long"),
    }
}

/// Where a note is: "B4, bar 2 beat 3."
pub(super) fn moved(note: &Note, bar: f32, beat: f32) -> String {
    format!(
        "{}, {}.",
        kudelma_core::note_text(note.pitch),
        place(note.start, bar, beat)
    )
}

/// All of a note: "A4, bar 2 beat 2 and a half, one eighth long, velocity 50%."
pub(super) fn note(note: &Note, bar: f32, beat: f32) -> String {
    let percent = |share: f32| (share * 100.0).round();
    let chance = if note.chance < 1.0 {
        format!(", chance {}%", percent(note.chance))
    } else {
        String::new()
    };
    format!(
        "{}, {}, {}, velocity {}%{chance}.",
        kudelma_core::note_text(note.pitch),
        place(note.start, bar, beat),
        length(note.length, beat),
        percent(note.velocity),
    )
}

/// What was done with `count` notes: "Note removed." or "3 notes copied."
pub(super) fn done(count: usize, what: &str) -> String {
    if count == 1 {
        format!("Note {what}.")
    } else {
        format!("{count} notes {what}.")
    }
}

/// The other notes of `chord`, the notes that start together, for its note
/// `at`: "Starts with E4 and C5."
fn chord(notes: &[Note], chord: &[usize], at: usize) -> String {
    let others = chord.iter().filter(|other| **other != at);
    let with: Vec<String> = others
        .map(|other| kudelma_core::note_text(notes[*other].pitch))
        .collect();
    match with.split_last() {
        None => String::new(),
        Some((only, [])) => format!(" Starts with {only}."),
        Some((last, rest)) => format!(" Starts with {} and {last}.", rest.join(", ")),
    }
}

/// How much there is: "4 bars, 18 notes."
fn count(phrase: &Phrase) -> String {
    let many = |count: usize, one: &str| format!("{count} {one}{}", if count == 1 { "" } else { "s" });
    let notes = match phrase.notes().len() {
        0 => "no notes".to_string(),
        notes => many(notes, "note"),
    };
    format!("{}, {notes}.", many(phrase.bars as usize, "bar"))
}

/// Adds the phrase's words, and an option for each of its notes, in time.
pub(super) fn nodes(app: &App, bounds: Rect, nodes: &mut CustomNodes) {
    let Some(phrase) = app.phrase() else { return };
    let view = &app.session.dock.notes;
    let layout = Layout::new(view, &phrase.rows, bounds);
    nodes.add(["about"], Access::label(count(&phrase)), layout.ruler);
    let notes = phrase.notes();
    // In this order the notes that start together stand together.
    let order = edits::in_time(notes);
    let chords = order.chunk_by(|a, b| notes[*a].start == notes[*b].start);
    let each = chords.flat_map(|chord| chord.iter().map(move |at| (chord, at)));
    for (place, (with, at)) in each.enumerate() {
        let drawn = &notes[*at];
        let access = Access::new(
            Role::ListBoxOption,
            note(drawn, phrase.bar(), phrase.beat()) + &chord(notes, with, *at),
        )
        .states(States {
            selected: view.selected.contains(at),
            ..States::default()
        })
        .position_in_set(place + 1)
        .size_of_set(order.len())
        .action(Action::Click);
        // A note out of view has a place, and no size.
        let shown = cut(layout.note(drawn), layout.notes);
        let place = shown.unwrap_or(Rect::new(layout.notes.position(), Size::ZERO));
        nodes.add(path(*at), access, place).focusable();
    }
    // The bar that the keys are on. The others are a key away.
    if let Some((at, drawn)) = (view.at.filter(|_| view.below)).and_then(|at| Some((at, phrase.notes().get(at)?))) {
        let name = format!("{} of {}", view.shows.name(), kudelma_core::note_text(drawn.pitch));
        let access = Access::new(Role::Slider, name).value(Value::Number {
            value: f64::from(view.shows.of(drawn) * 100.0),
            min: 0.0,
            max: 100.0,
            step: Some(1.0),
        });
        nodes.add(bar_path(at), access, layout.below).focusable();
    }
}

/// A number that changes when [`nodes`] would.
pub(super) fn version(app: &App) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    if let Some(phrase) = app.phrase() {
        (std::sync::Arc::as_ptr(&phrase.notes), phrase.bars, phrase.module.0).hash(&mut hasher);
        phrase.beat().to_bits().hash(&mut hasher);
        phrase.rows.hash_into(&mut hasher);
        phrase.bar().to_bits().hash(&mut hasher);
    }
    let view = &app.session.dock.notes;
    [view.from, view.span, view.middle].map(f32::to_bits).hash(&mut hasher);
    (&view.selected, view.at, view.below, view.shows, view.only_scale).hash(&mut hasher);
    hasher.finish()
}
