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

/// The latest that a note can start, and the longest it can be made, in quarter
/// notes. It is far past the longest loop, and a start is still exact as text.
pub(super) const LATEST: f32 = 10_000.0;

/// How much finer a time step is with Shift.
pub(super) const FINER: f32 = 10.0;

/// The step of a key while Snap is off, in quarter notes.
pub(super) const FREE_STEP: f32 = 0.25;

/// How far a key moves a velocity, as on every number box: 1%, with Shift a
/// tenth of that, and with Ctrl (Cmd on a Mac) 10%.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Hundredths {
    /// A tenth of one.
    Tenth,
    /// One.
    One,
    /// Ten.
    Ten,
}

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
    /// Louder, or quieter with `back`.
    Velocity {
        /// Quieter.
        back: bool,
        /// How many hundredths.
        by: Hundredths,
    },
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
        start: start.clamp(0.0, LATEST),
        length: length.clamp(SHORTEST, LATEST),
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
            start: (last.start + last.length).min(LATEST.max(last.start)),
            length,
            ..*last
        },
    )
}

/// `notes` with the `chosen` ones moved by `time` and by `rows` semitones, all
/// by the same amount: as far as the first can go back, the last can go on, and
/// the highest and the lowest can go up and down.
pub(super) fn moved(notes: &[Note], chosen: &BTreeSet<usize>, time: f32, rows: f32) -> Vec<Note> {
    let of = || chosen.iter().filter_map(|at| notes.get(*at));
    let first = of().map(|note| note.start).fold(f32::MAX, f32::min);
    let last = of().map(|note| note.start).fold(0.0, f32::max);
    // A note that a patch put later still can stay there.
    let time = time.min((LATEST - last).max(0.0)).max(-first);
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

/// `notes` with the `chosen` ones longer by `by`, or shorter, all by the same
/// amount: until the shortest is as short, or the longest as long, as it can be.
pub(super) fn resized(notes: &[Note], chosen: &BTreeSet<usize>, by: f32) -> Vec<Note> {
    let of = || chosen.iter().filter_map(|at| notes.get(*at)).map(|note| note.length);
    let (least, most) = (of().fold(f32::MAX, f32::min), of().fold(0.0, f32::max));
    // A length that a patch put past a limit can stay there.
    let by = by.min((LATEST - most).max(0.0)).max((SHORTEST - least).min(0.0));
    changed(notes, chosen, |note| Note {
        length: (note.length + by)
            .min(LATEST.max(note.length))
            .max(SHORTEST.min(note.length)),
        ..*note
    })
}

/// `notes` with the velocity of the `chosen` ones `by` more, all by the same
/// amount: until the loudest is at 1, or the quietest at 0.
pub(super) fn louder(notes: &[Note], chosen: &BTreeSet<usize>, by: f32) -> Vec<Note> {
    let of = || chosen.iter().filter_map(|at| notes.get(*at)).map(|note| note.velocity);
    let (least, most) = (of().fold(1.0, f32::min), of().fold(0.0, f32::max));
    let by = by.min(1.0 - most).max(-least);
    changed(notes, chosen, |note| Note {
        velocity: (note.velocity + by).clamp(0.0, 1.0),
        ..*note
    })
}

/// `notes` with the velocities of those whose bar is between two places on a
/// straight line from one to the other. A place is an x and a velocity, and
/// `xs` are where the bars are.
pub(super) fn ramped(notes: &[Note], xs: &[f32], from: (f32, f32), to: (f32, f32)) -> Vec<Note> {
    let (left, right) = if from.0 <= to.0 { (from, to) } else { (to, from) };
    let wide = right.0 - left.0;
    let each = notes.iter().zip(xs);
    each.map(|(note, x)| {
        if *x < left.0 || *x > right.0 {
            return *note;
        }
        let share = if wide > 0.0 { (x - left.0) / wide } else { 1.0 };
        Note {
            velocity: (left.1 + (right.1 - left.1) * share).clamp(0.0, 1.0),
            ..*note
        }
    })
    .collect()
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
        Nudge::Velocity { back, by } => {
            let by = match by {
                Hundredths::Tenth => 0.001,
                Hundredths::One => 0.01,
                Hundredths::Ten => 0.1,
            };
            louder(notes, chosen, if back { -by } else { by })
        }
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
