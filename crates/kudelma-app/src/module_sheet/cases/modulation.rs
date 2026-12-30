//! The cases of the Envelope, the Function Generator, Random, the Envelope Follower, and
//! the Slope Detector.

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
    // The first rise starts from 0, so its dot is under the line.
    Case::of(
        "In held at 0.5, a rise from 0",
        &[("loop", Choice("On")), ("rise", Number(1.0)), ("fall", Number(1.0))],
    )
    .holding("in", 0.5),
    Case::of("In held at 0.5, Curve 0.6", &[("curve", Number(0.6))]).holding("in", 0.5),
    Case::of(
        "Notes, 1/4 up and 1/2 down",
        &[
            ("time_mode", Choice("Notes")),
            ("rise_note", Choice("1/4")),
            ("fall_note", Choice("1/2")),
        ],
    ),
];

/// Random's range and its spread: the values that gather in the middle, a
/// walk, a range turned over, and its two ends on one level.
pub(super) const RANDOM: &[Case] = &[
    Case::of("Centred", &[("distribution", Choice("Centred")), ("low", Number(-1.0))]).driven_for(3.0),
    Case::of("Walk with Glide", &[("mode", Choice("Walk")), ("glide", Number(0.1))]).driven_for(3.0),
    Case::of("Low over High", &[("low", Number(0.8)), ("high", Number(-0.4))]).driven_for(3.0),
    Case::of("Both ends at 0.5", &[("low", Number(0.5)), ("high", Number(0.5))]),
    Case::of("An LFO on High", &[("high", Number(0.4))]).assigned("high"),
];

/// The Envelope Follower on a struck drum: a threshold that some hits do not
/// reach, a slow release that keeps the gate high, and a filter with its
/// cutoff.
pub(super) const ENVELOPE_FOLLOWER: &[Case] = &[
    Case::of("Threshold high", &[("threshold", Number(-6.0))]).driven_for(3.0),
    Case::of("Slow release", &[("release", Number(1.0)), ("detect", Choice("RMS"))]).driven_for(3.0),
    Case::of("Low-pass", &[("filter", Choice("Low-pass")), ("cutoff", Number(80.0))]).driven_for(3.0),
    Case::of("An LFO on Threshold", &[]).assigned("threshold"),
];

/// The Slope Detector on an LFO: a threshold in its middle, one it never
/// reaches, and one at the least.
pub(super) const SLOPE: &[Case] = &[
    Case::of("Threshold 2", &[("threshold", Number(2.0))]).driven_for(3.0),
    Case::of("Threshold 50", &[("threshold", Number(50.0))]).driven_for(3.0),
    Case::of("Threshold 0.001", &[("threshold", Number(0.001))]).driven_for(3.0),
    Case::of("An LFO on Threshold", &[]).assigned("threshold"),
];

/// The Envelope's modes, its loops with the pointer on their lower level, and its parts
/// at their shortest: every stage before the release as short as it goes and a
/// 10 s release, so they all meet at the left edge, and the keys on one of no
/// length (module-faces.md, The contour form).
pub(super) const ENVELOPE: &[Case] = &[
    Case::of("Mode AD", &[("mode", Choice("AD"))]),
    Case::of("Mode AR", &[("mode", Choice("AR"))]),
    Case::of("Looping ADSR", &[("loop", Choice("On"))]),
    Case::of("Looping ADSR, the sustain hovered", &[("loop", Choice("On"))]).hovered("sustain"),
    Case::of("Looping ADSR, the sustain focused", &[("loop", Choice("On"))]).focused("sustain"),
    Case::of(
        "Looping ADSR, sustain 0",
        &[("loop", Choice("On")), ("sustain", Number(0.0))],
    ),
    Case::of(
        "Looping ADSR, sustain 0.45",
        &[("loop", Choice("On")), ("sustain", Number(0.45))],
    ),
    Case::of(
        "Looping ADSR, sustain 0.9",
        &[("loop", Choice("On")), ("sustain", Number(0.9))],
    ),
    Case::of(
        "Looping ADSR, sustain 1",
        &[("loop", Choice("On")), ("sustain", Number(1.0))],
    ),
    Case::of(
        "Looping ADSR, a slow attack, a delay, and a hold",
        &[
            ("loop", Choice("On")),
            ("delay", Number(0.05)),
            ("attack", Number(0.12)),
            ("hold", Number(0.08)),
        ],
    ),
    Case::of(
        "Looping ADSR, release 3 s",
        &[("loop", Choice("On")), ("release", Number(3.0))],
    ),
    Case::of("Looping ADSR, an LFO on Sustain", &[("loop", Choice("On"))]).assigned("sustain"),
    Case::of("Looping AD", &[("mode", Choice("AD")), ("loop", Choice("On"))]),
    // The gate is high for 125 ms, so a round of 60 ms is in its second time.
    Case::of(
        "Looping ADSR, playing, second round",
        &[
            ("loop", Choice("On")),
            ("attack", Number(0.01)),
            ("decay", Number(0.05)),
        ],
    )
    .driven(),
    Case::of("Delay and hold", &[("delay", Number(0.1)), ("hold", Number(0.1))]),
    Case::of(
        "Every stage short, release 10 s",
        &[
            ("delay", Number(0.0)),
            ("attack", Number(0.0005)),
            ("hold", Number(0.0)),
            ("decay", Number(0.0005)),
            ("release", Number(10.0)),
        ],
    ),
    Case::of(
        "Every stage short, the decay hovered",
        &[
            ("delay", Number(0.0)),
            ("attack", Number(0.0005)),
            ("hold", Number(0.0)),
            ("decay", Number(0.0005)),
            ("release", Number(10.0)),
        ],
    )
    .hovered("decay"),
    Case::of("Hold 0 ms, with the keys", &[("hold", Number(0.0))]).focused("hold"),
    Case::of("Hold 200 ms", &[("hold", Number(0.2))]),
    Case::of(
        "Attack and decay as short as they go",
        &[("attack", Number(0.0005)), ("decay", Number(0.0005))],
    ),
    Case::of(
        "Decay under hold: sustain 1",
        &[
            ("hold", Number(0.1)),
            ("decay", Number(0.0005)),
            ("sustain", Number(1.0)),
        ],
    ),
    Case::of(
        "Attack, hold, and decay on one point: sustain 1",
        &[("decay", Number(0.0005)), ("sustain", Number(1.0))],
    ),
    Case::of("Playing", &[]).driven(),
    Case::of(
        "Attack 100 ms, armed for MIDI learn and focused",
        &[("attack", Number(0.1))],
    )
    .armed("attack")
    .control("attack"),
];
