//! The clock family's entries in the lists of `sources/tests.rs`.

/// The clock family's part of [`super::STEADY`].
pub(super) const STEADY: &[(&str, &str, &str)] = &[(
    "loom.clock.quantise",
    "gate",
    "a rise comes in every grid step, so the gate holds high",
)];
