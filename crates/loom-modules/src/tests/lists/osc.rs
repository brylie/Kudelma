//! The osc family's entries in the lists of `tests.rs`.

/// The osc family's part of [`super::INSPECTOR_ONLY`].
pub(super) const INSPECTOR_ONLY: &[(&str, &str)] = &[("loom.osc.noise", "seed")];

/// The osc family's part of [`super::NON_KNOB`].
pub(super) const NON_KNOB: &[(&str, &str)] = &[("loom.osc.noise", "colour")];
