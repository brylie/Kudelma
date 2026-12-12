//! The ui set's entries in the lists of `sources/tests.rs`.

use loom_core::{OutputKey, output};
use loom_modules::ui;
/// The ui set's part of [`super::STEADY`].
pub(super) const STEADY: &[(OutputKey, &str)] = &[
    (output!(ui::BUTTON, "gate"), "on throughout"),
    (output!(ui::MACRO, "out"), "one value throughout"),
];
