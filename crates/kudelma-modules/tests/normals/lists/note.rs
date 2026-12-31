//! The note set's entries in the lists of `normals.rs`.

use kudelma_core::{InputKey, input};
use kudelma_modules::note;
/// The note set's part of [`super::SWITCHED`].
pub(super) const SWITCHED: &[(InputKey, &str)] = &[
    (
        input!(note::ARPEGGIATOR, "clock"),
        "on Clock with no cable the module follows the song, which no clock value says",
    ),
    (
        input!(note::CHORD_SEQUENCER, "clock"),
        "on Clock with no cable the module follows the song, which no clock value says",
    ),
    (
        input!(note::CHORD_SEQUENCER, "phase"),
        "Clock and Select modes read their own input while unplugged",
    ),
    (
        input!(note::ARPEGGIATOR, "phase"),
        "Clock mode steps on each clock while unplugged",
    ),
];
