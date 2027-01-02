//! The notes that a module of stored phrases plays: the player of its clip, its
//! voices, the chances, and the note that a player hears as they draw it. The Note
//! Cycle and the Phrase Sequencer share it.

use super::heard::Heard;
use super::note_cycle::place::Move;
use crate::voice::UNUSED_PITCH;
use kudelma_core::{Note, NoteEvent, NotePlayer, Notes, PhraseState, PortIo};
use kudelma_dsp::random::Rng;
use kudelma_dsp::voice::{Allocator, Mode, Note as Voiced, NoteId, Voice};

/// What plays on one frame.
#[derive(Clone, Copy)]
pub(super) struct Playing<'a> {
    pub clip: &'a Notes,
    /// How long the loop of the clip is, in quarter notes.
    pub length: f64,
    pub play: Move,
}

/// The notes that a module holds.
pub(super) struct Voices {
    player: NotePlayer,
    allocator: Allocator,
    chances: Rng,
    /// The note that the player hears as they draw it.
    heard: Heard,
}

impl Voices {
    /// No note yet, with the draws of `chances`.
    pub fn new(chances: Rng) -> Self {
        Self {
            player: NotePlayer::new(),
            allocator: Allocator::new(1),
            chances,
            heard: Heard::default(),
        }
    }

    /// Draws the chances from `chances` from now on.
    pub fn restart(&mut self, chances: Rng) {
        self.chances = chances;
    }

    /// Plays `note` once, beside the phrase.
    pub fn hear(&mut self, note: Note) {
        self.heard.ask(note);
    }

    /// Which voices hold a note, for the faces after the module.
    pub fn held_notes(&self) -> kudelma_core::HeldNotes {
        crate::note::stream::held_notes(&self.allocator)
    }

    /// Forgets every note, in place: a new player allocates.
    pub fn reset(&mut self) {
        let Self {
            player,
            allocator,
            chances: _,
            heard,
        } = self;
        player.reset();
        *allocator = Allocator::new(1);
        *heard = Heard::default();
    }

    /// Takes the notes of `other`, field by field: a clone of the player
    /// allocates.
    pub fn copy_from(&mut self, other: &Self) {
        let Self {
            player,
            allocator,
            chances,
            heard,
        } = other;
        self.player.clone_from(player);
        self.allocator.clone_from(allocator);
        self.chances.clone_from(chances);
        self.heard.clone_from(heard);
    }

    /// Plays one frame on at most `capacity` voices, at `rate` frames a second.
    pub fn frame(&mut self, capacity: usize, mode: Mode, rate: f32, playing: Playing<'_>) {
        self.allocator.configure(capacity, mode, 1);
        self.allocator.begin_frame(None);
        self.heard.frame(&mut self.allocator, rate);
        self.play(playing);
    }

    fn play(&mut self, Playing { clip, length, play }: Playing<'_>) {
        let Self {
            player,
            allocator,
            chances,
            ..
        } = self;
        let mut event = |event: NoteEvent| match event {
            NoteEvent::Start { note, .. } => {
                // Drawn for each note, so one with a chance of 1 moves the
                // others' draws no differently than any other does.
                let plays = chances.draw() < note.chance;
                if plays {
                    allocator.note_on(Voiced {
                        id: id_of(note.pitch),
                        pitch: note.pitch,
                        velocity: note.velocity,
                        pressure: 0.0,
                        timbre: 0.0,
                    });
                }
                plays
            }
            NoteEvent::End { pitch, .. } => {
                allocator.note_off(id_of(pitch));
                true
            }
        };
        let mut playing = player.with(clip, length);
        match play {
            Move::Silent => playing.stop(event),
            Move::Start { from, origin, to } => {
                playing.jump_to(from, origin, &mut event);
                playing.go_to(to, event);
            }
            Move::Go { to } => playing.go_to(to, event),
            Move::Wait { to } => playing.end_to(to, event),
        }
    }

    /// Writes the voices on `frame` to the outputs for pitch, gate, and velocity.
    /// Says whether any voice holds a note.
    pub fn write(&self, io: &mut PortIo<'_>, [pitch, gate, velocity]: [usize; 3], frame: usize) -> bool {
        let mut lit = false;
        io.set_newest(frame, self.allocator.newest());
        for (voice, state) in self.allocator.voices().iter().enumerate() {
            let note = state.note;
            lit |= state.gate;
            io.voice_output(pitch, voice, 0)[frame] = note.map_or(UNUSED_PITCH, |note| note.pitch);
            io.voice_output(gate, voice, 0)[frame] = if state.gate { 1.0 } else { 0.0 };
            io.voice_output(velocity, voice, 0)[frame] = note.map_or(0.0, |note| note.velocity);
        }
        lit
    }

    /// Marks in `state` the notes that a voice plays now: not one that a newer
    /// note took the voice of.
    pub fn show(&self, state: &mut PhraseState) {
        let voices = self.allocator.voices();
        for (index, pitch) in self.player.sounding() {
            let plays = |voice: &Voice| voice.gate && voice.note.is_some_and(|note| note.id == id_of(pitch));
            if voices.iter().any(plays) {
                state.sound(index);
            }
        }
    }
}

/// What a phrase picture reads, and whether it changed. A phrase that stands still
/// costs the app nothing.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Shown {
    state: PhraseState,
    moving: bool,
    version: u32,
}

impl Shown {
    /// Takes what a call came to.
    pub fn take(&mut self, state: PhraseState) {
        self.moving = state != self.state;
        self.state = state;
        self.version = self.version.wrapping_add(u32::from(self.moving));
    }

    /// Goes back to a phrase at rest, as something new to read.
    pub fn clear(&mut self) {
        *self = Self {
            version: self.version.wrapping_add(1),
            ..Self::default()
        };
    }

    /// What the module gives as its read-out.
    pub fn write(&self, words: &mut [u32]) {
        self.state.write(words);
    }

    /// Moves on when the read-out changes.
    pub fn version(&self) -> u32 {
        self.version
    }

    /// 1 while the read-out changes, for the display that asks for frames.
    pub fn moving(&self) -> f32 {
        f32::from(u8::from(self.moving))
    }
}

/// A note is known by its pitch: two notes of one pitch are one voice
/// (`docs/design/module-data.md`, Notes). Adding 0 makes -0 the same pitch as 0.
fn id_of(pitch: f32) -> NoteId {
    NoteId(u64::from((pitch + 0.0).to_bits()))
}
