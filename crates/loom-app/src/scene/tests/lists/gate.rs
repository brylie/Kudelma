//! The gate set's entries in the lists of `scene/tests/`.

/// The gate set's part of [`super::VALUES_CUT`].
pub(super) const VALUES_CUT: &[(&str, &str)] = &[
    ("loom.gate.repeater", "note"),
    ("loom.gate.shaper", "delay_note"),
    ("loom.gate.shaper", "note"),
];
