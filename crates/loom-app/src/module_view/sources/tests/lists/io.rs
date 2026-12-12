//! The io set's entries in the lists of `sources/tests.rs`.

/// The io set's part of [`super::QUIET`].
pub(super) const QUIET: &[(&str, &str, &str)] = &[("loom.io.audio-in", "out", "no audio device in a test")];
