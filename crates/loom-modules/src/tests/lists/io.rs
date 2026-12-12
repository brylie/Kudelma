//! The io family's entries in the lists of `tests.rs`.

/// The io family's part of [`super::NON_KNOB`].
pub(super) const NON_KNOB: &[(&str, &str)] = &[("loom.io.audio-in", "pair"), ("loom.io.audio-in", "mute")];

/// The io family's part of [`super::TRIMS_IN_DB`].
pub(super) const TRIMS_IN_DB: &[(&str, &str)] = &[("loom.io.audio-in", "gain")];

/// The io family's part of [`super::SWITCHES`].
pub(super) const SWITCHES: &[(&str, &str)] = &[("loom.io.audio-in", "mute")];
