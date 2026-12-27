//! The sequencer set's entries in the lists of `sources/tests.rs`.

use kudelma_core::{OutputKey, output};
use kudelma_modules::seq;

/// The sequencer set's part of [`super::QUIET`].
pub(super) const QUIET: &[(OutputKey, &str)] = &[(
    output!(seq::PHRASE_SEQUENCER, "done"),
    "with Stop after at Never, a tile with nothing in Play does not end",
)];

/// The sequencer set's part of [`super::STEADY`].
pub(super) const STEADY: &[(OutputKey, &str)] = &[(
    output!(seq::PHRASE_SEQUENCER, "velocity"),
    "voice 1 plays the two bass notes of the tune, which have one velocity",
)];
