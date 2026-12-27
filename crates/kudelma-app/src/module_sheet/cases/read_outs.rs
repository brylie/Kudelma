//! The cases of the modules whose faces draw what the module publishes
//! (telemetry.md, Module read-outs): the Resonant Body, Stutter, Repeater,
//! Gate Shaper, the Clock, and Clock Quantise.

use super::Case;
use super::Set::{Choice, Number};

/// The Resonant Body's tones: struck, with no Damping, 32 of them, each
/// other body, and Decay's handle at both ends of its way (module-faces.md,
/// The response curve's stems form).
pub(super) const RESONANT_BODY: &[Case] = &[
    Case::of("Struck, the default", &[]).driven(),
    Case::of(
        "Struck, Damping 0: every bar meets the line",
        &[("damping", Number(0.0))],
    )
    .driven(),
    Case::of(
        "32 tones, two octaves down, 200 ms",
        &[
            ("modes", Number(32.0)),
            ("octave", Number(-2.0)),
            ("decay", Number(0.2)),
            ("damping", Number(0.1)),
        ],
    ),
    Case::of("Bar", &[("body", Choice("Bar"))]),
    Case::of("Membrane", &[("body", Choice("Membrane"))]),
    Case::of("10 ms, the handle hovered", &[("decay", Number(0.01))]).hovered("decay"),
    Case::of("30 s, the handle focused", &[("decay", Number(30.0))]).focused("decay"),
];

/// Stutter's slice: caught and going round, backwards, at the end of its
/// axis, in notes, and halted (module-faces.md, The slice form).
pub(super) const STUTTER: &[Case] = &[
    Case::of("Repeating, 125 ms", &[("length", Number(0.125))])
        .driven()
        .holding("repeat", 1.0),
    Case::of(
        "Repeating backwards, 200 ms: at the end of its axis",
        &[("length", Number(0.2)), ("reverse", Number(1.0))],
    )
    .driven()
    .holding("repeat", 1.0),
    Case::of(
        "Notes, 1/8, listening",
        &[("time_mode", Choice("Notes")), ("note", Choice("1/8"))],
    )
    .driven()
    .holding("repeat", 0.0),
    Case::of("10 ms, the handle hovered", &[("length", Number(0.01))]).hovered("length"),
    Case::of("2 s, the handle focused", &[("length", Number(2.0))]).focused("length"),
];

/// Repeater's repeats: a burst with more than the face draws, one repeat
/// alone, notes, a share of the time between gates, close repeats, and the
/// handle in reach (module-faces.md, Repeater's repeats).
pub(super) const REPEATER: &[Case] = &[
    Case::of(
        "Burst, 64 repeats: the ninth box fades",
        &[
            ("mode", Choice("Burst")),
            ("count", Number(64.0)),
            ("time", Number(0.05)),
        ],
    )
    .driven(),
    Case::of(
        "Burst, one repeat: no handle",
        &[("mode", Choice("Burst")), ("count", Number(1.0))],
    )
    .driven(),
    Case::of(
        "Notes, 1/32",
        &[("time_mode", Choice("Notes")), ("note", Choice("1/32"))],
    )
    .driven(),
    Case::of(
        "Fit, 3 in a step",
        &[
            ("mode", Choice("Burst")),
            ("time_mode", Choice("Fit")),
            ("count", Number(3.0)),
        ],
    )
    .driven_for(4.0),
    Case::of(
        "Fit, 64 in a step",
        &[
            ("mode", Choice("Burst")),
            ("time_mode", Choice("Fit")),
            ("count", Number(64.0)),
        ],
    )
    .driven_for(4.0),
    Case::of("Fit, measuring", &[("time_mode", Choice("Fit"))]),
    Case::of("30 ms, the handle hovered", &[("time", Number(0.03))])
        .driven()
        .hovered("time"),
    Case::of("2 s, the handle focused", &[("time", Number(2.0))]).focused("time"),
    Case::of("An LFO on Time", &[]).assigned("time"),
];

