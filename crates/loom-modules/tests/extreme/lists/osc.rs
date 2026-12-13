//! The osc set's entries in the lists of `extreme.rs`.

use super::super::*;
use loom_core::input;
use loom_modules::osc;

/// The osc set's part of [`super::EXCEPTIONS`].
pub(super) const EXCEPTIONS: &[(loom_core::InputKey, &str)] = &[
    (input!(osc::PULSE, "pitch"), OWN_PHASE_PITCH),
    (input!(osc::SAW, "pitch"), OWN_PHASE_PITCH),
    (input!(osc::SINE, "pitch"), OWN_PHASE_PITCH),
    (input!(osc::TRIANGLE, "pitch"), OWN_PHASE_PITCH),
];
