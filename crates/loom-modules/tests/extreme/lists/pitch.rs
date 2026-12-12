//! The pitch family's entries in the lists of `extreme.rs`.

use super::super::*;

/// The pitch family's part of [`super::ALL_INPUT_EXCEPTIONS`].
pub(super) const ALL_INPUT_EXCEPTIONS: &[AllInputException] = &[
    // On default inputs it only has to stay finite (`HOLDS_UNTIL_NEXT_TRIGGER`).
    AllInputException {
        module: "loom.pitch.quantise",
        inputs: Inputs::Busy,
        setting: Some(("mode", 1.0)),
        reason: "In On trigger mode, a huge trigger captures the huge input as a note, and holds it until the next trigger (sample and hold).",
    },
];

/// The pitch family's part of [`super::HOLDS_UNTIL_NEXT_TRIGGER`].
pub(super) const HOLDS_UNTIL_NEXT_TRIGGER: &[(&str, Option<(&str, f32)>)] =
    &[("loom.pitch.quantise", Some(("mode", 1.0)))];
