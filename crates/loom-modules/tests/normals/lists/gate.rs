//! The gate set's entries in the lists of `normals.rs`.

/// The gate set's part of [`super::SWITCHED`].
pub(super) const SWITCHED: &[(&str, &str, &str)] = &[
    (
        "loom.gate.euclidean",
        "phase",
        "Clock mode steps on each clock while unplugged",
    ),
    (
        "loom.seq.automaton",
        "phase",
        "Clock mode steps on each clock while unplugged",
    ),
];
