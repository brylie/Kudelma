//! What a note picture in its phrase form draws: a clip of stored notes over
//! its whole length, where it plays, and which of its notes sound
//! (module-faces.md, The phrase picture). The module publishes a
//! [`PhraseState`] as its read-out (telemetry.md, Module read-outs).

use crate::Notes;

/// How many words hold one bit for each note a clip can have.
const NOTE_WORDS: usize = Notes::MAX_NOTES.div_ceil(u32::BITS as usize);

/// What a phrase picture needs from its module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhraseDraw {
    /// The data slot of the clip.
    pub clip: &'static str,
    /// The parameter that says how long the phrase is, in bars.
    pub length: &'static str,
    /// The parameter that says whether it goes round: on or off.
    pub round: &'static str,
    /// The display value that is 1 while the place moves, so the app draws on
    /// every frame.
    pub moving: &'static str,
}

/// Where a phrase plays now, as its module publishes it.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PhraseState {
    /// The place in the phrase, in quarter notes from its start. 0 while it
    /// waits. Not a share of the length: that can be modulated, and the picture
    /// is as long as it was set.
    pub place: f32,
    /// One bit for each note that sounds, by its number in the clip.
    sounding: [u32; NOTE_WORDS],
}

impl PhraseState {
    /// How many words its read-out has.
    pub const WORDS: usize = 1 + NOTE_WORDS;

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
        let state = core::iter::once(self.place.to_bits()).chain(self.sounding);
        for (word, value) in words.iter_mut().zip(state) {
            *word = value;
        }
    }

    /// Reads the state back from a read-out's words. A read-out the module has
    /// not written yet is all 0, and gives the default.
    pub fn read(words: &[u32]) -> Self {
        let word = |at: usize| words.get(at).copied().unwrap_or(0);
        let place = f32::from_bits(word(0));
        Self {
            place: if place.is_finite() { place.max(0.0) } else { 0.0 },
            sounding: core::array::from_fn(|at| word(1 + at)),
        }
    }
}

#[cfg(test)]
mod tests;
