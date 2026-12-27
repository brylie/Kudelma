//! The two bars a new Note Cycle and phrase A of a new Phrase Sequencer hold: a small tune over two long bass notes
//! (`docs/design/note-cycle.md`, The tile). It plays as soon as the module
//! reaches a synth.

use kudelma_core::Note;

/// A note `semitones` from middle C, that starts at `start` and lasts `length`
/// beats.
const fn note(semitones: f32, start: f32, length: f32, velocity: f32) -> Note {
    Note {
        pitch: semitones * 0.1 / 12.0,
        start,
        length,
        velocity,
        chance: Note::DEFAULT_CHANCE,
    }
}

/// The phrase, in the order the notes start.
pub(in crate::seq) static PHRASE: [Note; 9] = [
    // E4, over C3 for the whole bar.
    note(4.0, 0.0, 1.0, 0.85),
    note(-12.0, 0.0, 4.0, 0.75),
    // G4, A4, G4.
    note(7.0, 1.0, 0.5, 0.75),
    note(9.0, 1.5, 1.5, 0.9),
    note(7.0, 3.0, 1.0, 0.8),
    // E4, over F3.
    note(4.0, 4.0, 1.0, 0.85),
    note(-7.0, 4.0, 3.0, 0.75),
    // D4, C4.
    note(2.0, 5.0, 0.5, 0.7),
    note(0.0, 5.5, 2.5, 0.85),
];
