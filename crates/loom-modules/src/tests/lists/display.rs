//! The display family's entries in the lists of `tests.rs`.

/// The display family's part of [`super::INSPECTOR_ONLY`].
pub(super) const INSPECTOR_ONLY: &[(&str, &str)] = &[
    ("loom.display.scope", "edge"),
    ("loom.display.meter", "view"),
    ("loom.display.meter", "window"),
    ("loom.display.spectrum", "tilt"),
    ("loom.display.spectrum", "peak_hold"),
];

/// The display family's part of [`super::NON_KNOB`].
pub(super) const NON_KNOB: &[(&str, &str)] = &[
    ("loom.display.xy", "range"),
    ("loom.display.xy", "rotate"),
    ("loom.display.number", "show"),
];

/// The display family's part of [`super::SWITCHES`].
pub(super) const SWITCHES: &[(&str, &str)] = &[("loom.display.scope", "auto"), ("loom.display.xy", "rotate")];

/// The display family's part of [`super::KEYS_NOT_FROM_LABELS`].
pub(super) const KEYS_NOT_FROM_LABELS: &[(&str, &str)] = &[("loom.display.number", "show")];
