//! The clock family's entries in the lists of `tests.rs`.

/// The clock family's part of [`super::NON_KNOB`].
pub(super) const NON_KNOB: &[(&str, &str)] = &[("loom.clock.quantise", "source")];

/// The clock family's part of [`super::TIMES_FROM_0`].
pub(super) const TIMES_FROM_0: &[(&str, &str)] = &[("loom.clock.start-reset", "delay")];

/// The clock family's part of [`super::KEYS_NOT_FROM_LABELS`].
pub(super) const KEYS_NOT_FROM_LABELS: &[(&str, &str)] = &[
    // Lights named for their event, captioned with the event's verb.
    ("loom.clock.start-reset", "started"),
    ("loom.clock.start-reset", "stopped"),
];
