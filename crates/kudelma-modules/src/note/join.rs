//! Note Join (MT-NOTE-09): the notes of two sources on one set of voices
//! (`docs/design/note-join.md`).
//!
//! It is built as Voice Assigner is, from the two shared halves of a note
//! source: one reader for each side, and one writer that holds the allocator.
//! A note is known by its side and its input voice, so the same pitch from
//! both sides is two notes.

use super::stream::{NoteEdges, NotePorts, NoteReader, NoteValues, NoteWriter};
use crate::voice::{OLDEST, VOICE_OUTPUTS, allocator_mode_of_three, assign_port, mode_param_of_three, voices_param};
use kudelma_core::{
    Module, ModuleDescriptor, ModuleRole, Panel, PortDefault, PortIo, PortRange, PortSpec, ProcessContext, SignalType,
    Widget, input_index, output_index, param_index,
};
use kudelma_dsp::voice::{MAX_VOICES, Note, NoteId};

/// How many sources the module joins. A second Note Join adds a third.
const SIDES: usize = 2;

/// A side's pitch input.
const fn pitch_in(name: &'static str, label: &'static str, description: &'static str) -> PortSpec {
    assign_port(name, label, description, SignalType::Pitch, 0.0, PortRange::Signal)
}

/// A side's gate input.
const fn gate_in(name: &'static str, label: &'static str, description: &'static str) -> PortSpec {
    assign_port(name, label, description, SignalType::Gate, 0.0, PortRange::Signal)
}

/// A side's velocity input. Without a cable its notes play at full velocity.
const fn velocity_in(name: &'static str, label: &'static str, description: &'static str) -> PortSpec {
    assign_port(
        name,
        label,
        description,
        SignalType::Modulation,
        1.0,
        PortRange::Span(0.0, 1.0),
    )
}

/// `core.note.join` (MT-NOTE-09): the notes of two sources on one set of
/// voices.
pub static JOIN: ModuleDescriptor = ModuleDescriptor {
    id: "core.note.join",
    version: 1,
    name: "Note Join",
    category: "Note",
    family: kudelma_core::Family::NotesAndPitch,
    description: "Puts the notes of two sources on one set of voices.",
    inputs: &[
        pitch_in(
            "pitch1",
            "Pitch 1",
            "The pitch of each note of the first source. 0 is middle C.",
        ),
        gate_in("gate1", "Gate 1", "Each rising edge starts a note of the first source."),
        velocity_in(
            "velocity1",
            "Velocity 1",
            "The velocity of each note of the first source, from 0 to 1.",
        ),
        pitch_in(
            "pitch2",
            "Pitch 2",
            "The pitch of each note of the second source. 0 is middle C.",
        ),
        gate_in(
            "gate2",
            "Gate 2",
            "Each rising edge starts a note of the second source.",
        ),
        velocity_in(
            "velocity2",
            "Velocity 2",
            "The velocity of each note of the second source, from 0 to 1.",
        ),
    ],
    outputs: &[VOICE_OUTPUTS[0], VOICE_OUTPUTS[1], VOICE_OUTPUTS[2]],
    params: &[voices_param(8.0), mode_param_of_three(OLDEST)],
    role: ModuleRole::Dsp(|_| Box::new(Join::default())),
    // Mode is in the inspector: it is set once per patch, and only one voice
    // uses it (note-join.md, The module).
    panel: Panel::new(5, 3, &[Widget::number(1, 0, "voices").wide(3)]),
    displays: &[],
    data: &[],
    roles: &[],
};

/// Note Join's state, all fixed-size (hard rule 1): one reader for each side,
/// and the voices they share.
#[derive(Clone)]
struct Join {
    readers: [NoteReader; SIDES],
    writer: NoteWriter,
    mode: usize,
}

impl Default for Join {
    fn default() -> Self {
        Self {
            readers: Self::DEFAULTS.map(NoteReader::new),
            writer: NoteWriter::default(),
            mode: JOIN.params[Self::MODE].default as usize,
        }
    }
}

impl Join {
    /// Each side's note inputs. The module carries no pressure or timbre
    /// (note-join.md, Out of scope).
    const NOTE_INPUTS: [NotePorts; SIDES] = [
        NotePorts {
            pitch: input_index!(JOIN, "pitch1"),
            gate: input_index!(JOIN, "gate1"),
            velocity: input_index!(JOIN, "velocity1"),
            pressure: None,
            timbre: None,
        },
        NotePorts {
            pitch: input_index!(JOIN, "pitch2"),
            gate: input_index!(JOIN, "gate2"),
            velocity: input_index!(JOIN, "velocity2"),
            pressure: None,
            timbre: None,
        },
    ];
    /// The note outputs.
    const NOTE_OUTPUTS: NotePorts = NotePorts {
        pitch: output_index!(JOIN, "pitch"),
        gate: output_index!(JOIN, "gate"),
        velocity: output_index!(JOIN, "velocity"),
        pressure: None,
        timbre: None,
    };
    const MODE: usize = param_index!(JOIN, "mode");

