//! The fx family's entries in the lists of `extreme.rs`.

use super::super::*;

/// The fx family's part of [`super::EXCEPTIONS`].
pub(super) const EXCEPTIONS: &[(&str, &str, &str)] = &[
    ("loom.fx.delay", "in", DELAY_HOLDS),
    ("loom.fx.reverb", "in", REVERB_HOLDS),
];

/// The fx family's part of [`super::ALL_INPUT_EXCEPTIONS`].
pub(super) const ALL_INPUT_EXCEPTIONS: &[AllInputException] = &[
    AllInputException {
        module: "loom.fx.delay",
        inputs: Inputs::Any,
        setting: None,
        reason: DELAY_HOLDS,
    },
    AllInputException {
        module: "loom.fx.reverb",
        inputs: Inputs::Busy,
        setting: None,
        reason: REVERB_HOLDS,
    },
    AllInputException {
        module: "loom.fx.reverb",
        inputs: Inputs::Default,
        setting: Some(("mode", 4.0)),
        reason: "In Spring, the huge input writes each loop's soft limit, and the loops rightly ring with it for the default 2.8 s decay, past the end of the check. Each side has one output, with no lines whose signs could cancel. At the shortest decay, 0.1 s, the run recovers: `spring_recovers_at_its_shortest_decay`.",
    },
    AllInputException {
        module: "loom.fx.reverb",
        inputs: Inputs::Default,
        setting: Some(("mode", 3.0)),
        reason: "In Cloud, the long input all-passes ring with the held value, so for about 0.3 s after the hold the lines hold the limit with differing signs, and the late output does not cancel. With those all-passes at gain 0, the run recovers. In Room, Hall, and Plate the lines reach the same value within the settling time, and the late output's signs cancel it.",
    },
];
