//! The dynamics set's entries in the lists of `extreme.rs`.

use super::super::*;
use loom_core::{input, param};
use loom_modules::dynamics;

/// The dynamics set's part of [`super::EXCEPTIONS`].
pub(super) const EXCEPTIONS: &[(loom_core::InputKey, &str)] = &[
    (
        input!(dynamics::DYNAMICS, "in"),
        "A huge input is a real peak, read at the detector's +24 dB ceiling. Its release from there takes longer than the settling time.",
    ),
    (
        input!(dynamics::DYNAMICS, "sidechain"),
        "A huge key is a real peak, read at the detector's +24 dB ceiling. Its release from there takes longer than the settling time.",
    ),
];

/// The dynamics set's part of [`super::ALL_INPUT_EXCEPTIONS`].
pub(super) const ALL_INPUT_EXCEPTIONS: &[AllInputException] = &[
    AllInputException {
        module: dynamics::DYNAMICS.id,
        inputs: Inputs::Default,
        setting: None,
        reason: DYNAMICS_RELEASE,
    },
    // Expand, Gate, and Duck recover in time on busy inputs.
    AllInputException {
        module: dynamics::DYNAMICS.id,
        inputs: Inputs::Busy,
        setting: Some((param!(dynamics::DYNAMICS, "mode"), 0.0)),
        reason: DYNAMICS_RELEASE,
    },
    AllInputException {
        module: dynamics::DYNAMICS.id,
        inputs: Inputs::Busy,
        setting: Some((param!(dynamics::DYNAMICS, "mode"), 1.0)),
        reason: DYNAMICS_RELEASE,
    },
];
