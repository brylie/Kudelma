//! The gate set's entries in the module view's lists.

use loom_core::{OutputKey, output};
use loom_modules::gate;

/// The gate set's part of [`super::QUIET`].
pub(super) const QUIET: &[(OutputKey, &str)] = &[
    (
        output!(gate::MARKOV, "pitch"),
        "Learn is off, so it learns nothing and stays silent",
    ),
    (
        output!(gate::MARKOV, "gate"),
        "Learn is off, so it learns nothing and stays silent",
    ),
    (
        output!(gate::MARKOV, "trigger"),
        "Learn is off, so it learns nothing and stays silent",
    ),
];
