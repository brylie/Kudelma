//! The phase family's entries in the lists of `extreme.rs`.

use super::super::*;

/// The phase family's part of [`super::EXCEPTIONS`].
pub(super) const EXCEPTIONS: &[(&str, &str, &str)] = &[("loom.phase.coupled", "reset", RESTARTS)];

/// The phase family's part of [`super::ALL_INPUT_EXCEPTIONS`].
pub(super) const ALL_INPUT_EXCEPTIONS: &[AllInputException] = &[AllInputException {
    module: "loom.phase.coupled",
    inputs: Inputs::Any,
    setting: None,
    reason: RESTARTS,
}];
