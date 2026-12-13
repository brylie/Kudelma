//! The mix set's entries in the lists of `tests.rs`.

use crate::mix;
use loom_core::{ParamKey, param};
/// The mix set's part of [`super::NON_KNOB`].
pub(super) const NON_KNOB: &[ParamKey] = &[
    param!(mix::CROSSFADE, "law"),
    param!(mix::MIXER, "mute1"),
    param!(mix::MIXER, "mute2"),
    param!(mix::MIXER, "mute3"),
    param!(mix::MIXER, "mute4"),
    param!(mix::STEREO_MIXER, "mute1"),
    param!(mix::STEREO_MIXER, "mute2"),
    param!(mix::STEREO_MIXER, "mute3"),
    param!(mix::STEREO_MIXER, "mute4"),
];

/// The mix set's part of [`super::SWITCHES`].
pub(super) const SWITCHES: &[ParamKey] = &[
    param!(mix::MIXER, "mute1"),
    param!(mix::MIXER, "mute2"),
    param!(mix::MIXER, "mute3"),
    param!(mix::MIXER, "mute4"),
    param!(mix::STEREO_MIXER, "mute1"),
    param!(mix::STEREO_MIXER, "mute2"),
    param!(mix::STEREO_MIXER, "mute3"),
    param!(mix::STEREO_MIXER, "mute4"),
];
