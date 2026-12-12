//! The phase family's entries in the lists of `sources/tests.rs`.

/// The phase family's part of [`super::QUIET`].
pub(super) const QUIET: &[(&str, &str, &str)] = &[
    (
        "loom.phase.span",
        "bar_number",
        "the run stays in the first bar of the span",
    ),
    ("loom.phase.span", "trigger", "a span of 4 bars outlasts the run"),
    ("loom.phase.split", "phase5", "the cycle has four parts"),
    ("loom.phase.split", "phase6", "the cycle has four parts"),
    ("loom.phase.split", "phase7", "the cycle has four parts"),
    ("loom.phase.split", "phase8", "the cycle has four parts"),
];
