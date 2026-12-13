//! The gate set's entries in the lists of `tests.rs`.

use crate::gate;
use loom_core::{ParamKey, param};
/// The gate set's part of [`super::NON_KNOB`].
pub(super) const NON_KNOB: &[ParamKey] = &[
    param!(gate::EUCLID, "source"),
    param!(gate::SHAPER, "length_mode"),
    param!(gate::SHAPER, "delay_mode"),
    param!(gate::SHAPER, "retrigger"),
    param!(gate::REPEATER, "mode"),
    param!(gate::REPEATER, "time_mode"),
];

/// The gate set's part of [`super::TIMES_FROM_0`].
pub(super) const TIMES_FROM_0: &[ParamKey] = &[param!(gate::SHAPER, "delay")];
