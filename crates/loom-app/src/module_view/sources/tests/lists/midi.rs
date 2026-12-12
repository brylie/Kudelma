//! The midi family's entries in the lists of `sources/tests.rs`.

/// The midi family's part of [`super::QUIET`].
pub(super) const QUIET: &[(&str, &str, &str)] = &[
    ("loom.io.midi-note", "pressure", "no key pressure in the test message"),
    ("loom.io.midi-note", "timbre", "no timbre message in the test message"),
];

/// The midi family's part of [`super::STEADY`].
pub(super) const STEADY: &[(&str, &str, &str)] = &[
    ("loom.io.midi-controller", "out", "one control change, held"),
    ("loom.io.midi-note", "gate", "one note, held"),
    ("loom.io.midi-note", "pitch", "one note, held"),
    ("loom.io.midi-note", "velocity", "one note, held"),
];
