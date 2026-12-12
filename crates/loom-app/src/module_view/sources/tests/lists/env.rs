//! The env family's entries in the lists of `sources/tests.rs`.

/// The env family's part of [`super::QUIET`].
pub(super) const QUIET: &[(&str, &str, &str)] = &[(
    "loom.mod.function-generator",
    "end",
    "the clock triggers again before the 0.2 s fall ends",
)];

/// The env family's part of [`super::STEADY`].
pub(super) const STEADY: &[(&str, &str, &str)] = &[(
    "loom.mod.envelope-follower",
    "gate",
    "the driven noise stays above the -30 dB threshold",
)];
