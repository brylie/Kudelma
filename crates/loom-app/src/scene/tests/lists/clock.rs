//! The clock set's entries in the lists of `scene/tests/`.

use loom_core::{ParamKey, param};
use loom_modules::clock;
/// The clock set's part of [`super::VALUES_CUT`].
pub(super) const VALUES_CUT: &[ParamKey] = &[param!(clock::CLOCK, "note")];
