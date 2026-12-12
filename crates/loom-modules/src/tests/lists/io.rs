//! The io set's entries in the lists of `tests.rs`.

/// The io set's part of [`super::NON_KNOB`].
pub(super) const NON_KNOB: &[(&str, &str)] = &[("loom.io.audio-in", "pair"), ("loom.io.audio-in", "mute")];

/// The io set's part of [`super::TRIMS_IN_DB`].
pub(super) const TRIMS_IN_DB: &[(&str, &str)] = &[("loom.io.audio-in", "gain")];

/// The io set's part of [`super::SWITCHES`].
pub(super) const SWITCHES: &[(&str, &str)] = &[("loom.io.audio-in", "mute")];
