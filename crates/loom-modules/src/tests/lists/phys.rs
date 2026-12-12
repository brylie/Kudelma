//! The phys set's entries in the lists of `tests.rs`.

/// The phys set's part of [`super::INSPECTOR_ONLY`].
pub(super) const INSPECTOR_ONLY: &[(&str, &str)] = &[("loom.phys.brownian", "seed")];

/// The phys set's part of [`super::MULTIPLES`].
pub(super) const MULTIPLES: &[(&str, &str)] = &[("loom.phys.brownian", "speed")];

/// The phys set's part of [`super::STREAMS`].
#[rustfmt::skip]
pub(super) const STREAMS: &[&crate::rand::Streams] = &[
    &crate::phys::BROWNIAN_STREAMS,
];
