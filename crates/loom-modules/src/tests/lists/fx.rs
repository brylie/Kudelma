//! The fx family's entries in the lists of `tests.rs`.

/// The fx family's part of [`super::NON_KNOB`].
pub(super) const NON_KNOB: &[(&str, &str)] = &[
    ("loom.fx.delay", "mode"),
    ("loom.fx.delay", "time_mode"),
    ("loom.fx.delay", "note"),
    ("loom.fx.delay", "change"),
    ("loom.fx.delay", "interval"),
    ("loom.fx.reverb", "mode"),
    ("loom.fx.reverb", "interval"),
];

/// The fx family's part of [`super::TIMES_FROM_0`].
pub(super) const TIMES_FROM_0: &[(&str, &str)] = &[("loom.fx.reverb", "pre_delay")];

/// The fx family's part of [`super::KEYS_NOT_FROM_LABELS`].
pub(super) const KEYS_NOT_FROM_LABELS: &[(&str, &str)] = &[
    // The echo time now, a display; its label is what a player calls it.
    ("loom.fx.delay", "time_now"),
];
