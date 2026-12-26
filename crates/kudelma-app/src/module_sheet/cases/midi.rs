//! The cases of the modules a MIDI keyboard plays, and of Voice Assigner,
//! whose face is MIDI Note's (module-faces.md, Note names in the voice
//! cells, The followed value).

use super::Case;
use super::Set::{Choice, Number};
use kudelma_core::MidiEvent;

/// One message a case plays, on MIDI channel 1.
#[derive(Debug, Clone, Copy)]
pub(in crate::module_sheet) enum Message {
    /// A key goes down.
    On(u8),
    /// A key comes up.
    Off(u8),
    /// A controller, by its number, moves to a value.
    Control(u8, u8),
    /// The pitch bend moves, from -8192 to 8191.
    Bend(i16),
}

impl Message {
    /// The message as the engine takes it.
    pub(in crate::module_sheet) fn event(self) -> MidiEvent {
        match self {
            Self::On(key) => MidiEvent::note_on(0, 0, key, 100),
            Self::Off(key) => MidiEvent::note_off(0, 0, key),
            Self::Control(number, value) => MidiEvent::control_change(0, 0, number, value),
            Self::Bend(value) => MidiEvent::pitch_bend(0, 0, value),
        }
    }
}

use Message::{Bend, Control, Off, On};

/// The messages of a case: those before its run, and those before a short
/// second run, so a note that starts in it shows as new.
pub(in crate::module_sheet) type Played = [&'static [Message]; 2];

/// The sustain pedal's controller number.
const PEDAL: u8 = 64;

/// MIDI Note's cells: one voice, a chord with a note the pedal keeps and
/// one let go, a black key and low notes, and all 16 voices with the names
/// in the hover text.
pub(super) const MIDI_NOTE: &[Case] = &[
    Case::of("One voice, C4 held", &[]).sent([&[On(60)], &[]]),
    Case::of("One voice, D#4 just pressed over C4", &[]).sent([&[On(60)], &[On(63)]]),
    Case::of(
        "8 voices: E4's key is up and the pedal keeps it, A4 let go, C5 just pressed",
        &[("voices", Number(8.0)), ("mode", Choice("Oldest"))],
    )
    .sent([
        &[On(69), On(60), On(64), On(67), Off(69), Control(PEDAL, 127), Off(64)],
        &[On(72)],
    ]),
    Case::of(
        "4 voices, C#−1, G9, F#4, and G#4: the longest names",
        &[("voices", Number(4.0)), ("mode", Choice("Oldest"))],
    )
    .sent([&[On(1), On(127), On(66), On(68)], &[]]),
    Case::of("16 voices, 5 held, with the hover text", SIXTEEN)
        .sent([&[On(48), On(55), On(60), On(64), On(67), On(70), Off(55)], &[]])
        .face_hovered(),
    Case::of("16 voices, none held, with the hover text", SIXTEEN)
        .sent([&[On(48), Off(48)], &[]])
        .face_hovered(),
];

/// All the voices there can be.
const SIXTEEN: &[(&str, super::Set)] = &[("voices", Number(16.0)), ("mode", Choice("Oldest"))];

/// Voice Assigner's cells: one note on four voices, a chord, and a chord on
/// twelve voices.
pub(super) const VOICE_ASSIGNER: &[Case] = &[
    Case::of(
        "8 voices, 4 in unison",
        &[
            ("voices", Number(8.0)),
            ("mode", Choice("Oldest")),
            ("unison", Number(4.0)),
        ],
    )
    .holding("gate", 1.0)
    .played(),
    Case::of(
        "4 voices, a held chord",
        &[("voices", Number(4.0)), ("mode", Choice("Oldest"))],
    )
    .chorded("Major")
    .played(),
];

/// MIDI Controller's track: before any message, at rest, on the way to a
/// new value, and the pitch bend below 0.
pub(super) const MIDI_CONTROLLER: &[Case] = &[
    Case::of("No message yet", &[]).sent([&[], &[]]),
    Case::of("CC 1 at 100", &[]).sent([&[Control(1, 100)], &[]]),
    Case::of("Smoothing 500 ms: Out on its way up", &[("smoothing", Number(0.5))])
        .sent([&[Control(1, 20)], &[Control(1, 110)]]),
    Case::of("Smoothing 500 ms: Out on its way down", &[("smoothing", Number(0.5))])
        .sent([&[Control(1, 127)], &[Control(1, 30)]]),
    Case::of("Pitch bend, below 0", &[("source", Choice("Pitch bend"))]).sent([&[Bend(-5000)], &[]]),
];
