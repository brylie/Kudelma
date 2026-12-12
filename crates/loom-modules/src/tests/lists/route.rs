//! The route family's entries in the lists of `tests.rs`.

/// The route family's part of [`super::INSPECTOR_ONLY`].
pub(super) const INSPECTOR_ONLY: &[(&str, &str)] =
    &[("loom.route.selector", "seed"), ("loom.route.selector", "repeats")];

/// The route family's part of [`super::NON_KNOB`].
pub(super) const NON_KNOB: &[(&str, &str)] = &[("loom.route.selector", "mode")];

/// The route family's part of [`super::TIMES_FROM_0`].
pub(super) const TIMES_FROM_0: &[(&str, &str)] = &[("loom.route.selector", "fade")];
