//! The phase set's entries in the lists of `tests.rs`.

/// The phase set's part of [`super::INSPECTOR_ONLY`].
pub(super) const INSPECTOR_ONLY: &[(&str, &str)] = &[("loom.phase.coupled", "seed")];

/// The phase set's part of [`super::NON_KNOB`].
pub(super) const NON_KNOB: &[(&str, &str)] = &[("loom.phase.wrap", "mode"), ("loom.phase.warp", "shape")];

/// The phase set's part of [`super::KEYS_NOT_FROM_LABELS`].
pub(super) const KEYS_NOT_FROM_LABELS: &[(&str, &str)] = &[
    // Named for the phase they move; the labels give the number.
    ("loom.phase.warp", "quarter"),
    ("loom.phase.warp", "three_quarters"),
];

/// The phase set's part of [`super::STREAMS`].
#[rustfmt::skip]
pub(super) const STREAMS: &[&crate::rand::Streams] = &[
    &crate::phase::coupled::COUPLED_STREAMS,
];
