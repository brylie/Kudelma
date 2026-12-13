//! The gate set's entries in the lists of `scene/tests/`.

use loom_core::{ParamKey, param};
use loom_modules::gate;
/// The gate set's part of [`super::VALUES_CUT`].
pub(super) const VALUES_CUT: &[ParamKey] = &[
    param!(gate::REPEATER, "note"),
    param!(gate::SHAPER, "delay_note"),
    param!(gate::SHAPER, "note"),
];
