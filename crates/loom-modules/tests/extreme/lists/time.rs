//! The time set's entries in the lists of `extreme.rs`.

use super::super::*;

/// The time set's part of [`super::EXCEPTIONS`].
pub(super) const EXCEPTIONS: &[(&str, &str, &str)] = &[(
    "loom.filter.all-pass",
    "in",
    "A 300 dB peak recirculates in the line, and takes longer than the settling time to ring down.",
)];

/// The time set's part of [`super::ALL_INPUT_EXCEPTIONS`].
pub(super) const ALL_INPUT_EXCEPTIONS: &[AllInputException] = &[
    // Whole: it has no choice parameter, and all four of its runs fail.
    AllInputException {
        module: "loom.filter.all-pass",
        inputs: Inputs::Any,
        setting: None,
        reason: "A 300 dB peak recirculates in the line, and takes longer than the settling time to ring down.",
    },
];
