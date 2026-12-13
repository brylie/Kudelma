//! The chaos set's entries in the lists of `tests.rs`.

use crate::chaos;
use loom_core::{ParamKey, param};

/// The chaos set's part of [`super::NON_KNOB`].
pub(super) const NON_KNOB: &[ParamKey] = &[param!(chaos::ATTRACTOR, "system")];
