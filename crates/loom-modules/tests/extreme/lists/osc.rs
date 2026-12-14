//! The osc set's entries in the lists of `extreme.rs`.

use super::super::*;
use loom_core::input;
use loom_modules::osc;

/// The osc set's part of [`super::EXCEPTIONS`].
pub(super) const EXCEPTIONS: &[(loom_core::InputKey, &str)] = &[
    (input!(osc::PULSE, "pitch"), OWN_PHASE_PITCH),
    (input!(osc::PULSE, "sync"), SYNC_RESTARTS),
    (input!(osc::SAW, "pitch"), OWN_PHASE_PITCH),
    (input!(osc::SAW, "sync"), SYNC_RESTARTS),
    (input!(osc::SINE, "pitch"), OWN_PHASE_PITCH),
    (input!(osc::SINE, "sync"), SYNC_RESTARTS),
    (input!(osc::TRIANGLE, "pitch"), OWN_PHASE_PITCH),
    (input!(osc::TRIANGLE, "sync"), SYNC_RESTARTS),
    (input!(osc::WAVETABLE, "pitch"), OWN_PHASE_PITCH),
];

/// Why a huge value on `sync` leaves the wave different from a clean render.
const SYNC_RESTARTS: &str =
    "A huge phase is a real jump of more than half a cycle, so the master wraps and the own phase really restarts.";
