//! The rand set's entries in the lists of `sources/tests.rs`.

/// The rand set's part of [`super::QUIET`].
pub(super) const QUIET: &[(&str, &str, &str)] = &[(
    "loom.gate.chance",
    "b1",
    "at seed 1, every trigger lane 1 gets in the 1.1 s run goes to A1; B1 takes a later one in a view that keeps playing",
)];
