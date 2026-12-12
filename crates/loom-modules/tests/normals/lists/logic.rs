//! The logic family's entries in the lists of `normals.rs`.

/// The logic family's part of [`super::SWITCHED`].
pub(super) const SWITCHED: &[(&str, &str, &str)] = &[
    ("loom.logic.logic", "in1", "an unconnected input does not vote"),
    ("loom.logic.logic", "in2", "an unconnected input does not vote"),
    ("loom.logic.logic", "in3", "an unconnected input does not vote"),
    ("loom.logic.logic", "in4", "an unconnected input does not vote"),
];
