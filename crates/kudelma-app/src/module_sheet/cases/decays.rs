//! The cells of modules that show how a sound fades.

use super::{
    Case,
    Set::{Choice, Number},
};

/// Every mode, both ends of the two times, the light at three moments of one
/// run, the edge of increased contrast where the glow has detail that it leaves
/// out, and the zooms at which the picture gets simpler.
pub(super) const REVERB: &[Case] = &[
    Case::of("Room", &[("mode", Choice("Room")), ("decay", Number(0.8))]),
    Case::of("Plate", &[("mode", Choice("Plate"))]),
    Case::of("Cloud, 20 s", &[("mode", Choice("Cloud")), ("decay", Number(20.0))]),
    Case::of("Spring, 6 s", &[("mode", Choice("Spring")), ("decay", Number(6.0))]),
    Case::of(
        "Shimmer, octave up",
        &[
            ("mode", Choice("Shimmer")),
            ("decay", Number(6.0)),
            ("shimmer", Number(0.6)),
        ],
    ),
    Case::of("Shortest", &[("decay", Number(0.1)), ("pre_delay", Number(0.0))]),
    Case::of("Shortest, late", &[("decay", Number(0.1)), ("pre_delay", Number(0.25))]),
    Case::of("Longest, late", &[("decay", Number(60.0)), ("pre_delay", Number(0.25))]),
    Case::of(
        "All damped, rough",
        &[
            ("decay", Number(10.0)),
            ("damping", Number(1.0)),
            ("diffusion", Number(0.0)),
        ],
    ),
    Case::of("Light, early", &[]).driven_for(0.4),
    Case::of("Light, middle", &[]).driven_for(1.2),
    Case::of("Light, late", &[]).driven_for(2.2),
    Case::of("Edge, rough", &[("decay", Number(6.0)), ("diffusion", Number(0.0))]).more_contrast(),
    Case::of("Edge, Spring", &[("mode", Choice("Spring")), ("decay", Number(6.0))]).more_contrast(),
    Case::of(
        "Edge, all Shimmer",
        &[
            ("mode", Choice("Shimmer")),
            ("decay", Number(6.0)),
            ("shimmer", Number(1.0)),
        ],
    )
    .more_contrast(),
    Case::of("At 82%", &[]).zoomed(0.82),
    Case::of("At 54%", &[]).zoomed(0.54),
    Case::of("At 34%", &[]).zoomed(0.34),
];
