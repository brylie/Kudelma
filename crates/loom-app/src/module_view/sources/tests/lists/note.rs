//! The note set's entries in the lists of `sources/tests.rs`.

/// The note set's part of [`super::QUIET`].
pub(super) const QUIET: &[(&str, &str, &str)] = &[
    (
        "loom.mod.note-values",
        "a",
        "the driven pitch never lands on this note name",
    ),
    (
        "loom.mod.note-values",
        "b",
        "the driven pitch never lands on this note name",
    ),
    (
        "loom.mod.note-values",
        "c_sharp",
        "the driven pitch never lands on this note name",
    ),
    (
        "loom.mod.note-values",
        "d",
        "the driven pitch never lands on this note name",
    ),
    (
        "loom.mod.note-values",
        "e",
        "the driven pitch never lands on this note name",
    ),
    (
        "loom.mod.note-values",
        "f",
        "the driven pitch never lands on this note name",
    ),
    (
        "loom.mod.note-values",
        "g",
        "the driven pitch never lands on this note name",
    ),
    ("loom.note.chord", "pressure", "Chord sends no key pressure"),
    ("loom.note.chord", "timbre", "Chord sends no timbre"),
    (
        "loom.note.arpeggiator",
        "pressure",
        "the Arpeggiator sends no key pressure",
    ),
    ("loom.note.arpeggiator", "timbre", "the Arpeggiator sends no timbre"),
];

/// The note set's part of [`super::STEADY`].
pub(super) const STEADY: &[(&str, &str, &str)] = &[(
    "loom.note.chord",
    "velocity",
    "its velocity input keeps its default of 1",
)];
