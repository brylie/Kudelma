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
    (input!(osc::SWEEP, "trigger"), SWEEP_RESTARTS),
    (input!(osc::SWEEP, "phase"), SWEEP_MOVES),
];

/// The osc set's part of [`super::ALL_INPUT_EXCEPTIONS`].
pub(super) const ALL_INPUT_EXCEPTIONS: &[AllInputException] = &[AllInputException {
    module: osc::SWEEP.id,
    inputs: Inputs::Busy,
    setting: None,
    reason: SWEEP_MOVES,
}];

/// Why a huge trigger leaves the Swept Sine different from a clean render.
const SWEEP_RESTARTS: &str = "A huge trigger is a real rising edge, so the sweep really starts again from Start, \
                              and runs on from another moment than the clean render.";

/// Why a huge phase leaves the Swept Sine's wave at another point in its cycle.
const SWEEP_MOVES: &str = "A huge phase sets the position, so the sine plays another frequency for those frames, \
                           and its wave, which never jumps (sound-sources.md, Swept sine, rule 3), comes back at \
                           another point in its cycle, as an oscillator does after a huge pitch.";

/// Why a huge value on `sync` leaves the wave different from a clean render.
const SYNC_RESTARTS: &str =
    "A huge phase is a real jump of more than half a cycle, so the master wraps and the own phase really restarts.";
