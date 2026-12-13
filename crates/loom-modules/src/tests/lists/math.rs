//! The math set's entries in the lists of `tests.rs`.

use crate::math;
use loom_core::{ParamKey, param};
/// The math set's part of [`super::NON_KNOB`].
pub(super) const NON_KNOB: &[ParamKey] = &[param!(math::FUNCTION, "function")];
