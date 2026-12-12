//! The route set's entries in the lists of `tests.rs`.

/// The route set's part of [`super::INSPECTOR_ONLY`].
pub(super) const INSPECTOR_ONLY: &[(&str, &str)] = &[
    ("loom.route.selector", "seed"),
    ("loom.route.selector", "repeats"),
    ("loom.route.distributor", "seed"),
    ("loom.route.distributor", "repeats"),
];

/// The route set's part of [`super::NON_KNOB`].
pub(super) const NON_KNOB: &[(&str, &str)] = &[
    ("loom.route.selector", "mode"),
    ("loom.route.distributor", "mode"),
    ("loom.route.mute", "mute"),
];

/// The route set's part of [`super::TIMES_FROM_0`].
pub(super) const TIMES_FROM_0: &[(&str, &str)] = &[
    ("loom.route.selector", "fade"),
    ("loom.route.distributor", "fade"),
    ("loom.route.mute", "fade_out"),
    ("loom.route.mute", "fade_in"),
];