    /// What a side's voices hold before a finite value has come in: its
    /// ports' declared defaults (ADR-0043), never literals. Pressure and
    /// timbre have no port here, so nothing reads theirs.
    const fn defaults(side: NotePorts) -> NoteValues {
        NoteValues {
            pitch: Self::port_default(side.pitch),
            velocity: Self::port_default(side.velocity),
            pressure: 0.0,
            timbre: 0.0,
        }
    }

    /// Each side's [`Self::defaults`].
    const DEFAULTS: [NoteValues; SIDES] = [
        Self::defaults(Self::NOTE_INPUTS[0]),
        Self::defaults(Self::NOTE_INPUTS[1]),
    ];

    /// An input's fixed-value default.
    #[expect(
        clippy::panic,
        reason = "every caller is a constant, so a default that is not a fixed value stops the build"
    )]
    const fn port_default(port: usize) -> f32 {
        match JOIN.inputs[port].default {
            PortDefault::Value(value) => value,
            _ => panic!("Note Join's inputs have fixed-value defaults"),
        }
    }

    /// A `mode` value as a stored choice from 0 to 2.
    fn mode_from(value: f32) -> usize {
        if value.is_nan() {
            JOIN.params[Self::MODE].default as usize
        } else {
            value.round().clamp(0.0, 2.0) as usize
        }
    }

    /// The identity of the note on input voice `voice` of side `side` (rule 2).
    fn id(side: usize, voice: usize) -> NoteId {
        NoteId((side * MAX_VOICES + voice) as u64)
    }

    /// The note on input voice `voice` of side `side`, at its latest values.
    fn note(&self, side: usize, voice: usize) -> Note {
        Note {
            id: Self::id(side, voice),
            ..self.readers[side].note(voice)
        }
    }
}

impl Module for Join {
    fn process(&mut self, _ctx: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        // Capped so a broken width rule loses a voice instead of panicking.
        let capacity = io.output_width(Self::NOTE_OUTPUTS.pitch).voices.clamp(1, MAX_VOICES);
        for (reader, ports) in self.readers.iter_mut().zip(Self::NOTE_INPUTS) {
            reader.begin(io, ports);
        }
        let mode = io.param(Self::MODE);
        for frame in 0..io.frames() {
            let mode = mode.map_or(frame, self.mode, Self::mode_from);
            self.writer
                .begin_frame(io, None, capacity, allocator_mode_of_three(mode), 1, frame);
            let mut edges = [NoteEdges::default(); SIDES];
            for (side, reader) in self.readers.iter_mut().enumerate() {
                edges[side] = reader.read(io, Self::NOTE_INPUTS[side], frame);
            }
            // The ends of both sides come before any start, so a note that
            // ends frees its voice first. Side 1 starts before side 2 (rule 3).
            for (side, edges) in edges.iter().enumerate() {
                for voice in (0..MAX_VOICES).filter(|&v| edges.falls[v]) {
                    self.writer.allocator().note_off(Self::id(side, voice));
                }
            }
            for (side, edges) in edges.iter().enumerate() {
                for voice in (0..MAX_VOICES).filter(|&v| edges.rises[v]) {
                    let note = self.note(side, voice);
                    self.writer.allocator().note_on(note);
                }
            }
            // A sounding note follows its input (rule 5). A stolen note's
            // voice is no longer held, so this changes nothing there (rule 6).
            for side in 0..SIDES {
                for voice in 0..self.readers[side].inputs() {
                    if self.readers[side].is_high(voice) {
                        let note = self.note(side, voice);
                        self.writer.allocator().update_note(note);
                    }
                }
            }
            self.writer.write(io, Self::NOTE_OUTPUTS, frame);
        }
    }

    fn set_param(&mut self, index: usize, value: f32) {
        if index == Self::MODE {
            self.mode = Self::mode_from(value);
        }
    }

    fn reset(&mut self) {
        self.writer.reset();
        for reader in &mut self.readers {
            reader.reset();
        }
    }

    fn copy_state_from(&mut self, other: &dyn Module) -> bool {
        kudelma_core::copy_state(self, other)
    }
}
