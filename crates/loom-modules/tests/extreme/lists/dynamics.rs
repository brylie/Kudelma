//! The dynamics family's entries in the lists of `extreme.rs`.

use super::super::*;

/// The dynamics family's part of [`super::EXCEPTIONS`].
pub(super) const EXCEPTIONS: &[(&str, &str, &str)] = &[
    (
        "loom.fx.dynamics",
        "in",
        "A huge input is a real 300 dB peak. Its release takes longer than the settling time.",
    ),
    (
        "loom.fx.dynamics",
        "sidechain",
        "A huge key is a real 300 dB peak. Its release takes longer than the settling time.",
    ),
];

/// The dynamics family's part of [`super::ALL_INPUT_EXCEPTIONS`].
pub(super) const ALL_INPUT_EXCEPTIONS: &[AllInputException] = &[
    AllInputException {
        module: "loom.fx.dynamics",
        inputs: Inputs::Default,
        setting: None,
        reason: DYNAMICS_RELEASE,
    },
    // Expand, Gate, and Duck recover in time on busy inputs.
    AllInputException {
        module: "loom.fx.dynamics",
        inputs: Inputs::Busy,
        setting: Some(("mode", 0.0)),
        reason: DYNAMICS_RELEASE,
    },
    AllInputException {
        module: "loom.fx.dynamics",
        inputs: Inputs::Busy,
        setting: Some(("mode", 1.0)),
        reason: DYNAMICS_RELEASE,
    },
];
