//! The osc set's entries in the lists of `tests.rs`.

/// The osc set's part of [`super::INSPECTOR_ONLY`].
pub(super) const INSPECTOR_ONLY: &[(&str, &str)] = &[("loom.osc.noise", "seed")];

/// The osc set's part of [`super::NON_KNOB`].
pub(super) const NON_KNOB: &[(&str, &str)] = &[("loom.osc.noise", "colour")];

/// The osc set's part of [`super::STREAMS`].
#[rustfmt::skip]
pub(super) const STREAMS: &[&crate::rand::Streams] = &[
    &crate::osc::NOISE_STREAMS,
];
