//! The env family's entries in the lists of `scene/tests.rs`.

/// The env family's part of [`super::ROWS_OFF_CENTRE`].
pub(super) const ROWS_OFF_CENTRE: &[(&str, u8)] = &[
    // The knobs and the gate light end at the level meter, which stands the
    // panel's full height on the right.
    ("loom.mod.envelope-follower", 2),
];
