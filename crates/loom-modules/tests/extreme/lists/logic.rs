//! The logic set's entries in the lists of `extreme.rs`.

use super::super::*;

/// The logic set's part of [`super::EXCEPTIONS`].
pub(super) const EXCEPTIONS: &[(&str, &str, &str)] = &[
    (
        "loom.logic.value-stack",
        "push",
        "A huge push is a real rising edge, so the store really keeps a value.",
    ),
    (
        "loom.logic.value-stack",
        "pop",
        "A huge pop is a real rising edge, so a value really leaves the store.",
    ),
    (
        "loom.logic.value-stack",
        "clear",
        "A huge clear is a real rising edge, so the store really empties.",
    ),
    (
        "loom.logic.memory",
        "a",
        "A huge input is a real gate, and the module's job is to remember it.",
    ),
    (
        "loom.logic.memory",
        "b",
        "A huge input is a real gate, and the module's job is to remember it.",
    ),
    (
        "loom.logic.shift-register",
        "clock",
        "A huge clock is a real gate, so it adds or drops a rising edge of the busy clock, and the stages keep that extra or missing step.",
    ),
    (
        "loom.logic.shift-register",
        "reset",
        "A huge negative reset is low, so it drops the reset the busy wave gives during the hold, and the stages keep the steps since.",
    ),
    (
        "loom.logic.state-machine",
        "event1",
        "A huge event is a real gate, so it adds or drops a rising edge of the busy event, and the machine keeps that extra or missing move.",
    ),
    (
        "loom.logic.state-machine",
        "reset",
        "A huge negative reset is low, so it drops the reset the busy wave gives during the hold, and the machine keeps the moves since.",
    ),
];

/// The logic set's part of [`super::ALL_INPUT_EXCEPTIONS`].
pub(super) const ALL_INPUT_EXCEPTIONS: &[AllInputException] = &[
    AllInputException {
        module: "loom.logic.value-stack",
        inputs: Inputs::Default,
        setting: None,
        reason: "A huge push is a real rising edge, so the store keeps a value and is no longer empty, and the module's job is to keep it. Busy inputs recover only because the pop, the push, and the clear get the same wave.",
    },
    AllInputException {
        module: "loom.logic.memory",
        inputs: Inputs::Default,
        setting: Some(("mode", 2.0)),
        reason: "In Data mode, a huge clock remembers a huge input, and the module's job is to keep it. Busy inputs recover only because A and the clock get the same wave.",
    },
    // Event 1 from State 1 to a state in use: 2 (the default), 3, or 4.
    AllInputException {
        module: "loom.logic.state-machine",
        inputs: Inputs::Default,
        setting: Some(("state1_event1", 2.0)),
        reason: STATE_MACHINE_MOVES,
    },
    AllInputException {
        module: "loom.logic.state-machine",
        inputs: Inputs::Default,
        setting: Some(("state1_event1", 3.0)),
        reason: STATE_MACHINE_MOVES,
    },
    AllInputException {
        module: "loom.logic.state-machine",
        inputs: Inputs::Default,
        setting: Some(("state1_event1", 4.0)),
        reason: STATE_MACHINE_MOVES,
    },
    AllInputException {
        module: "loom.logic.shift-register",
        inputs: Inputs::Default,
        setting: None,
        reason: "A huge clock is a real rising edge, after the reset on its frame, so the stages really shift once and keep that step with no later clock. Busy inputs recover only because the clock and the reset get the same wave.",
    },
];
