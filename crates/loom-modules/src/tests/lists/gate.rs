//! The gate set's entries in the lists of `tests.rs`.

/// The gate set's part of [`super::NON_KNOB`].
pub(super) const NON_KNOB: &[(&str, &str)] = &[
    ("loom.gate.euclidean", "source"),
    ("loom.gate.shaper", "length_mode"),
    ("loom.gate.shaper", "delay_mode"),
    ("loom.gate.shaper", "retrigger"),
    ("loom.gate.repeater", "mode"),
    ("loom.gate.repeater", "time_mode"),
];

/// The gate set's part of [`super::TIMES_FROM_0`].
pub(super) const TIMES_FROM_0: &[(&str, &str)] = &[("loom.gate.shaper", "delay")];
