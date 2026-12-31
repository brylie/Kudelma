//! The sequencer set's entries in the lists of `normals.rs`.

use kudelma_core::{InputKey, input};
use kudelma_modules::seq;

/// The sequencer set's part of [`super::SWITCHED`].
pub(super) const SWITCHED: &[(InputKey, &str)] = &[
    (
        input!(seq::LANES, "clock"),
        "on Clock with no cable the module follows the song, which no clock value says",
    ),
    (
        input!(seq::LANES, "phase"),
        "Clock and Select modes read their own input while unplugged",
    ),
    (
        input!(seq::NOTE_CYCLE, "phase"),
        "its own phase counts from where Play or Reset started it, which a phase alone cannot say",
    ),
    (
        input!(seq::PHRASE_SEQUENCER, "select"),
        "with no cable it asks for no phrase, and any value would ask for one",
    ),
];
