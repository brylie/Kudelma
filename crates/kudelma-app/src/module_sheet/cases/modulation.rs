//! The cases of the Function Generator and Random.

use super::Case;
use super::Set::{Choice, Number};

/// The Function Generator's shapes: a loop, a hold, a moved input, and
/// notes (module-faces.md, The contour form, A rise and a
/// fall).
pub(super) const FUNCTION_GENERATOR: &[Case] = &[
    Case::of("Looping", &[("loop", Choice("On")), ("rise", Number(0.1))]).played(),
    Case::of("Hold", &[("hold", Choice("On")), ("rise", Number(0.1))]),
    Case::of("Hold and Loop", &[("hold", Choice("On")), ("loop", Choice("On"))]),
    Case::of(
        "In held at -0.5, looping",
        &[("loop", Choice("On")), ("rise", Number(0.1))],
    )
    .holding("in", -0.5),
    Case::of("In held at 0.5, Curve 0.6", &[("curve", Number(0.6))]).holding("in", 0.5),
    Case::of(
        "Notes, 1/4 up and 1/2 down, the peak hovered",
        &[
            ("time_mode", Choice("Notes")),
            ("rise_note", Choice("1/4")),
            ("fall_note", Choice("1/2")),
        ],
    )
    .hovered("rise_note"),
];

/// Random's range and its spread: the values that gather in the middle, a
/// walk, a range turned over, and its two ends on one level.
pub(super) const RANDOM: &[Case] = &[
    Case::of("Centred", &[("distribution", Choice("Centred")), ("low", Number(-1.0))]).driven_for(3.0),
    Case::of("Walk with Glide", &[("mode", Choice("Walk")), ("glide", Number(0.1))]).driven_for(3.0),
    Case::of("Low over High", &[("low", Number(0.8)), ("high", Number(-0.4))]).driven_for(3.0),
    Case::of(
        "Both ends at 0.5, High hovered",
        &[("low", Number(0.5)), ("high", Number(0.5))],
    )
    .hovered("high"),
    Case::of("An LFO on High", &[("high", Number(0.4))]).assigned("high"),
];
