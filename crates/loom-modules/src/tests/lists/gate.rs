//! The gate set's entries in the lists of `tests.rs`.

/// The gate set's part of [`super::INSPECTOR_ONLY`].
pub(super) const INSPECTOR_ONLY: &[(&str, &str)] = &[("loom.seq.automaton", "seed")];

/// The gate set's part of [`super::NON_KNOB`].
pub(super) const NON_KNOB: &[(&str, &str)] = &[
    ("loom.gate.euclidean", "source"),
    ("loom.gate.shaper", "length_mode"),
    ("loom.gate.shaper", "delay_mode"),
    ("loom.gate.shaper", "retrigger"),
    ("loom.gate.repeater", "mode"),
    ("loom.gate.repeater", "time_mode"),
    ("loom.seq.automaton", "source"),
    ("loom.seq.automaton", "start"),
];

/// The gate set's part of [`super::TIMES_FROM_0`].
pub(super) const TIMES_FROM_0: &[(&str, &str)] = &[("loom.gate.shaper", "delay")];

/// The gate set's part of [`super::STREAMS`].
#[rustfmt::skip]
pub(super) const STREAMS: &[&crate::rand::Streams] = &[
    &crate::gate::automaton::AUTOMATON_STREAMS,
];
