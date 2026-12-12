//! The rand set's entries in the lists of `tests.rs`.

/// The rand set's part of [`super::INSPECTOR_ONLY`].
pub(super) const INSPECTOR_ONLY: &[(&str, &str)] = &[
    ("loom.gate.chance", "seed"),
    ("loom.mod.random", "seed"),
    ("loom.mod.fractal-noise", "seed"),
];

/// The rand set's part of [`super::NON_KNOB`].
pub(super) const NON_KNOB: &[(&str, &str)] = &[
    ("loom.mod.sample-hold", "mode"),
    ("loom.mod.random", "mode"),
    ("loom.mod.random", "distribution"),
    ("loom.gate.chance", "mode"),
];

/// The rand set's part of [`super::TIMES_FROM_0`].
pub(super) const TIMES_FROM_0: &[(&str, &str)] = &[("loom.mod.random", "glide")];

/// The rand set's part of [`super::STREAMS`].
#[rustfmt::skip]
pub(super) const STREAMS: &[&crate::rand::Streams] = &[
    &crate::rand::RANDOM_STREAMS,
    &crate::rand::CHANCE_STREAMS,
    &crate::rand::fractal_noise::FRACTAL_NOISE_STREAMS,
];
