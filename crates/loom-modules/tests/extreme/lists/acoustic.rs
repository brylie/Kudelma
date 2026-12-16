//! The acoustic set's entries in the lists of `extreme.rs`.

use super::super::*;
use loom_core::{input, param};
use loom_modules::acoustic;

/// Why a huge gate leaves a struck bar ringing.
const STRIKE_RINGS: &str = "A huge gate is a real rising edge, so it really strikes, with the pitch and the velocity \
                            read at that moment, and the bar rings on for seconds, as a real one does.";

/// Why a huge pitch or velocity changes a struck bar past its own note.
const STRIKE_KEEPS: &str = "A strike reads the pitch and the velocity. A huge one is held to the highest note or a full \
                            blow, so that note really sounds, and the bar rings on into the notes after it.";

/// Why a huge gate leaves a plucked string ringing.
const PLUCK_RINGS: &str = "A huge gate is a real rising edge, so it really plucks, and the string rings on for seconds, \
                           as a real one does.";

/// Why a huge pitch changes a plucked string after it is gone.
const BEND_KEEPS: &str = "The string follows its pitch, so a huge one really bends it to its highest note, where the \
                          waves on it die away much sooner.";

/// Why a huge gate leaves a drum ringing.
const STROKE_RINGS: &str = "A huge gate is a real rising edge, so it really strikes, and the skin rings on for a \
                            second or more, as a real one does.";

/// Why a huge gate or velocity leaves a shaken instrument playing other hits.
const HITS_MOVE_ON: &str = "A huge gate is a real rising edge and a huge velocity a full stroke, so the beads or the \
                            stick really hit. Each hit draws the next random numbers, so the hits after it are \
                            others of the same kind.";

/// Why a huge gate leaves beads settling.
const BEADS_SETTLE: &str = "A huge gate and a huge motion really throw the beads, which take up to half a second to \
                            settle, and bells ring on after that.";

/// The acoustic set's part of [`super::EXCEPTIONS`].
pub(super) const EXCEPTIONS: &[(loom_core::InputKey, &str)] = &[
    (input!(acoustic::BARS_AND_BELLS, "gate"), STRIKE_RINGS),
    (input!(acoustic::BARS_AND_BELLS, "pitch"), STRIKE_KEEPS),
    (input!(acoustic::BARS_AND_BELLS, "velocity"), STRIKE_KEEPS),
    (input!(acoustic::DRUM, "gate"), STROKE_RINGS),
    (input!(acoustic::PLUCKED_STRING, "gate"), PLUCK_RINGS),
    (input!(acoustic::PLUCKED_STRING, "pitch"), BEND_KEEPS),
    (input!(acoustic::SHAKER_AND_SCRAPER, "gate"), HITS_MOVE_ON),
    (input!(acoustic::SHAKER_AND_SCRAPER, "velocity"), HITS_MOVE_ON),
];

/// The acoustic set's part of [`super::ALL_INPUT_EXCEPTIONS`].
pub(super) const ALL_INPUT_EXCEPTIONS: &[AllInputException] = &[
    AllInputException {
        module: acoustic::BARS_AND_BELLS.id,
        inputs: Inputs::Any,
        settings: &[(param!(acoustic::BARS_AND_BELLS, "let_ring"), 1.0)],
        reason: STRIKE_RINGS,
    },
    AllInputException {
        module: acoustic::BARS_AND_BELLS.id,
        inputs: Inputs::Busy,
        settings: &[(param!(acoustic::BARS_AND_BELLS, "let_ring"), 0.0)],
        reason: STRIKE_KEEPS,
    },
    AllInputException {
        module: acoustic::DRUM.id,
        inputs: Inputs::Default,
        settings: &[(param!(acoustic::DRUM, "instrument"), 0.0)],
        reason: STROKE_RINGS,
    },
    AllInputException {
        module: acoustic::DRUM.id,
        inputs: Inputs::Default,
        settings: &[(param!(acoustic::DRUM, "instrument"), 1.0)],
        reason: STROKE_RINGS,
    },
    AllInputException {
        module: acoustic::DRUM.id,
        inputs: Inputs::Default,
        settings: &[(param!(acoustic::DRUM, "instrument"), 2.0)],
        reason: STROKE_RINGS,
    },
    AllInputException {
        module: acoustic::DRUM.id,
        inputs: Inputs::Default,
        settings: &[(param!(acoustic::DRUM, "instrument"), 4.0)],
        reason: STROKE_RINGS,
    },
    AllInputException {
        module: acoustic::DRUM.id,
        inputs: Inputs::Default,
        settings: &[(param!(acoustic::DRUM, "instrument"), 5.0)],
        reason: STROKE_RINGS,
    },
    AllInputException {
        module: acoustic::DRUM.id,
        inputs: Inputs::Busy,
        settings: &[(param!(acoustic::DRUM, "instrument"), 2.0)],
        reason: STROKE_RINGS,
    },
    AllInputException {
        module: acoustic::PLUCKED_STRING.id,
        inputs: Inputs::Default,
        settings: &[(param!(acoustic::PLUCKED_STRING, "let_ring"), 1.0)],
        reason: PLUCK_RINGS,
    },
    AllInputException {
        module: acoustic::PLUCKED_STRING.id,
        inputs: Inputs::Busy,
        settings: &[
            (param!(acoustic::PLUCKED_STRING, "let_ring"), 1.0),
            (param!(acoustic::PLUCKED_STRING, "instrument"), 0.0),
        ],
        reason: PLUCK_RINGS,
    },
    AllInputException {
        module: acoustic::PLUCKED_STRING.id,
        inputs: Inputs::Busy,
        settings: &[(param!(acoustic::PLUCKED_STRING, "instrument"), 1.0)],
        reason: PLUCK_RINGS,
    },
    AllInputException {
        module: acoustic::PLUCKED_STRING.id,
        inputs: Inputs::Busy,
        settings: &[(param!(acoustic::PLUCKED_STRING, "instrument"), 2.0)],
        reason: PLUCK_RINGS,
    },
    AllInputException {
        module: acoustic::PLUCKED_STRING.id,
        inputs: Inputs::Busy,
        settings: &[(param!(acoustic::PLUCKED_STRING, "instrument"), 3.0)],
        reason: PLUCK_RINGS,
    },
    AllInputException {
        module: acoustic::PLUCKED_STRING.id,
        inputs: Inputs::Busy,
        settings: &[(param!(acoustic::PLUCKED_STRING, "instrument"), 5.0)],
        reason: PLUCK_RINGS,
    },
    AllInputException {
        module: acoustic::SHAKER_AND_SCRAPER.id,
        inputs: Inputs::Busy,
        settings: &[],
        reason: HITS_MOVE_ON,
    },
    AllInputException {
        module: acoustic::SHAKER_AND_SCRAPER.id,
        inputs: Inputs::Default,
        settings: &[(param!(acoustic::SHAKER_AND_SCRAPER, "instrument"), 1.0)],
        reason: BEADS_SETTLE,
    },
    AllInputException {
        module: acoustic::SHAKER_AND_SCRAPER.id,
        inputs: Inputs::Default,
        settings: &[(param!(acoustic::SHAKER_AND_SCRAPER, "instrument"), 2.0)],
        reason: BEADS_SETTLE,
    },
    AllInputException {
        module: acoustic::SHAKER_AND_SCRAPER.id,
        inputs: Inputs::Default,
        settings: &[(param!(acoustic::SHAKER_AND_SCRAPER, "instrument"), 3.0)],
        reason: BEADS_SETTLE,
    },
];
