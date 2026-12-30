//! The pattern set's entries in the lists of `extreme.rs`.

use super::super::*;
use kudelma_core::param;
use kudelma_modules::pattern;

/// The pattern set's part of [`super::ALL_INPUT_EXCEPTIONS`].
pub(super) const ALL_INPUT_EXCEPTIONS: &[AllInputException] = &[
    AllInputException {
        module: pattern::ESCAPE_TIME.id,
        inputs: Inputs::Default,
        settings: &[(param!(pattern::ESCAPE_TIME, "set"), 1.0)],
        reason: ORBITS_LATER,
    },
    AllInputException {
        module: pattern::ESCAPE_TIME.id,
        inputs: Inputs::Default,
        settings: &[(param!(pattern::ESCAPE_TIME, "set"), 2.0)],
        reason: ORBITS_LATER,
    },
];

/// Why the Escape-Time Fractal differs after huge values on both inputs.
const ORBITS_LATER: &str = "Huge values hold the point at a corner of the view, where an orbit takes another number of \
                            steps. The orbits after them are the clean ones, but start at other moments, so Escape \
                            fires at other frames. The module's own test after_a_huge_input_the_orbits_are_the_same \
                            checks that nothing else is left.";
