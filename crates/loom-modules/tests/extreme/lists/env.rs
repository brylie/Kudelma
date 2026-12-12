//! The env set's entries in the lists of `extreme.rs`.

use super::super::*;

/// The env set's part of [`super::EXCEPTIONS`].
pub(super) const EXCEPTIONS: &[(&str, &str, &str)] = &[
    ("loom.mod.envelope-follower", "in", FOLLOWER_RELEASE),
    ("loom.mod.function-generator", "in", FUNCTION_SLEW),
    (
        "loom.mod.envelope",
        "gate",
        "A huge gate is a real rising edge, so the envelope really plays.",
    ),
];

/// The env set's part of [`super::FINITE_ONLY`].
pub(super) const FINITE_ONLY: &[(&str, &str, &str)] = &[(
    "loom.mod.slope",
    "in",
    "A step that overflows is a real slope, held at the largest finite value (ADR-0037). It decays through Smoothing, which takes about 85 time constants from f32::MAX, longer than the recovery window. `env::slope_tests::an_overflowing_slope_comes_back` checks that it does.",
)];

/// The env set's part of [`super::ALL_INPUT_EXCEPTIONS`].
pub(super) const ALL_INPUT_EXCEPTIONS: &[AllInputException] = &[
    AllInputException {
        module: "loom.mod.envelope-follower",
        inputs: Inputs::Any,
        setting: None,
        reason: FOLLOWER_RELEASE,
    },
    AllInputException {
        module: "loom.mod.function-generator",
        inputs: Inputs::Default,
        setting: Some(("after", 1.0)),
        reason: "In Hold, the huge trigger's rise rightly holds at 1 until the next trigger, which default inputs never send.",
    },
    AllInputException {
        module: "loom.mod.function-generator",
        inputs: Inputs::Default,
        setting: Some(("loop", 1.0)),
        reason: "With Loop on, a huge trigger starts a rise at another time than the clean render's loop, so the cycle comes back at another point. Each cycle still runs between the input and 1.",
    },
    AllInputException {
        module: "loom.mod.function-generator",
        inputs: Inputs::Default,
        setting: Some(("time_mode", 1.0)),
        reason: "In Notes the fall takes a 1/4 note, 0.5 s at 120 BPM, longer than the settling time, after the huge trigger's rise.",
    },
    AllInputException {
        module: "loom.mod.envelope",
        inputs: Inputs::Any,
        setting: Some(("mode", 0.0)),
        reason: "In ADSR mode, a huge gate is a real rising edge, so the envelope really plays.",
    },
    AllInputException {
        module: "loom.mod.envelope",
        inputs: Inputs::Default,
        setting: Some(("mode", 2.0)),
        reason: "In AR mode, as in ADSR, a huge gate is a real rising edge, so the envelope really plays; a busy gate releases it again.",
    },
];
