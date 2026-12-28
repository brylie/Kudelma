//! The rows of a module that gives notes to voices, taken from its
//! allocator's voices: which note each voice has, as a whole semitone
//! (module-faces.md, Note names in the voice cells).

use super::VoiceRows;
use kudelma_core::signal::pitch;
use kudelma_dsp::voice::{MAX_VOICES, NoteId, Voice};

/// The shortest time between two names of one voice that a bend or a glide
/// moves, in seconds: vibrato between two semitones would flicker.
const NAME_HOLD: f32 = 0.25;

/// What one voice's row was last taken from.
#[derive(Clone, Copy, Debug, Default)]
struct Seen {
    /// The voice's serial of starts, 0 for none.
    started: u64,
    /// The note it had.
    id: Option<NoteId>,
    /// Its shown name, in whole semitones from middle C.
    semitone: f32,
    /// How many frames ago the name last changed.
    age: usize,
}

/// A [`VoiceRows`] that follows the voices of an allocator. A fixed size,
/// so nothing here allocates.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct NoteRows {
    rows: VoiceRows,
    seen: [Seen; MAX_VOICES],
}

impl NoteRows {
    /// Takes `voices` at the end of a block of `frames`. The rows change
    /// only when a voice starts, is let go, or gets another name, so a bend
    /// inside one semitone moves nothing.
    pub fn follow(&mut self, voices: &[Voice], frames: usize, sample_rate: f32) {
        self.rows.set_count(voices.len());
        let hold = (NAME_HOLD * sample_rate) as usize;
        for (voice, state) in voices.iter().take(MAX_VOICES).enumerate() {
            let seen = &mut self.seen[voice];
            let Some(note) = state.note else {
                *seen = Seen::default();
                continue;
            };
            seen.age = seen.age.saturating_add(frames);
            let semitone = (note.pitch / pitch::PER_SEMITONE).round();
            let shown = semitone * pitch::PER_SEMITONE;
            let started = state.started() != seen.started;
            // The return to a mono key still held shows its name at once,
            // with no ring, and a bend's name waits.
            let renamed = semitone != seen.semitone && (seen.id != Some(note.id) || seen.age >= hold);
            if started {
                self.rows.start(voice, shown);
            } else if renamed {
                self.rows.move_to(voice, shown);
            }
            if started || renamed {
                seen.semitone = semitone;
                seen.age = 0;
            }
            seen.started = state.started();
            seen.id = Some(note.id);
            // A note can start and end inside one block.
            self.rows.set_held(voice, state.held);
        }
        self.seen[voices.len().min(MAX_VOICES)..].fill(Seen::default());
    }

    /// Forgets every voice, as [`VoiceRows::clear`].
    pub fn clear(&mut self) {
        self.rows.clear();
        self.seen = Default::default();
    }

    /// What `Module::readout_version` gives.
    pub fn version(&self) -> u32 {
        self.rows.version()
    }

    /// What `Module::readout` writes.
    pub fn write(&self, words: &mut [u32]) {
        self.rows.write(words);
    }
}

#[cfg(test)]
mod tests;
