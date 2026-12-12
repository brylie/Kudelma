//! The io set's entries in the lists of `sources/tests.rs`.

use loom_core::{OutputKey, output};
use loom_modules::io;
/// The io set's part of [`super::QUIET`].
pub(super) const QUIET: &[(OutputKey, &str)] = &[(output!(io::AUDIO_IN, "out"), "no audio device in a test")];
