//! The cases of the filters' still curves (module-faces.md, Where a filter
//! starts to sing; Multimode Filter's responses; Biquad's curve).

use super::Set::{Choice, Number};
use super::{Case, E5};

/// The Ladder under, at, and over the Resonance it sings from, on the slope
/// that never does, and with Key track and Drive.
pub(super) const LADDER: &[Case] = &[
    Case::of("Resonance 0.98, silent: it can sing", &[("resonance", Number(0.98))]),
    Case::of("Resonance 0.98, struck: it sings", &[("resonance", Number(0.98))]).driven(),
    Case::of("A cable moves Cutoff", &[("resonance", Number(0.98))])
        .holding("cutoff", 0.15)
        .played(),
    Case::of("Singing, the handle hovered: no mark", &[("resonance", Number(0.98))])
        .driven()
        .hovered("cutoff"),
    Case::of(
        "Resonance 0.80, Drive 60%",
        &[("resonance", Number(0.8)), ("drive", Number(0.6))],
    ),
    Case::of(
        "12 dB slope, Resonance 1: never sings",
        &[("slope", Choice("12 dB")), ("resonance", Number(1.0))],
    ),
    Case::of("Key track on, E5 in Pitch, 82%", &[("key_track", Number(1.0))])
        .holding("pitch", E5)
        .played()
        .zoomed(0.82),
];

/// Gentle Filter's crossing in the middle and near an end, and with Key track.
pub(super) const GENTLE: &[Case] = &[
    Case::of("Cutoff 100 Hz, the handle hovered", &[("cutoff", Number(100.0))]).hovered("cutoff"),
    Case::of("Key track on, E5 in Pitch, 100%", &[("key_track", Number(1.0))])
        .holding("pitch", E5)
        .played()
        .zoomed(1.0),
];

/// Biquad's curve: a low-pass with a peak, and a cable that bends it.
pub(super) const BIQUAD: &[Case] = &[
    Case::of(
        "A low-pass at 1 kHz with a peak",
        &[
            ("forward0", Number(0.0041)),
            ("forward1", Number(0.0082)),
            ("forward2", Number(0.0041)),
            ("back1", Number(-1.9364)),
            ("back2", Number(0.9529)),
        ],
    ),
    Case::of("Forward 1 at -1", &[("forward1", Number(-1.0))]),
];

/// Formant's peaks, moved by a cable.
pub(super) const FORMANT: &[Case] = &[Case::of("A cable moves Centre", &[]).holding("centre", 0.1).played()];
