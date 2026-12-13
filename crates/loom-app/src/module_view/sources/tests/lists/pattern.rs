//! The pattern set's entries in the lists of `sources/tests.rs`.

use loom_core::{OutputKey, output};
use loom_modules::pattern;

/// The pattern set's part of [`super::QUIET`].
pub(super) const QUIET: &[(OutputKey, &str)] = &[
    (
        output!(pattern::ESCAPE_TIME, "count"),
        "the first orbit, 64 steps at 20 a second, outlasts the run",
    ),
    (
        output!(pattern::ESCAPE_TIME, "escape"),
        "the default centre lies inside the set, so the first orbit never escapes",
    ),
    (
        output!(pattern::ESCAPE_TIME, "orbit_y"),
        "the first orbit starts on the real axis, where Y stays 0",
    ),
];
