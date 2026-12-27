//! Changes of a phrase's notes: a list of notes in, a list out. None of them
//! changes a note's place in the list, but for [`without`].

use super::SEMITONES;
use super::layout::{HIGHEST, LOWEST};
use kudelma_core::Note;
use std::collections::BTreeSet;

/// The velocity of a note that is drawn.
const VELOCITY: f32 = 0.7;

/// The shortest a note can be made, in quarter notes: a 1/64.
pub(super) const SHORTEST: f32 = 0.0625;

/// How much finer a time step is with Shift.
const FINER: f32 = 10.0;

/// The step of a key while Snap is off, in quarter notes.
const FREE_STEP: f32 = 0.25;

/// What an arrow key does to the notes it holds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Nudge {
    /// Later, or earlier with `back`.
    Time {
        /// Earlier.
        back: bool,
        /// Ten times finer.
        fine: bool,
    },
    /// This many rows up.
    Rows(i8),
    /// Longer, or shorter with `back`.
    Length {
        /// Shorter.
        back: bool,
        /// Ten times finer.
        fine: bool,
    },
}

/// The places of `notes` in the order they start, and from the lowest where
/// they start together.
pub(super) fn in_time(notes: &[Note]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..notes.len()).collect();
    order.sort_by(|a, b| {
        let (a, b) = (&notes[*a], &notes[*b]);
        a.start.total_cmp(&b.start).then(a.pitch.total_cmp(&b.pitch))
    });
    order
}

/// A note at `pitch`, in semitones from middle C.
pub(super) fn drawn(pitch: f32, start: f32, length: f32) -> Note {
    Note {
        pitch: pitch / SEMITONES,
        start: start.max(0.0),
        length: length.max(SHORTEST),
        velocity: VELOCITY,
        chance: Note::DEFAULT_CHANCE,
    }
}

/// The note that `+` adds after `last`: as high and as loud, and one step long.
/// Middle C at the start in an empty phrase.
pub(super) fn after(last: Option<&Note>, length: f32) -> Note {
    last.map_or_else(
        || drawn(0.0, 0.0, length),
        |last| Note {
            start: last.start + last.length,
            length,
            ..*last
        },
    )
}

/// `notes` with the `chosen` ones moved by `time` and by `rows` semitones, all
/// by the same amount: as far as the first can go back and the highest and the
/// lowest can go up and down.
pub(super) fn moved(notes: &[Note], chosen: &BTreeSet<usize>, time: f32, rows: f32) -> Vec<Note> {
    let of = || chosen.iter().filter_map(|at| notes.get(*at));
    let first = of().map(|note| note.start).fold(f32::MAX, f32::min);
    let time = time.max(-first);
    let low = of().map(|note| note.pitch * SEMITONES).fold(f32::MAX, f32::min);
    let high = of().map(|note| note.pitch * SEMITONES).fold(f32::MIN, f32::max);
    let rows = rows.min((HIGHEST - high).max(0.0)).max((LOWEST - low).min(0.0));
    changed(notes, chosen, |note| Note {
        start: (note.start + time).max(0.0),
        // Sums of decimals drift, and a pitch is a whole number of semitones as
        // often as not.
        pitch: if rows == 0.0 {
            note.pitch
        } else {
            ((note.pitch * SEMITONES + rows) * 1e3).round() / 1e3 / SEMITONES
        },
        ..*note
    })
}

/// `notes` with the `chosen` ones longer by `by`, or shorter.
pub(super) fn resized(notes: &[Note], chosen: &BTreeSet<usize>, by: f32) -> Vec<Note> {
    changed(notes, chosen, |note| Note {
        length: (note.length + by).max(SHORTEST.min(note.length)),
        ..*note
    })
}

/// `notes` with `change` made to the `chosen` ones.
fn changed(notes: &[Note], chosen: &BTreeSet<usize>, change: impl Fn(&Note) -> Note) -> Vec<Note> {
    let each = notes.iter().enumerate();
    each.map(|(at, note)| if chosen.contains(&at) { change(note) } else { *note })
        .collect()
}

/// `notes` after an arrow key, with a Snap step of `step`.
pub(super) fn nudged(notes: &[Note], chosen: &BTreeSet<usize>, nudge: Nudge, step: Option<f32>) -> Vec<Note> {
    let by = |back: bool, fine: bool| {
        let step = step.unwrap_or(FREE_STEP) / if fine { FINER } else { 1.0 };
        if back { -step } else { step }
    };
    match nudge {
        Nudge::Time { back, fine } => moved(notes, chosen, by(back, fine), 0.0),
        Nudge::Rows(rows) => moved(notes, chosen, 0.0, f32::from(rows)),
        Nudge::Length { back, fine } => resized(notes, chosen, by(back, fine)),
    }
}

/// `notes` without the `chosen` ones, and where the note after them is now, or
/// the one before them.
pub(super) fn without(notes: &[Note], chosen: &BTreeSet<usize>) -> (Vec<Note>, Option<usize>) {
    let order = in_time(notes);
    let last = order.iter().rposition(|at| chosen.contains(at)).unwrap_or(0);
    let stays = |at: &&usize| !chosen.contains(at);
    let next = order[last..]
        .iter()
        .find(stays)
        .or_else(|| order[..last].iter().rfind(stays));
    let at = next.map(|next| next - chosen.range(..*next).count());
    let left = notes.iter().enumerate().filter(|(at, _)| !chosen.contains(at));
    (left.map(|(_, note)| *note).collect(), at)
}
