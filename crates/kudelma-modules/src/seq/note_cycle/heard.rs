//! The note that a player hears as they draw or move it (note-editor.md, Hear):
//! on a voice of the module, beside the phrase, and also while that stands.

use kudelma_core::Note;
use kudelma_dsp::voice::{Allocator, Note as Voiced, NoteId};

/// How long it sounds, in seconds: long enough for its pitch, and short enough
/// to draw the next one.
const SECONDS: f32 = 0.3;

/// Its name among the voices. The phrase's notes are named by the 32 bits of
/// their pitch, so none has this one.
const ID: NoteId = NoteId(u64::MAX);

/// The note that is asked for, and how much is left of the one that sounds.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Heard {
    asked: Option<Voiced>,
    /// The frames it still sounds. 0 when none does.
    left: u32,
}

impl Heard {
    /// Asks for `note` on the next frame. It takes the place of one that sounds.
    pub(super) fn ask(&mut self, note: Note) {
        self.asked = Some(Voiced {
            id: ID,
            pitch: note.pitch,
            velocity: note.velocity,
            pressure: 0.0,
            timbre: 0.0,
        });
    }

    /// One frame at `rate`: starts the note that was asked for, or ends one
    /// whose time is over.
    pub(super) fn frame(&mut self, voices: &mut Allocator, rate: f32) {
        if let Some(note) = self.asked.take() {
            if self.left > 0 {
                voices.note_off(ID);
            }
            voices.note_on(note);
            self.left = (rate * SECONDS) as u32;
        } else if self.left > 0 {
            self.left -= 1;
            if self.left == 0 {
                voices.note_off(ID);
            }
        }
    }
}
