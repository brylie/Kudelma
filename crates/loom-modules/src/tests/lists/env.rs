//! The env set's entries in the lists of `tests.rs`.

/// The env set's part of [`super::NON_KNOB`].
pub(super) const NON_KNOB: &[(&str, &str)] = &[
    ("loom.mod.envelope", "mode"),
    ("loom.mod.envelope", "loop"),
    ("loom.mod.envelope-follower", "detect"),
    ("loom.mod.envelope-follower", "filter"),
    ("loom.mod.function-generator", "time_mode"),
    ("loom.mod.function-generator", "rise_note"),
    ("loom.mod.function-generator", "fall_note"),
    ("loom.mod.function-generator", "after"),
    ("loom.mod.function-generator", "loop"),
];

/// The env set's part of [`super::TIMES_FROM_0`].
pub(super) const TIMES_FROM_0: &[(&str, &str)] = &[("loom.mod.slope", "smoothing")];

/// The env set's part of [`super::MULTIPLES`]: the Slope Detector's
/// threshold, a rate over five decades, is heard as a multiple.
pub(super) const MULTIPLES: &[(&str, &str)] = &[("loom.mod.slope", "threshold")];

/// The env set's part of [`super::TRIMS_IN_DB`].
pub(super) const TRIMS_IN_DB: &[(&str, &str)] = &[("loom.mod.envelope-follower", "gain")];
