//! The phys set's entries in the lists of `tests.rs`.

/// The phys set's part of [`super::INSPECTOR_ONLY`].
pub(super) const INSPECTOR_ONLY: &[(&str, &str)] = &[("loom.phys.brownian", "seed")];

/// The phys set's part of [`super::MULTIPLES`].
pub(super) const MULTIPLES: &[(&str, &str)] = &[("loom.phys.brownian", "speed")];
