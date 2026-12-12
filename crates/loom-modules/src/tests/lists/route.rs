//! The route set's entries in the lists of `tests.rs`.

use crate::route;
use loom_core::{ParamKey, param};
/// The route set's part of [`super::INSPECTOR_ONLY`].
pub(super) const INSPECTOR_ONLY: &[ParamKey] = &[param!(route::SELECTOR, "seed"), param!(route::SELECTOR, "repeats")];

/// The route set's part of [`super::NON_KNOB`].
pub(super) const NON_KNOB: &[ParamKey] = &[param!(route::SELECTOR, "mode")];

/// The route set's part of [`super::TIMES_FROM_0`].
pub(super) const TIMES_FROM_0: &[ParamKey] = &[param!(route::SELECTOR, "fade")];

/// The route set's part of [`super::STREAMS`].
#[rustfmt::skip]
pub(super) const STREAMS: &[&crate::rand::Streams] = &[
    &route::SELECTOR_STREAMS,
];
