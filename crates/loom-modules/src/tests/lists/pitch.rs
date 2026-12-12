//! The pitch family's entries in the lists of `tests.rs`.

/// The pitch family's part of [`super::INSPECTOR_ONLY`].
pub(super) const INSPECTOR_ONLY: &[(&str, &str)] = &[
    // The roots are marked on the keys grid (scale-and-tuning.md), which
    // is not built yet; until then they are set in the inspector.
    ("loom.pitch.scale", "root1"),
    ("loom.pitch.scale", "root2"),
    ("loom.pitch.scale", "root3"),
    ("loom.pitch.scale", "root4"),
    ("loom.pitch.scale", "root5"),
    ("loom.pitch.scale", "root6"),
    ("loom.pitch.scale", "root7"),
    ("loom.pitch.scale", "root8"),
    // Its scale setting is in the inspector, as Chord's is (p2-modules.md,
    // Chord, Panel).
    ("loom.pitch.math", "scale"),
];

/// The pitch family's part of [`super::NON_KNOB`].
pub(super) const NON_KNOB: &[(&str, &str)] = &[
    ("loom.pitch.scale", "tuning"),
    ("loom.pitch.scale", "mode"),
    ("loom.pitch.quantise", "mode"),
    ("loom.pitch.quantise", "scale"),
];

/// The pitch family's part of [`super::KEYS_NOT_FROM_LABELS`].
pub(super) const KEYS_NOT_FROM_LABELS: &[(&str, &str)] = &[
    // The scale in use, captioned "Scale" beside the scale it shows.
    ("loom.pitch.scale", "active"),
];
