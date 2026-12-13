//! The structure set's entries in the lists of `sources/tests.rs`.

use loom_core::{OutputKey, output};
use loom_modules::structure;
/// The structure set's part of [`super::QUIET`].
pub(super) const QUIET: &[(OutputKey, &str)] = &[(
    output!(structure::INPUT, "out"),
    "at the root nothing feeds a Patch Input",
)];
