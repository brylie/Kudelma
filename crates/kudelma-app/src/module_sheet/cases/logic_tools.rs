//! The cases of the modules that show how a gate went through them:
//! Memory, Shift Register, and State Machine.

use super::Case;
use super::Set::{Choice, Number};

/// Memory in each mode, played, so its lanes have the names its jacks have
/// (module-faces.md, Gates alone).
pub(super) const MEMORY: &[Case] = &[
    Case::of("Set/Reset, playing", &[]).driven(),
    Case::of("Toggle, playing", &[("mode", Choice("Toggle"))]).driven(),
    Case::of("Data, playing", &[("mode", Choice("Data"))]).driven(),
];

/// Shift Register's loops, short and past its lamps, its values, and the
/// input, which has no loop (module-faces.md, Levels in the lamps).
pub(super) const SHIFT_REGISTER: &[Case] = &[
    Case::of("A loop of 5 gates", &[("length", Number(5.0))]).driven(),
    Case::of("A loop of 16, past the lamps", &[("length", Number(16.0))]).driven(),
    Case::of("A loop of 1", &[("length", Number(1.0))]).driven(),
    Case::of(
        "Values, a loop of 5",
        &[("mode", Choice("Values")), ("length", Number(5.0))],
    )
    .driven(),
    Case::of(
        "Values from the input",
        &[("mode", Choice("Values")), ("source", Choice("Input"))],
    )
    .driven(),
    Case::of(
        "Values from the input, held at -0.4",
        &[("mode", Choice("Values")), ("source", Choice("Input"))],
    )
    .holding("in", -0.4),
];

/// State Machine before any move, and after moves near and far
/// (module-faces.md, The arrow in a lamp column).
pub(super) const STATE_MACHINE: &[Case] = &[
    Case::of("Nothing has moved it", &[]),
    Case::of("Event 1 moved it to state 2", &[]).holding("event1", 1.0),
    Case::of(
        "Event 2 moved it to state 8",
        &[("states", Number(8.0)), ("state1_event2", Choice("State 8"))],
    )
    .holding("event2", 1.0),
    Case::of("Playing", &[("states", Number(8.0))]).driven(),
];
