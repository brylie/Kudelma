//! The test_modules family's entries in the lists of `sources/tests.rs`.

/// The test_modules family's part of [`super::QUIET`].
pub(super) const QUIET: &[(&str, &str, &str)] = &[
    (
        "test.data",
        "table",
        "the app builds no wavetable levels yet, so its slot plays nothing",
    ),
    ("test.linear", "out", "a mirror of its parameter, 0 as it comes"),
    ("test.panel", "bi", "it has an output for its polarity alone"),
    ("test.panel", "uni", "it has an output for its polarity alone"),
    ("test.sequence", "chord", "its pattern holds no chord"),
    ("test.sequence", "notes", "its clip holds no notes"),
    ("test.shape", "out", "it has an output for its colour alone"),
    ("test.smooth", "out", "a mirror of its parameter, 0 as it comes"),
    ("test.steps", "out", "a mirror of its parameter, 0 as it comes"),
];

/// The test_modules family's part of [`super::STEADY`].
pub(super) const STEADY: &[(&str, &str, &str)] = &[
    (
        "test.follow",
        "notes",
        "no Scale and Tuning module: 12 notes throughout",
    ),
    ("test.log", "out", "a mirror of its parameter"),
    ("test.modulator", "out", "its level, at rate 0 by default"),
];
