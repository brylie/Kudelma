//! The clock set's entries in the lists of `normals.rs`.

use kudelma_core::{InputKey, input};
use kudelma_modules::clock;
/// The clock set's part of [`super::SWITCHED`].
pub(super) const SWITCHED: &[(InputKey, &str)] = &[
    (
        input!(clock::QUANTISE, "phase"),
        "Clock mode takes a grid point on each clock while unplugged",
    ),
    (
        input!(clock::QUANTISE, "clock"),
        "on Clock with no cable the module follows the song, which no clock value says",
    ),
];
