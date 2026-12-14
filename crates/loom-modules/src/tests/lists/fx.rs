//! The fx set's entries in the lists of `tests.rs`.

use super::AnyKey;
use crate::fx;
use loom_core::{ParamKey, display, param};
/// The fx set's part of [`super::NON_KNOB`].
pub(super) const NON_KNOB: &[ParamKey] = &[
    param!(fx::buffer_repeat::BUFFER_REPEAT, "time_mode"),
    param!(fx::buffer_repeat::BUFFER_REPEAT, "note"),
    param!(fx::buffer_repeat::BUFFER_REPEAT, "reverse"),
    param!(fx::delay::DELAY, "mode"),
    param!(fx::delay::DELAY, "time_mode"),
    param!(fx::delay::DELAY, "note"),
    param!(fx::delay::DELAY, "change"),
    param!(fx::delay::DELAY, "interval"),
    param!(fx::reverb::REVERB, "mode"),
    param!(fx::reverb::REVERB, "interval"),
    param!(fx::phaser::PHASER, "stages"),
    param!(fx::phaser::PHASER, "rate_mode"),
    param!(fx::phaser::PHASER, "note"),
];

/// The fx set's part of [`super::TIMES_FROM_0`].
pub(super) const TIMES_FROM_0: &[ParamKey] = &[param!(fx::reverb::REVERB, "pre_delay")];

/// The fx set's part of [`super::KEYS_NOT_FROM_LABELS`].
pub(super) const KEYS_NOT_FROM_LABELS: &[AnyKey] = &[
    // The echo time now, a display; its label is what a player calls it.
    AnyKey::Display(display!(fx::delay::DELAY, "time_now")),
];
