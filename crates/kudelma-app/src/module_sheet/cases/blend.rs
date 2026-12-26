//! The cases of the blend face and of the step answer (module-faces.md, The
//! blend face, and The step answer).

use super::{
    Case,
    Set::{Choice, Number},
};

/// Crossfade's cases: both curves, both ends, a modulated Mix, the handle with
/// the keys, and the default zoom.
pub(super) const CROSSFADE: &[Case] = &[
    Case::of("Linear, at rest", &[]),
    Case::of("Equal power", &[("curve", Choice("Equal power"))]),
    Case::of(
        "Equal power, Mix 0.8",
        &[("curve", Choice("Equal power")), ("mix", Number(0.8))],
    ),
    Case::of("Mix 0: all A", &[("mix", Number(0.0))]),
    Case::of("Mix 1: all B", &[("mix", Number(1.0))]),
    Case::of("Mix modulated", &[("mix", Number(0.3))]).assigned("mix"),
    Case::of("Mix focused", &[]).focused("mix"),
    Case::of("At the default zoom", &[]).zoomed(kudelma_canvas::DEFAULT_ZOOM),
];

/// Slew's cases: the step answer at rest, with two unlike times, at both ends
/// of the range, modulated, and with the keys, and the trace a cable brings.
pub(super) const SLEW: &[Case] = &[
    Case::of("At rest: one step", &[]),
    Case::of("Slow up, fast down", &[("rise", Number(0.4)), ("fall", Number(0.02))]),
    Case::of(
        "The shortest times",
        &[("rise", Number(0.0005)), ("fall", Number(0.0005))],
    ),
    Case::of("The longest times", &[("rise", Number(10.0)), ("fall", Number(10.0))]),
    Case::of("Rise modulated", &[]).assigned("rise"),
    Case::of("Fall focused", &[]).focused("fall"),
    Case::of("A cable in: the trace", &[("rise", Number(0.5)), ("fall", Number(0.5))]).swept("in"),
    Case::of("At the default zoom", &[]).zoomed(kudelma_canvas::DEFAULT_ZOOM),
];
