//! The filter family's entries in the lists of `extreme.rs`.

use super::super::*;

/// The filter family's part of [`super::EXCEPTIONS`].
pub(super) const EXCEPTIONS: &[(&str, &str, &str)] = &[
    ("loom.filter.comb", "in", COMB_RINGS),
    ("loom.filter.hilbert", "in", HILBERT_RINGS),
];

/// The filter family's part of [`super::ALL_INPUT_EXCEPTIONS`].
pub(super) const ALL_INPUT_EXCEPTIONS: &[AllInputException] = &[
    AllInputException {
        module: "loom.filter.comb",
        inputs: Inputs::Default,
        setting: Some(("form", 0.0)),
        reason: COMB_RINGS,
    },
    AllInputException {
        module: "loom.filter.hilbert",
        inputs: Inputs::Any,
        setting: None,
        reason: HILBERT_RINGS,
    },
    AllInputException {
        module: "loom.filter.low-pass-gate",
        inputs: Inputs::Any,
        setting: Some(("mode", 1.0)),
        reason: "In Filter only the level stays at 1. A huge positive Open opens the filter; when every input flips to a huge negative value, and then back to the default Open 0, the filter closes to 20 Hz, where the 300 dB peak in its state rings down as about e^(-126 t), too slow for the settling time. In Both and Amplifier only the closed amplifier silences that tail.",
    },
];
