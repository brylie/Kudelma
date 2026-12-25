//! The lfo set's entries in the lists of `tests.rs`.

use crate::lfo;
use kudelma_core::{ParamKey, param};
/// The lfo set's part of [`super::NON_KNOB`].
pub(super) const NON_KNOB: &[ParamKey] = &[
    param!(lfo::LFO, "rate_mode"),
    param!(lfo::LFO, "note"),
    param!(lfo::LFO, "shape"),
];
