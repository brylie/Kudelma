//! The note family's entries in the lists of `extreme.rs`.

use super::super::*;

/// The note family's part of [`super::EXCEPTIONS`].
pub(super) const EXCEPTIONS: &[(&str, &str, &str)] = &[
    ("loom.note.arpeggiator", "gate", NOTE_HOLDS),
    ("loom.note.arpeggiator", "pitch", NOTE_HOLDS),
    ("loom.note.arpeggiator", "velocity", NOTE_HOLDS),
    ("loom.note.hold", "gate", NOTE_HOLDS),
    ("loom.note.repeat", "gate", NOTE_HOLDS),
    ("loom.note.strum", "gate", NOTE_HOLDS),
];

/// The note family's part of [`super::NOTE_SOURCES_HOLD`].
pub(super) const NOTE_SOURCES_HOLD: &[(&str, Option<bool>)] = &[
    ("loom.note.arpeggiator", Some(false)),
    ("loom.note.hold", None),
    ("loom.note.repeat", None),
    ("loom.note.strum", None),
];

/// The note family's part of [`super::FINITE_INPUTS`].
pub(super) const FINITE_INPUTS: &[(&str, &str, &str)] = &[
    ("loom.note.repeat", "pitch", REPEAT_COPIES),
    ("loom.note.repeat", "pressure", REPEAT_COPIES),
    ("loom.note.repeat", "timbre", REPEAT_COPIES),
    ("loom.note.repeat", "velocity", REPEAT_COPIES),
];
