//! The gate set's entries in the lists of `extreme.rs`.

use super::super::*;
use loom_core::param;
use loom_modules::gate;

/// The gate set's part of [`super::ALL_INPUT_EXCEPTIONS`].
pub(super) const ALL_INPUT_EXCEPTIONS: &[AllInputException] = &[AllInputException {
    module: gate::REPEATER.id,
    inputs: Inputs::Any,
    setting: Some((param!(gate::REPEATER, "mode"), 1.0)),
    reason: "In Burst mode, a huge gate is a real rising edge, and a burst fires its Count of repeats whatever the input does after it, so it plays on past the hold. On busy inputs the gate is high when the hold ends, so no new edge restarts the burst on the clean render's frame.",
}];
