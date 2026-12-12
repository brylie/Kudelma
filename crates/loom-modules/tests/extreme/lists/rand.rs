//! The rand family's entries in the lists of `extreme.rs`.

use super::super::*;

/// The rand family's part of [`super::EXCEPTIONS`].
pub(super) const EXCEPTIONS: &[(&str, &str, &str)] = &[
    (
        "loom.mod.random",
        "trigger",
        "A huge trigger is a real rising edge, so it takes a value from the stream early.",
    ),
    ("loom.mod.fractal-noise", "reset", RESTARTS),
    (
        "loom.mod.sample-hold",
        "in",
        "A trigger during the huge value captures it, and holds it until the next trigger.",
    ),
    (
        "loom.mod.sample-hold",
        "trigger",
        "A huge trigger is a real rising edge, so it takes a value at another moment.",
    ),
];

/// The rand family's part of [`super::ALL_INPUT_EXCEPTIONS`].
pub(super) const ALL_INPUT_EXCEPTIONS: &[AllInputException] = &[
    AllInputException {
        module: "loom.mod.random",
        inputs: Inputs::Default,
        setting: None,
        reason: "A huge trigger is a real rising edge, so it takes a value from the stream early. Busy inputs recover only because the trigger and the reset get the same wave.",
    },
    // On default inputs it only has to stay finite (`HOLDS_UNTIL_NEXT_TRIGGER`).
    AllInputException {
        module: "loom.mod.sample-hold",
        inputs: Inputs::Busy,
        setting: Some(("mode", 0.0)),
        reason: "In Sample mode, a huge trigger captures the huge input, and holds it until the next trigger.",
    },
    AllInputException {
        module: "loom.mod.fractal-noise",
        inputs: Inputs::Any,
        setting: None,
        reason: RESTARTS,
    },
];

/// The rand family's part of [`super::HOLDS_UNTIL_NEXT_TRIGGER`].
pub(super) const HOLDS_UNTIL_NEXT_TRIGGER: &[(&str, Option<(&str, f32)>)] = &[("loom.mod.sample-hold", None)];
