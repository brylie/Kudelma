//! The math set's entries in the lists of `sources/tests.rs`.

use loom_core::{OutputKey, output};
use loom_modules::math;
/// The math set's part of [`super::QUIET`].
pub(super) const QUIET: &[(OutputKey, &str)] = &[
    (output!(math::CONSTANT, "out"), "a constant, 0 as it comes"),
    (
        output!(math::PITCH_CONSTANT, "out"),
        "a constant, middle C (0) as it comes",
    ),
];
