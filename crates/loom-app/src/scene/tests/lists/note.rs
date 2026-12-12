//! The note family's entries in the lists of `scene/tests.rs`.

/// The note family's part of [`super::VALUES_CUT`].
pub(super) const VALUES_CUT: &[(&str, &str)] = &[("loom.note.repeat", "note")];

/// The note family's part of [`super::ROWS_OFF_CENTRE`].
pub(super) const ROWS_OFF_CENTRE: &[(&str, u8)] = &[
    ("loom.note.strum", 2), // Voices and Seed under the lists, beside the knob.
];
