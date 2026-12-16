//! The acoustic set's entries in the lists of `extreme.rs`.

use super::super::*;
use loom_core::{input, param};
use loom_modules::acoustic;

/// Why a huge gate leaves a struck bar ringing.
const STRIKE_RINGS: &str = "A huge gate is a real rising edge, so it really strikes, with the pitch and the velocity \
                            read at that moment, and the bar rings on for seconds, as a real one does.";

/// Why a huge pitch or velocity changes a struck bar past its own note.
const STRIKE_KEEPS: &str = "A strike reads the pitch and the velocity. A huge one is held to the highest note or a full \
                            blow, so that note really sounds, and the bar rings on into the notes after it.";

/// The acoustic set's part of [`super::EXCEPTIONS`].
pub(super) const EXCEPTIONS: &[(loom_core::InputKey, &str)] = &[
    (input!(acoustic::BARS_AND_BELLS, "gate"), STRIKE_RINGS),
    (input!(acoustic::BARS_AND_BELLS, "pitch"), STRIKE_KEEPS),
    (input!(acoustic::BARS_AND_BELLS, "velocity"), STRIKE_KEEPS),
];

/// The acoustic set's part of [`super::ALL_INPUT_EXCEPTIONS`].
pub(super) const ALL_INPUT_EXCEPTIONS: &[AllInputException] = &[
    AllInputException {
        module: acoustic::BARS_AND_BELLS.id,
        inputs: Inputs::Any,
        setting: Some((param!(acoustic::BARS_AND_BELLS, "let_ring"), 1.0)),
        reason: STRIKE_RINGS,
    },
    AllInputException {
        module: acoustic::BARS_AND_BELLS.id,
        inputs: Inputs::Busy,
        setting: Some((param!(acoustic::BARS_AND_BELLS, "let_ring"), 0.0)),
        reason: STRIKE_KEEPS,
    },
];
