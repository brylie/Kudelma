//! The note set's entries in the lists of `normals.rs`.

/// The note set's part of [`super::SWITCHED`].
pub(super) const SWITCHED: &[(&str, &str, &str)] = &[
    (
        "loom.note.chord",
        "phase",
        "Clock and Select modes read their own input while unplugged",
    ),
    (
        "loom.note.arpeggiator",
        "phase",
        "Clock mode steps on each clock while unplugged",
    ),
];
