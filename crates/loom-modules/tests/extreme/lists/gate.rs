//! The gate set's entries in the lists of `extreme.rs`.

use super::super::*;
use loom_core::param;
use loom_modules::gate;

/// The gate set's part of [`super::ALL_INPUT_EXCEPTIONS`].
pub(super) const ALL_INPUT_EXCEPTIONS: &[AllInputException] = &[
    AllInputException {
        module: gate::REPEATER.id,
        inputs: Inputs::Any,
        setting: Some((param!(gate::REPEATER, "mode"), 1.0)),
        reason: "In Burst mode, a huge gate is a real rising edge, and a burst fires its Count of repeats whatever the input does after it, so it plays on past the hold. On busy inputs the gate is high when the hold ends, so no new edge restarts the burst on the clean render's frame.",
    },
    AllInputException {
        module: gate::MARKOV.id,
        inputs: Inputs::Busy,
        setting: Some((param!(gate::MARKOV, "learn"), 1.0)),
        reason: "With Learn on and a busy line on Pitch and Played, a huge gate on Played is a real rising edge. The huge pitch it reads is not learned, so the busy line's note at that edge is missed, so what it learned differs from the clean render for good: it is memory, as a note source keeps a note read at a rise. Its pitch stays within 10 octaves of middle C.",
    },
];
