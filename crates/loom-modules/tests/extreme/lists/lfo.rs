//! The lfo family's entries in the lists of `extreme.rs`.

/// The lfo family's part of [`super::EXCEPTIONS`].
pub(super) const EXCEPTIONS: &[(&str, &str, &str)] = &[(
    "loom.mod.lfo",
    "reset",
    "A huge gate is a real rising edge, so the free wave really restarts from phase 0.",
)];
