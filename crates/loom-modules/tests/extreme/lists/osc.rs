//! The osc family's entries in the lists of `extreme.rs`.

use super::super::*;

/// The osc family's part of [`super::EXCEPTIONS`].
pub(super) const EXCEPTIONS: &[(&str, &str, &str)] = &[
    ("loom.osc.pulse", "pitch", OWN_PHASE_PITCH),
    ("loom.osc.saw", "pitch", OWN_PHASE_PITCH),
    ("loom.osc.sine", "pitch", OWN_PHASE_PITCH),
    ("loom.osc.triangle", "pitch", OWN_PHASE_PITCH),
];
