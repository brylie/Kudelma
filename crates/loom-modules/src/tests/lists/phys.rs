//! The phys family's entries in the lists of `tests.rs`.

/// The phys family's part of [`super::INSPECTOR_ONLY`].
pub(super) const INSPECTOR_ONLY: &[(&str, &str)] = &[("loom.phys.brownian", "seed")];

/// The phys family's part of [`super::MULTIPLES`].
pub(super) const MULTIPLES: &[(&str, &str)] = &[("loom.phys.brownian", "speed")];
