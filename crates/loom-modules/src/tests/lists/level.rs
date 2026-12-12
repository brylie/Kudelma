//! The level family's entries in the lists of `tests.rs`.

/// The level family's part of [`super::TRIMS_IN_DB`].
pub(super) const TRIMS_IN_DB: &[(&str, &str)] = &[("loom.level.amplifier", "gain")];

/// The level family's part of [`super::NUMBERS_OF_DB`].
pub(super) const NUMBERS_OF_DB: &[(&str, &str)] = &[("loom.level.constant", "level")];
