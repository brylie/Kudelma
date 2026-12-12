//! The phys family's entries in the lists of `extreme.rs`.

use super::super::*;

/// The phys family's part of [`super::EXCEPTIONS`].
pub(super) const EXCEPTIONS: &[(&str, &str, &str)] = &[
    ("loom.phys.brownian", "reset", RESTARTS),
    ("loom.phys.bounce", "drop", BOUNCE_DROPS),
];

/// The phys family's part of [`super::ALL_INPUT_EXCEPTIONS`].
pub(super) const ALL_INPUT_EXCEPTIONS: &[AllInputException] = &[
    AllInputException {
        module: "loom.phys.brownian",
        inputs: Inputs::Any,
        setting: None,
        reason: RESTARTS,
    },
    AllInputException {
        module: "loom.phys.bounce",
        inputs: Inputs::Any,
        setting: None,
        reason: BOUNCE_DROPS,
    },
];
