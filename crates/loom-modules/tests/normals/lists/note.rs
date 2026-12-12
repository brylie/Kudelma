//! The note family's entries in the lists of `normals.rs`.

/// The note family's part of [`super::SWITCHED`].
pub(super) const SWITCHED: &[(&str, &str, &str)] = &[
    // A mode picks the source only while `phase` is unplugged; a cable
    // always drives the module (ADR-0066). Their default is the bar
    // phase, which the check below does not test, so they are listed for
    // the record and for `every_mode_source_input_is_switched`.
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
