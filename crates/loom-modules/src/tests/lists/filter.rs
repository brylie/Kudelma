//! The filter family's entries in the lists of `tests.rs`.

/// The filter family's part of [`super::NON_KNOB`].
pub(super) const NON_KNOB: &[(&str, &str)] = &[
    ("loom.filter.ladder", "slope"),
    ("loom.filter.crossover", "bands"),
    ("loom.filter.slope", "response"),
    ("loom.filter.slope", "slope"),
    ("loom.filter.comb", "form"),
    ("loom.filter.low-pass-gate", "mode"),
    ("loom.filter.all-pass-stage", "order"),
    ("loom.filter.bank", "tuning"),
];
