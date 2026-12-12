//! The eq family's entries in the lists of `tests.rs`.

/// The eq family's part of [`super::NON_KNOB`].
pub(super) const NON_KNOB: &[(&str, &str)] = &[("loom.filter.eq", "low_slope"), ("loom.filter.eq", "high_slope")];

/// The eq family's part of [`super::MULTIPLES`].
pub(super) const MULTIPLES: &[(&str, &str)] = &[("loom.filter.eq", "mid_q")];

/// The eq family's part of [`super::NUMBERS_OF_DB`].
pub(super) const NUMBERS_OF_DB: &[(&str, &str)] = &[
    ("loom.filter.eq", "low_gain"),
    ("loom.filter.eq", "mid_gain"),
    ("loom.filter.eq", "high_gain"),
];
