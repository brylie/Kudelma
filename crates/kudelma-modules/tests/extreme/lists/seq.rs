//! The sequencer set's entries in the lists of `extreme.rs`.

use super::super::*;
use kudelma_core::{input, param};
use kudelma_modules::seq;

/// Why a played phrase differs after a huge value: it really moved.
const PHRASE_MOVES: &str = "A huge value, or the return from one, is a real rising edge in Play or Reset and a real jump in Phase, so the phrase really starts or moves, other notes play, and a released voice holds its pitch until its next note (polyphony spec, rule 24).";

/// The sequencer set's part of [`super::EXCEPTIONS`].
pub(super) const EXCEPTIONS: &[(kudelma_core::InputKey, &str)] = &[
    (input!(seq::NOTE_CYCLE, "phase"), PHRASE_MOVES),
    (input!(seq::NOTE_CYCLE, "play"), PHRASE_MOVES),
    (input!(seq::NOTE_CYCLE, "reset"), PHRASE_MOVES),
    (input!(seq::PHRASE_SEQUENCER, "bar_phase"), PHRASE_MOVES),
    (input!(seq::PHRASE_SEQUENCER, "play"), PHRASE_MOVES),
    (input!(seq::PHRASE_SEQUENCER, "reset"), PHRASE_MOVES),
];

/// The sequencer set's part of [`super::ALL_INPUT_EXCEPTIONS`]. With one
/// voice, in Legato and Retrigger, the next note brings each back on busy
/// inputs.
pub(super) const ALL_INPUT_EXCEPTIONS: &[AllInputException] = &[
    AllInputException {
        module: seq::NOTE_CYCLE.id,
        inputs: Inputs::Any,
        settings: &[(param!(seq::NOTE_CYCLE, "mode"), 0.0)],
        reason: PHRASE_MOVES,
    },
    AllInputException {
        module: seq::PHRASE_SEQUENCER.id,
        inputs: Inputs::Playing,
        settings: &[(param!(seq::PHRASE_SEQUENCER, "mode"), 0.0)],
        reason: PHRASE_MOVES,
    },
    // On port defaults no next start comes, whatever the mode.
    AllInputException {
        module: seq::PHRASE_SEQUENCER.id,
        inputs: Inputs::DefaultPlaying,
        settings: &[],
        reason: PHRASE_MOVES,
    },
];
