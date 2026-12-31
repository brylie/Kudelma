//! The gate set's entries in the lists of `normals.rs`.

use kudelma_core::{InputKey, input};
use kudelma_modules::gate;
/// The gate set's part of [`super::SWITCHED`].
pub(super) const SWITCHED: &[(InputKey, &str)] = &[
    (
        input!(gate::MARKOV, "clock"),
        "on Clock with no cable the module follows the song, which no clock value says",
    ),
    (
        input!(gate::AUTOMATON, "clock"),
        "on Clock with no cable the module follows the song, which no clock value says",
    ),
    (
        input!(gate::EUCLID, "clock"),
        "on Clock with no cable the module follows the song, which no clock value says",
    ),
    (
        input!(gate::EUCLID, "phase"),
        "Clock mode steps on each clock while unplugged",
    ),
    (
        input!(gate::AUTOMATON, "phase"),
        "Clock mode steps on each clock while unplugged",
    ),
    (
        input!(gate::MARKOV, "phase"),
        "Clock mode steps on each clock while unplugged",
    ),
];
