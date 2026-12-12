//! The clock family's entries in the lists of `extreme.rs`.

use super::super::*;

/// The clock family's part of [`super::EXCEPTIONS`].
pub(super) const EXCEPTIONS: &[(&str, &str, &str)] = &[
    ("loom.clock.quantise", "trigger", QUANTISE_ORDER),
    ("loom.clock.quantise", "reset", QUANTISE_ORDER),
];
