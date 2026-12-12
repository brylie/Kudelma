//! The midi family's entries in the lists of `tests.rs`.

/// The midi family's part of [`super::INSPECTOR_ONLY`].
pub(super) const INSPECTOR_ONLY: &[(&str, &str)] =
    &[("loom.io.midi-note", "channel"), ("loom.io.midi-note", "bend_range")];

/// The midi family's part of [`super::NON_KNOB`].
pub(super) const NON_KNOB: &[(&str, &str)] = &[("loom.io.midi-note", "mode"), ("loom.io.midi-controller", "source")];

/// The midi family's part of [`super::TIMES_FROM_0`].
pub(super) const TIMES_FROM_0: &[(&str, &str)] = &[("loom.io.midi-controller", "smoothing")];
