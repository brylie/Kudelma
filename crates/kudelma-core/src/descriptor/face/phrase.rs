//! What a note picture in its phrase form draws: the clip of stored notes that
//! plays over its whole length, where it is, and which of its notes sound
//! (module-faces.md, The phrase picture). The module publishes a
//! [`PhraseState`] as its read-out (telemetry.md, Module read-outs).

use crate::Notes;

/// How many words hold one bit for each note a clip can have.
const NOTE_WORDS: usize = Notes::MAX_NOTES.div_ceil(u32::BITS as usize);

/// The bit of a wait's word that says it is in beats.
const BEATS: u16 = 1 << 15;

/// One phrase of a module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhraseSlot {
    /// The data slot of the clip.
    pub clip: &'static str,
    /// The parameter that says how long the phrase is, in bars.
    pub length: &'static str,
}

/// What a module does with its phrases.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhraseOrder {
    /// It has one, and this parameter says whether it goes round: on or off.
    Round(&'static str),
    /// Its phrases take turns.
    Turns {
        /// The parameter that says how many there are, from the first on.
        count: &'static str,
        /// The transient parameter that takes a press on the tile: a phrase by its
        /// number, from 1. Those after the last one are in [`PhrasePress`].
        by_hand: &'static str,
    },
}

/// A press on the tile of a module whose phrases take turns, as its `by_hand`
/// parameter takes it: a letter from 1 to the most phrases, and then these.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhrasePress {
    /// Phrase `0`, from 0, is to play next.
    Phrase(usize),
    /// The one before is to play next.
    Previous,
    /// The one after is to play next.
    Next,
    /// Phrase `0`, from 0, is taken out, and those after it move up. It comes
    /// ahead of the new clips and the new count.
    Removed(usize),
}

impl PhrasePress {
    /// The value of `by_hand` for this press, with at most `most` phrases.
    pub const fn value(self, most: usize) -> f32 {
        (match self {
            Self::Phrase(phrase) => phrase + 1,
            Self::Previous => most + 1,
            Self::Next => most + 2,
            Self::Removed(phrase) => most + 3 + phrase,
        }) as f32
    }

    /// The press that `value` says, or `None` for 0, which is no press.
    pub fn from_value(value: f32, most: usize) -> Option<Self> {
        let at = (value.round().max(0.0) as usize).checked_sub(1)?;
        Some(match at.checked_sub(most) {
            None => Self::Phrase(at),
            Some(0) => Self::Previous,
            Some(1) => Self::Next,
            Some(after) => Self::Removed((after - 2).min(most.saturating_sub(1))),
        })
    }

    /// The highest value of `by_hand`, with at most `most` phrases.
    pub const fn last(most: usize) -> f32 {
        Self::Removed(most - 1).value(most)
    }
}

/// What a phrase picture needs from its module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhraseDraw {
    /// Its phrases, in order. It draws the one that plays.
    pub phrases: &'static [PhraseSlot],
    /// What it does with them.
    pub order: PhraseOrder,
    /// The display value that is 1 while the place moves, so the app draws on
    /// every frame.
    pub moving: &'static str,
}

/// How long the marked phrase still waits.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PhraseWait {
    /// Nothing runs, so nothing says when it comes.
    #[default]
    Unknown,
    /// So many bars, rounded up.
    Bars(u16),
    /// So many beats, rounded up.
    Beats(u16),
}

/// The phrase that is marked to play next, and when it comes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhraseNext {
    /// Which one, from 0.
    pub phrase: u8,
    /// How long it still waits.
    pub wait: PhraseWait,
}

/// Where a phrase plays now, as its module publishes it.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PhraseState {
    /// The place in the phrase, in quarter notes from its start. 0 while it
    /// waits. Not a share of the length: that can be modulated, and the picture
    /// is as long as it was set.
    pub place: f32,
    /// Which phrase plays, or played last, from 0.
    pub phrase: u8,
    /// The phrase that is marked to play next, if one is.
    pub next: Option<PhraseNext>,
    /// One bit for each note that sounds, by its number in the clip.
    sounding: [u32; NOTE_WORDS],
}

impl PhraseState {
    /// How many words its read-out has.
    pub const WORDS: usize = 2 + NOTE_WORDS;

    /// Marks note `index` of the clip as one that sounds.
    pub fn sound(&mut self, index: usize) {
        if let Some(word) = self.sounding.get_mut(index / u32::BITS as usize) {
            *word |= 1 << (index % u32::BITS as usize);
        }
    }

    /// Whether note `index` of the clip sounds.
    pub fn sounds(&self, index: usize) -> bool {
        self.sounding
            .get(index / u32::BITS as usize)
            .is_some_and(|word| word & (1 << (index % u32::BITS as usize)) != 0)
    }

    /// Writes the state into a read-out's words. It allocates nothing, so a
    /// module calls it on the audio thread.
    pub fn write(&self, words: &mut [u32]) {
        let state = [self.place.to_bits(), self.turns()].into_iter().chain(self.sounding);
        for (word, value) in words.iter_mut().zip(state) {
            *word = value;
        }
    }

    /// The phrases in one word, by its bytes: the one that plays, the marked one
    /// from 1 or 0 for none, and how long it waits, with the highest bit for
    /// beats. All 0 is the first phrase with nothing marked.
    fn turns(&self) -> u32 {
        let [marked, wait] = self.next.map_or([0; 2], |next| {
            let wait = match next.wait {
                PhraseWait::Unknown => 0,
                PhraseWait::Bars(bars) => bars.min(BEATS - 1),
                PhraseWait::Beats(beats) => beats.min(BEATS - 1) | BEATS,
            };
            [u32::from(next.phrase) + 1, u32::from(wait)]
        });
        u32::from(self.phrase) | marked << 8 | wait << 16
    }

    /// Reads the state back from a read-out's words. A read-out the module has
    /// not written yet is all 0, and gives the default.
    pub fn read(words: &[u32]) -> Self {
        let word = |at: usize| words.get(at).copied().unwrap_or(0);
        let place = f32::from_bits(word(0));
        let turns = word(1);
        Self {
            place: if place.is_finite() { place.max(0.0) } else { 0.0 },
            phrase: turns as u8,
            next: ((turns >> 8) as u8).checked_sub(1).map(|phrase| PhraseNext {
                phrase,
                wait: match (turns >> 16) as u16 {
                    0 => PhraseWait::Unknown,
                    beats if beats & BEATS != 0 => PhraseWait::Beats(beats & !BEATS),
                    bars => PhraseWait::Bars(bars),
                },
            }),
            sounding: core::array::from_fn(|at| word(2 + at)),
        }
    }
}

#[cfg(test)]
mod tests;
