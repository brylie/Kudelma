//! The dynamics set's entries in the lists of `tests.rs`.

/// The dynamics set's part of [`super::NON_KNOB`].
pub(super) const NON_KNOB: &[(&str, &str)] = &[
    ("loom.fx.dynamics", "mode"),
    ("loom.fx.dynamics", "detect"),
    ("loom.fx.dynamics", "match"),
];

/// The dynamics set's part of [`super::MULTIPLES`].
pub(super) const MULTIPLES: &[(&str, &str)] = &[("loom.fx.dynamics", "ratio")];
