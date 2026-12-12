//! The time set's entries in the lists of `tests.rs`.

use crate::time;
use loom_core::{ParamKey, param};
/// The time set's part of [`super::NON_KNOB`].
pub(super) const NON_KNOB: &[ParamKey] = &[param!(time::DELAY, "quality"), param!(time::ALLPASS, "quality")];
