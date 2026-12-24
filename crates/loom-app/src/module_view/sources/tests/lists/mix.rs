//! The mix set's entries in the lists of `sources/tests.rs`.

use loom_core::{OutputKey, output};
use loom_modules::mix;

/// The mix set's part of [`super::QUIET`].
pub(super) const QUIET: &[(OutputKey, &str)] =
    &[(output!(mix::MID_SIDE_SPLIT, "side"), "a mono cable has no side part")];
