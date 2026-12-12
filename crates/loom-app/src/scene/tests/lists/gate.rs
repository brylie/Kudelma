//! The gate family's entries in the lists of `scene/tests.rs`.

/// The gate family's part of [`super::VALUES_CUT`].
pub(super) const VALUES_CUT: &[(&str, &str)] = &[
    ("loom.gate.repeater", "note"),
    ("loom.gate.shaper", "delay_note"),
    ("loom.gate.shaper", "note"),
];
