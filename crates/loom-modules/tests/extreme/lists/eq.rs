//! The eq family's entries in the lists of `extreme.rs`.

use super::super::*;

/// The eq family's part of [`super::ALL_INPUT_EXCEPTIONS`].
pub(super) const ALL_INPUT_EXCEPTIONS: &[AllInputException] = &[AllInputException {
    module: "loom.filter.eq",
    inputs: Inputs::Any,
    setting: Some(("low_slope", 2.0)),
    reason: "A 300 dB peak rings down through the 24 dB low cut. At the 40 Hz default its slowest pole falls 96 per second, too slow for the settling time.",
}];
