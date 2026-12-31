//! The cases of the modules whose faces draw what the module publishes
//! (telemetry.md, Module read-outs): the Resonant Body, Stutter, Repeater,
//! Gate Shaper, the Clock, Clock Quantise, and the Oscillator's copies.

use super::Case;
use super::Set::{Choice, Number};

/// The Resonant Body's tones: struck, with no Damping, 32 of them, each
/// other body, and Decay at both ends (module-faces.md,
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
    Case::of("10 ms", &[("decay", Number(0.01))]).driven(),
    Case::of("30 s, the knob focused", &[("decay", Number(30.0))]).control("decay"),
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
    Case::of("10 ms", &[("length", Number(0.01))]),
    Case::of("2 s, the knob focused", &[("length", Number(2.0))]).control("length"),
];

/// The Oscillator's cases: Pulse with Width moved, and at its end; and the
/// icons of its shapes (ADR-0110), in the open list, beside its longest word
/// at the default zoom, and with an LFO on Shape, where they stay at the set
/// one. The sheet draws each shape by itself. Width hides on all but
/// Pulse. Then its copies: a few, one part way in, all, the ends of Detune
/// and Drift, and Pulse, which has the most controls (module-faces.md, The
/// copies strip).
pub(super) const OSCILLATOR: &[Case] = &[
    Case::of(
        "Pulse, Width 25%",
        &[("shape", Choice("Pulse")), ("width", Number(0.25))],
    ),
    Case::of(
        "Pulse, Width focused",
        &[("shape", Choice("Pulse")), ("width", Number(0.99))],
    )
    .control("width"),
    Case::of("Shape list open, on Saw", &[("shape", Choice("Saw"))]).opened("shape"),
    Case::of("Triangle at the default zoom, 82%", &[("shape", Choice("Triangle"))])
        .zoomed(kudelma_canvas::DEFAULT_ZOOM),
    Case::of("Saw, with an LFO on Shape", &[("shape", Choice("Saw"))]).assigned("shape"),
    Case::of("Unison 2, on Saw", &[("shape", Choice("Saw")), ("unison", Number(2.0))]).played(),
    Case::of(
        "Unison 3.4: the fourth copy part way in",
        &[("shape", Choice("Saw")), ("unison", Number(3.4))],
    )
    .played(),
    Case::of("Unison 8", &[("shape", Choice("Saw")), ("unison", Number(8.0))]).played(),
    Case::of(
        "Unison 8, with increased contrast",
        &[("shape", Choice("Saw")), ("unison", Number(8.0))],
    )
    .played()
    .more_contrast(),
    Case::of(
        "Unison 7, Drift 0: still bands, no cloud",
        &[("unison", Number(7.0)), ("drift", Number(0.0))],
    )
    .played(),
    Case::of(
        "Unison 8, Drift speed 50: no ripples",
        &[("unison", Number(8.0)), ("drift_speed", Number(50.0))],
    )
    .played(),
    Case::of(
        "Unison 7, Detune 0, Drift 0",
        &[("unison", Number(7.0)), ("detune", Number(0.0)), ("drift", Number(0.0))],
    )
    .played(),
    Case::of(
        "Unison 7, Detune 100, Drift 1",
        &[
            ("unison", Number(7.0)),
            ("detune", Number(100.0)),
            ("drift", Number(1.0)),
        ],
    )
    .played(),
    Case::of(
        "Unison 7, Stereo 1, on Pulse",
        &[
            ("shape", Choice("Pulse")),
            ("unison", Number(7.0)),
            ("stereo", Number(1.0)),
        ],
    )
    .played(),
    Case::of(
        "Unison 7, a chord: the copies of voice 1",
        &[("shape", Choice("Saw")), ("unison", Number(7.0))],
    )
    .chorded("Major 7")
    .played(),
    Case::of("Unison set to 1, raised by an LFO", &[]).assigned("unison"),
    Case::of("Unison 7 at the readable zoom", &[("unison", Number(7.0))])
        .played()
        .zoomed(kudelma_canvas::READABLE_ZOOM),
];

/// Repeater's repeats: a burst with more than the face draws, one repeat
/// alone, notes, a share of the time between gates, close and slow repeats,
/// and a cable on Time (module-faces.md, Repeater's repeats).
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
        "Burst, one repeat",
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
    Case::of("30 ms", &[("time", Number(0.03))]).driven(),
    Case::of("2 s", &[("time", Number(2.0))]),
    Case::of("An LFO on Time", &[]).assigned("time"),
];

/// Gate Shaper's gate: long, with a delay, a share of the time between
/// gates, as long as the gate that came in, in notes, short and late,
/// and with a cable on Length (module-faces.md, Gate Shaper's gate).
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
        "A short gate, late",
        &[
            ("length", Number(0.02)),
            ("delay_mode", Choice("Seconds")),
            ("delay", Number(0.4)),
        ],
    ),
    Case::of("An LFO on Length", &[("length", Number(0.19))]).assigned("length"),
];

/// The Clock's pulses: swung, fast, slower than a bar, over three bars, with
/// no swing to set, and with a cable on Width (module-faces.md, The Clock's
/// pulses).
pub(super) const CLOCK: &[Case] = &[
    Case::of("Note focused on 4 bars dotted", &[("note", Choice("4 bars dotted"))]).control("note"),
    Case::of("Note focused on 4 bars triplet", &[("note", Choice("4 bars triplet"))]).control("note"),
    Case::of("1/8, Swing 62%", &[("note", Choice("1/8")), ("swing", Number(0.62))]).driven(),
    Case::of("1/32", &[("note", Choice("1/32"))]).driven(),
    Case::of("4 bars", &[("note", Choice("4 bars"))]).driven_for(3.0),
    Case::of("1/4 dotted: three bars", &[("note", Choice("1/4 dotted"))]).driven(),
    Case::of("1/32 dotted: three bars", &[("note", Choice("1/32 dotted"))]).driven(),
    Case::of(
        "1/16 triplet, Swing 62%: no room for the length",
        &[("note", Choice("1/16 triplet")), ("swing", Number(0.62))],
    ),
    Case::of("An LFO on Width", &[]).assigned("width"),
];

/// Euclidean Rhythm on Clock with a cable there, where it counts. Its Source:
/// Clock cell has no cable, so that one follows the song
/// (cables-set-a-choice.md, rule 12).
pub(super) const EUCLID: &[Case] =
    &[Case::of("Clock, before the first clock", &[("source", Choice("Clock"))]).holding("clock", 0.0)];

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
    Case::of(
        "Clock, with nothing in Clock: it follows the song",
        &[("source", Choice("Clock"))],
    )
    .swept("trigger"),
    Case::of("Clock, before the first clock", &[("source", Choice("Clock"))])
        .swept("trigger")
        .holding("clock", 0.0),
];
