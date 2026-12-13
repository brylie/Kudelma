//! The note set's entries in the lists of `extreme.rs`.

use super::super::*;
use loom_core::input;
use loom_modules::note;

/// The note set's part of [`super::EXCEPTIONS`].
pub(super) const EXCEPTIONS: &[(loom_core::InputKey, &str)] = &[
    (input!(note::ARPEGGIATOR, "gate"), NOTE_HOLDS),
    (input!(note::ARPEGGIATOR, "pitch"), NOTE_HOLDS),
    (input!(note::ARPEGGIATOR, "velocity"), NOTE_HOLDS),
    (input!(note::HOLD, "gate"), NOTE_HOLDS),
    (input!(note::REPEAT, "gate"), NOTE_HOLDS),
    (input!(note::STRUM, "gate"), NOTE_HOLDS),
];

/// The note set's part of [`super::NOTE_SOURCES_HOLD`].
pub(super) const NOTE_SOURCES_HOLD: &[(&str, Option<bool>)] = &[
    (note::ARPEGGIATOR.id, Some(false)),
    (note::HOLD.id, None),
    (note::REPEAT.id, None),
    (note::STRUM.id, None),
];

/// The note set's part of [`super::FINITE_INPUTS`].
pub(super) const FINITE_INPUTS: &[(InputKey, &str)] = &[
    (input!(note::REPEAT, "pitch"), REPEAT_COPIES),
    (input!(note::REPEAT, "pressure"), REPEAT_COPIES),
    (input!(note::REPEAT, "timbre"), REPEAT_COPIES),
    (input!(note::REPEAT, "velocity"), REPEAT_COPIES),
];
