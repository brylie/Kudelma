//! The Amplifier's cases: its level curve at rest, at each response, with a
//! dot for each voice, and while Gain moves (module-faces.md, The level
//! curve in a port row).

use super::Case;
use super::Set::{Choice, Number};
use kudelma_canvas::READABLE_ZOOM;

/// The Amplifier's cases. Four voices play at levels 0, 0.3, 0.6, and 0.9,
/// so three of them have a dot.
pub(super) const AMPLIFIER: &[Case] = &[
    Case::of("Linear", &[]),
    Case::of("Exponential", &[("response", Choice("Exponential"))]),
    Case::of("One note at level 0.5", &[]).holding("level", 0.5),
    Case::of("Three notes, Exponential", &[("response", Choice("Exponential"))]).of_voices(4.0),
    Case::of("Three notes, Linear", &[]).of_voices(4.0),
    Case::of("Gain +6 dB, level 1", &[("gain", Number(2.0))]).holding("level", 1.0),
    Case::of("Gain \u{2212}\u{221e} dB", &[("gain", Number(0.0))]),
    Case::of("Level 1.5, past the right edge", &[]).holding("level", 1.5),
    Case::of("Gain moved by an LFO, level 0.7", &[("gain", Number(0.7))])
        .holding("level", 0.7)
        .assigned("gain"),
    Case::of("Exponential, small", &[("response", Choice("Exponential"))])
        .holding("level", 0.8)
        .zoomed(READABLE_ZOOM),
];
