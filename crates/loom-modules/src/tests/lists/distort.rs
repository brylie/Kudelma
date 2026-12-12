//! The distort family's entries in the lists of `tests.rs`.

/// The distort family's part of [`super::NON_KNOB`].
pub(super) const NON_KNOB: &[(&str, &str)] = &[
    ("loom.distort.shaper", "curve"),
    ("loom.distort.shaper", "match"),
    ("loom.distort.reducer", "dither"),
    ("loom.distort.drive", "mode"),
    ("loom.distort.drive", "match"),
    ("loom.distort.reducer", "smooth"),
];
