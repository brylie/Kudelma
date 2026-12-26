//! The cases of the living systems with time across: Bounce, Wandering
//! Particle, and Fractal Noise.

use super::Case;
use super::Set::Number;

/// Bounce's cases: the ball in the middle of a fall, a slow fall, both ends
/// of Keep, a cable on a setting, and each handle pointed at
/// (module-faces.md, Time across).
pub(super) const BOUNCE: &[Case] = &[
    Case::of("In the third arc", &[("fall", Number(0.5)), ("keep", Number(0.6))]).driven_for(1.9),
    Case::of("Keep at its highest", &[("fall", Number(0.2)), ("keep", Number(0.95))]).driven_for(3.0),
    Case::of("Keep at 0", &[("fall", Number(0.5)), ("keep", Number(0.0))]).driven_for(0.3),
    Case::of("The shortest fall", &[("fall", Number(0.01))]).driven_for(0.5),
    Case::of("An LFO on Keep", &[("fall", Number(0.5))])
        .driven_for(1.2)
        .assigned("keep"),
    Case::of("The pointer on Fall's handle", &[("fall", Number(0.5))])
        .driven_for(1.2)
        .hovered("fall"),
];

/// Wandering Particle's cases: a full 20 s of its path, slow and long,
/// quick and short (module-faces.md, Time across).
pub(super) const WANDERING_PARTICLE: &[Case] = &[
    Case::of("20 seconds", &[]).driven_for(24.0),
    Case::of(
        "Fast, with a long glide",
        &[("speed", Number(2.0)), ("glide", Number(2.0))],
    )
    .driven_for(24.0),
    Case::of("Fast and jittery", &[("speed", Number(8.0)), ("glide", Number(0.02))]).driven_for(24.0),
    Case::of("4 seconds after a reset", &[]).driven_for(4.0),
];

/// Fractal Noise's cases: a full past, one layer and eight, the slowest and
/// a fast Rate (module-faces.md, Time across).
pub(super) const FRACTAL_NOISE: &[Case] = &[
    Case::of("4 layers", &[]).driven_for(12.0),
    Case::of("1 layer", &[("layers", Number(1.0))]).driven_for(12.0),
    Case::of("8 layers", &[("layers", Number(8.0))]).driven_for(12.0),
    Case::of("Slow", &[("rate", Number(0.05))]).driven_for(12.0),
    Case::of("Fast", &[("rate", Number(10.0))]).driven_for(12.0),
    Case::of("3 seconds after a reset", &[]).driven_for(3.0),
];
