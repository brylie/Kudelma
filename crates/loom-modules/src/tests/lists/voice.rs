//! The voice family's entries in the lists of `tests.rs`.

/// The voice family's part of [`super::INSPECTOR_ONLY`].
pub(super) const INSPECTOR_ONLY: &[(&str, &str)] = &[("loom.voice.spread", "seed")];

/// The voice family's part of [`super::NON_KNOB`].
pub(super) const NON_KNOB: &[(&str, &str)] = &[
    ("loom.voice.assign", "mode"),
    ("loom.voice.merge", "mode"),
    ("loom.voice.merge", "hand_off"),
    ("loom.voice.spread", "mode"),
];
