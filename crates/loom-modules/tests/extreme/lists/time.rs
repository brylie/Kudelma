//! The time set's entries in the lists of `extreme.rs`.

use super::super::*;
use loom_core::input;
use loom_modules::time;

/// The time set's part of [`super::EXCEPTIONS`].
pub(super) const EXCEPTIONS: &[(loom_core::InputKey, &str)] = &[(
    input!(time::ALLPASS, "in"),
    "A 300 dB peak recirculates in the line, and takes longer than the settling time to ring down.",
)];

/// The time set's part of [`super::ALL_INPUT_EXCEPTIONS`].
pub(super) const ALL_INPUT_EXCEPTIONS: &[AllInputException] = &[
    // Whole: it has no choice parameter, and all four of its runs fail.
    AllInputException {
        module: time::ALLPASS.id,
        inputs: Inputs::Any,
        setting: None,
        reason: "A 300 dB peak recirculates in the line, and takes longer than the settling time to ring down.",
    },
];