/// Gate Shaper's gate: long, with a delay, a share of the time between
/// gates, as long as the gate that came in, in notes, and with its handles
/// in reach (module-faces.md, Gate Shaper's gate).
pub(super) const GATE_SHAPER: &[Case] = &[
    Case::of(
        "Delay 100 ms, Length 190 ms",
        &[
            ("length", Number(0.19)),
            ("delay_mode", Choice("Seconds")),
            ("delay", Number(0.1)),
        ],
    )
    .driven(),
    Case::of(
        "Percent, 50%",
        &[("length_mode", Choice("Percent")), ("percent", Number(0.5))],
    )
    .driven_for(4.0),
    Case::of("Percent, measuring", &[("length_mode", Choice("Percent"))]),
    Case::of("As long as the input", &[("length_mode", Choice("From input"))]).driven(),
    Case::of(
        "Notes, 1/8 long and 1/16 late",
        &[
            ("length_mode", Choice("Notes")),
            ("note", Choice("1/8")),
            ("delay_mode", Choice("Notes")),
            ("delay_note", Choice("1/16")),
        ],
    )
    .driven(),
    Case::of(
        "A short gate, late: Delay hovered",
        &[
            ("length", Number(0.02)),
            ("delay_mode", Choice("Seconds")),
            ("delay", Number(0.4)),
        ],
    )
    .hovered("delay"),
    Case::of("Length focused", &[("length", Number(0.19))]).focused("length"),
    Case::of("An LFO on Length", &[("length", Number(0.19))]).assigned("length"),
];

/// The Clock's pulses: swung, fast, slower than a bar, over three bars, with
/// no swing to set, and with its handles in reach (module-faces.md, The
/// Clock's pulses).
pub(super) const CLOCK: &[Case] = &[
    Case::of("Note focused on 4 bars dotted", &[("note", Choice("4 bars dotted"))]).control("note"),
    Case::of("Note focused on 4 bars triplet", &[("note", Choice("4 bars triplet"))]).control("note"),
    Case::of("1/8, Swing 62%", &[("note", Choice("1/8")), ("swing", Number(0.62))]).driven(),
    Case::of("1/32: no handles", &[("note", Choice("1/32"))]).driven(),
    Case::of("4 bars", &[("note", Choice("4 bars"))]).driven_for(3.0),
    Case::of("1/4 dotted: three bars", &[("note", Choice("1/4 dotted"))]).driven(),
    Case::of("1/32 dotted: three bars", &[("note", Choice("1/32 dotted"))]).driven(),
    Case::of(
        "1/16 triplet, Swing 62%: no room for the length",
        &[("note", Choice("1/16 triplet")), ("swing", Number(0.62))],
    ),
    Case::of(
        "1/8, Width hovered",
        &[("note", Choice("1/8")), ("swing", Number(0.62))],
    )
    .hovered("width"),
    Case::of("Swing focused", &[("swing", Number(0.7))]).focused("swing"),
    Case::of("An LFO on Width", &[]).assigned("width"),
];

/// Clock Quantise's wait, in each source (module-faces.md, Clock Quantise's
/// wait).
pub(super) const QUANTISE: &[Case] = &[
    Case::of("Notes, 1 bar", &[]).swept("trigger"),
    Case::of("Notes, 4 bars", &[("note", Choice("4 bars"))]).swept("trigger"),
    Case::of("Notes, 1/8", &[("note", Choice("1/8"))]).swept("trigger"),
    Case::of("Notes, 1/4: it waited and went out", &[("note", Choice("1/4"))])
        .swept("trigger")
        .lasting(1.65),
    Case::of("Phase, 4 steps", &[("source", Choice("Phase")), ("steps", Number(4.0))]).driven(),
    Case::of("Phase, 1 step: went out", &[("source", Choice("Phase"))]).driven_for(4.0),
    Case::of("Clock, before the first clock", &[("source", Choice("Clock"))]).swept("trigger"),
];
