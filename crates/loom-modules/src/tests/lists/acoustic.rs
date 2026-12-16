//! The acoustic set's entries in the lists of `tests.rs`.

use crate::acoustic;
use loom_core::{ParamKey, param};

/// The acoustic set's part of [`super::MULTIPLES`]: how long it rings beside
/// the real one is a ratio.
pub(super) const MULTIPLES: &[ParamKey] = &[param!(acoustic::BARS_AND_BELLS, "ring")];

/// The acoustic set's part of [`super::NON_KNOB`].
pub(super) const NON_KNOB: &[ParamKey] = &[
    param!(acoustic::BARS_AND_BELLS, "instrument"),
    param!(acoustic::BARS_AND_BELLS, "let_ring"),
];
