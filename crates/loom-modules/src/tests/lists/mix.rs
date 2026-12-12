//! The mix family's entries in the lists of `tests.rs`.

/// The mix family's part of [`super::NON_KNOB`].
pub(super) const NON_KNOB: &[(&str, &str)] = &[
    ("loom.mix.crossfade", "law"),
    ("loom.mix.mixer", "mute1"),
    ("loom.mix.mixer", "mute2"),
    ("loom.mix.mixer", "mute3"),
    ("loom.mix.mixer", "mute4"),
    ("loom.mix.stereo", "mute1"),
    ("loom.mix.stereo", "mute2"),
    ("loom.mix.stereo", "mute3"),
    ("loom.mix.stereo", "mute4"),
];

/// The mix family's part of [`super::SWITCHES`].
pub(super) const SWITCHES: &[(&str, &str)] = &[
    ("loom.mix.mixer", "mute1"),
    ("loom.mix.mixer", "mute2"),
    ("loom.mix.mixer", "mute3"),
    ("loom.mix.mixer", "mute4"),
    ("loom.mix.stereo", "mute1"),
    ("loom.mix.stereo", "mute2"),
    ("loom.mix.stereo", "mute3"),
    ("loom.mix.stereo", "mute4"),
];
