//! The rows of the note editor: the notes of the patch's tuning, or only those
//! of its scale (note-editor.md, What it shows).
//!
//! A *place* counts rows from the lowest one, which is 0. A pitch between two
//! rows has a place between theirs.

use super::SEMITONES;
use super::layout::{HIGHEST, LOWEST};
use kudelma_core::Note;
use kudelma_core::scale::{Scale, Tuning};
use std::collections::BTreeSet;
use std::hash::{Hash, Hasher};

/// The most rows there are. A tuning with more notes than that between the
/// lowest and the highest pitch has the 12 equal steps for rows.
const MOST: f64 = 4096.0;

/// How near to a row a place is that counts as on it, in rows.
const ON_A_ROW: f32 = 1e-3;

/// One row.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Row {
    /// Its pitch, in semitones from middle C.
    pub(super) semitone: f32,
    /// Its class in the tuning.
    class: usize,
    /// It is drawn darker: it is not in the scale, or it is a black key where
    /// the scale has every note.
    pub(super) dark: bool,
    /// It is the root of the scale, whose name and line count the octaves.
    pub(super) root: bool,
}

/// Every row, from the lowest.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Rows {
    each: Vec<Row>,
    /// The scale leaves some notes of the tuning out.
    pub(super) scaled: bool,
    /// Only the rows of the scale are here.
    pub(super) few: bool,
}

impl Rows {
    /// Every note of `tuning` that the editor reaches, with those in `scale`
    /// marked.
    pub(super) fn new(tuning: &Tuning, scale: Scale) -> Self {
        let octave = tuning.period_cents() / 100.0;
        let (low, high) = (f64::from(LOWEST), f64::from(HIGHEST));
        let count = tuning.count();
        if (high - low) / octave * count as f64 > MOST {
            return Self::new(&Tuning::EQUAL_12, Scale::CHROMATIC);
        }
        let scale = scale.fit(count);
        let scaled = scale.notes(count) < count;
        let octaves = (low / octave).floor() as i32..=(high / octave).floor() as i32;
        let rows = octaves.flat_map(|octave| (0..count).map(move |class| (class, octave)));
        let each = rows.filter_map(|(class, octave)| {
            let semitone = tuning.cents_of(class, octave) / 100.0;
            let black = count == 12 && matches!(class, 1 | 3 | 6 | 8 | 10);
            (low..=high).contains(&semitone).then_some(Row {
                semitone: semitone as f32,
                class,
                dark: if scaled { !scale.contains(class) } else { black },
                root: class == scale.root(),
            })
        });
        let each: Vec<Row> = each.collect();
        if each.is_empty() {
            // A period wider than the keyboard may have no note on it.
            return Self::new(&Tuning::EQUAL_12, Scale::CHROMATIC);
        }
        Self {
            each,
            scaled,
            few: false,
        }
    }

    /// Only the rows of `scale`, and those nearest to `pitches`, in semitones,
    /// so that no note is hidden. A scale with no notes leaves every row.
    pub(super) fn only(mut self, scale: Scale, pitches: impl Iterator<Item = f32>) -> Self {
        if !self.scaled || !self.each.iter().any(|row| scale.contains(row.class)) {
            return self;
        }
        let stay: BTreeSet<usize> = pitches.map(|pitch| self.nearest(pitch)).collect();
        self.few = true;
        let mut at = 0;
        self.each.retain(|row| {
            at += 1;
            !row.dark || stay.contains(&(at - 1))
        });
        self
    }

    /// Adds where each row is to `hasher`.
    pub(super) fn hash_into(&self, hasher: &mut impl Hasher) {
        for row in &self.each {
            row.semitone.to_bits().hash(hasher);
        }
    }

    /// The place of the highest row.
    pub(super) fn last(&self) -> usize {
        self.each.len() - 1
    }

    /// Row `at`.
    pub(super) fn row(&self, at: usize) -> Row {
        self.each[at.min(self.last())]
    }

    /// The row nearest to `semitone`.
    pub(super) fn nearest(&self, semitone: f32) -> usize {
        self.at(self.place(semitone))
    }

    /// The row at `place`.
    pub(super) fn at(&self, place: f32) -> usize {
        place.round().clamp(0.0, self.last() as f32) as usize
    }

    /// The place of `semitone`. Past the ends a row is a semitone.
    pub(super) fn place(&self, semitone: f32) -> f32 {
        let over = self.each.partition_point(|row| row.semitone <= semitone);
        let Some(under) = over.checked_sub(1) else {
            return semitone - self.each[0].semitone;
        };
        let low = self.each[under].semitone;
        let step = self.each.get(over).map_or(1.0, |row| row.semitone - low);
        under as f32 + (semitone - low) / step
    }

    /// The pitch at `place`, in semitones from middle C.
    pub(super) fn semitone(&self, place: f32) -> f32 {
        let near = place.round();
        let place = if (place - near).abs() < ON_A_ROW { near } else { place };
        let under = place.floor().clamp(0.0, self.last() as f32);
        let low = self.each[under as usize].semitone;
        let next = self.each.get(under as usize + 1);
        let step = next.filter(|_| place >= 0.0).map_or(1.0, |row| row.semitone - low);
        low + (place - under) * step
    }

    /// `notes` with the `chosen` ones `by` rows higher, or lower: as far as the
    /// highest and the lowest can go.
    pub(super) fn climbed(&self, notes: &[Note], chosen: &BTreeSet<usize>, by: f32) -> Vec<Note> {
        let place = |note: &Note| self.place(note.pitch * SEMITONES);
        let of = || chosen.iter().filter_map(|at| notes.get(*at)).map(place);
        let (low, high) = (of().fold(f32::MAX, f32::min), of().fold(f32::MIN, f32::max));
        let by = by.min((self.last() as f32 - high).max(0.0)).max((-low).min(0.0));
        let each = notes.iter().enumerate();
        each.map(|(at, note)| {
            if by == 0.0 || !chosen.contains(&at) {
                return *note;
            }
            Note {
                pitch: self.semitone(place(note) + by) / SEMITONES,
                ..*note
            }
        })
        .collect()
    }
}
