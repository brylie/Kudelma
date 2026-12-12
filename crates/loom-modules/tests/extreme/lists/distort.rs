//! The distort family's entries in the lists of `extreme.rs`.

use super::super::*;

/// The distort family's part of [`super::EXCEPTIONS`].
pub(super) const EXCEPTIONS: &[(&str, &str, &str)] = &[("loom.distort.drive", "in", DRIVE_LOW_CUT)];

/// The distort family's part of [`super::ALL_INPUT_EXCEPTIONS`].
pub(super) const ALL_INPUT_EXCEPTIONS: &[AllInputException] = &[AllInputException {
    module: "loom.distort.drive",
    inputs: Inputs::Any,
    setting: None,
    reason: DRIVE_LOW_CUT,
}];
