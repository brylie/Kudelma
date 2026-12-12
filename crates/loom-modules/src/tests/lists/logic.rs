//! The logic set's entries in the lists of `tests.rs`.

/// The logic set's part of [`super::INSPECTOR_ONLY`].
pub(super) const INSPECTOR_ONLY: &[(&str, &str)] = &[("loom.logic.shift-register", "seed")];

/// The logic set's part of [`super::NON_KNOB`].
pub(super) const NON_KNOB: &[(&str, &str)] = &[
    ("loom.logic.compare", "mode"),
    ("loom.logic.logic", "mode"),
    ("loom.logic.logic", "invert"),
    ("loom.logic.memory", "mode"),
    ("loom.logic.shift-register", "mode"),
    ("loom.logic.shift-register", "source"),
];

/// The logic set's part of [`super::SWITCHES`].
pub(super) const SWITCHES: &[(&str, &str)] = &[("loom.logic.logic", "invert")];

/// The logic set's part of [`super::KEYS_NOT_FROM_LABELS`].
pub(super) const KEYS_NOT_FROM_LABELS: &[(&str, &str)] = &[
    // Lights named for their event, captioned with the event's verb.
    ("loom.clock.counter", "wrapped"),
];

/// The logic set's part of [`super::STREAMS`].
#[rustfmt::skip]
pub(super) const STREAMS: &[&crate::rand::Streams] = &[
    &crate::logic::shift_register::SHIFT_REGISTER_STREAMS,
];
