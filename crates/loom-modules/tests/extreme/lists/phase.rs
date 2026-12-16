//! The phase set's entries in the lists of `extreme.rs`.

use super::super::*;
use loom_core::input;
use loom_modules::phase;

/// The phase set's part of [`super::EXCEPTIONS`].
pub(super) const EXCEPTIONS: &[(loom_core::InputKey, &str)] = &[(input!(phase::COUPLED, "reset"), RESTARTS)];

/// The phase set's part of [`super::ALL_INPUT_EXCEPTIONS`].
pub(super) const ALL_INPUT_EXCEPTIONS: &[AllInputException] = &[AllInputException {
    module: phase::COUPLED.id,
    inputs: Inputs::Any,
    settings: &[],
    reason: RESTARTS,
}];
