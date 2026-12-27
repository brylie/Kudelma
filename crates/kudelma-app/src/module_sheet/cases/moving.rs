//! The cases of the response curves that move by themselves (module-faces.md,
//! A curve that moves by itself): the Phaser and Low-Pass Gate.

use super::Case;
use super::Set::{Choice, Number};

/// The Phaser's sweep: with both sides apart and together, its most and
/// fewest notches, Feedback at both ends, and its handle.
pub(super) const PHASER: &[Case] = &[
    Case::of("Sweeping, the default", &[]).driven(),
    Case::of("Stereo offset 0: one line", &[("stereo_offset", Number(0.0))]).driven(),
    Case::of(
        "12 stages, 6 notches",
        &[("stages", Choice("12")), ("feedback", Number(0.0))],
    ),
    Case::of("Feedback -90%", &[("feedback", Number(-0.9))]),
    Case::of(
        "Mix 100%: no notches",
        &[("mix", Number(1.0)), ("feedback", Number(0.0))],
    ),
    Case::of("Notes, the handle focused", &[("rate_mode", Choice("Notes"))]).focused("centre"),
];

/// Low-Pass Gate held open, struck, and in its two other modes.
pub(super) const LOW_PASS_GATE: &[Case] = &[
    Case::of("Closed, struck", &[("decay", Number(2.0))]).driven(),
    Case::of(
        "Open 50%, Resonance 0.6",
        &[("open", Number(0.5)), ("resonance", Number(0.6))],
    ),
    Case::of(
        "Filter only, 40%",
        &[("mode", Choice("Filter only")), ("open", Number(0.4))],
    )
    .hovered("open"),
    Case::of(
        "Amplifier only, 40%",
        &[("mode", Choice("Amplifier only")), ("open", Number(0.4))],
    )
    .focused("open"),
];
