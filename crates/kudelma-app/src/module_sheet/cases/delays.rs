//! The cases of the Delay and the Simple Delay.

use super::Case;
use super::Set::{Choice, Number};

/// The Delay's cases: the taps face's combinations (module-faces.md, The
/// taps face, Acceptance criteria).
pub(super) const DELAY: &[Case] = &[
    Case::of(
        "Tape, feedback 50%",
        &[("mode", Choice("Tape")), ("feedback", Number(0.5))],
    ),
    Case::of(
        "4 taps, feedback 25%",
        &[("taps", Number(4.0)), ("feedback", Number(0.25))],
    ),
    Case::of(
        "Notes, 2 bars dotted at 30 BPM: held at 16.0 s, the band from an LFO on Note",
        &[("time_mode", Choice("Notes")), ("note", Choice("2 bars dotted"))],
    )
    .at(30.0)
    .assigned("note"),
    Case::of(
        "Notes, 4 bars at 60 BPM: 16.0 s, past the end of the axis",
        &[("time_mode", Choice("Notes")), ("note", Choice("4 bars"))],
    )
    .at(60.0),
    Case::of(
        "1 ms, feedback 99%",
        &[("time", Number(0.001)), ("feedback", Number(0.99))],
    ),
    Case::of(
        "Reverse, feedback 50%",
        &[("mode", Choice("Reverse")), ("feedback", Number(0.5))],
    ),
    Case::of(
        "Reverse, the hollow mark hovered",
        &[("mode", Choice("Reverse")), ("feedback", Number(0.5))],
    )
    .hovered("feedback"),
    Case::of(
        "Shimmer, the hollow mark focused",
        &[("mode", Choice("Shimmer")), ("feedback", Number(0.5))],
    )
    .focused("feedback"),
    Case::of("Ping-pong Off", &[("spread", Number(0.0))]),
    Case::of("60 BPM", &[]).at(60.0),
    Case::of("180 BPM", &[]).at(180.0),
    Case::of(
        "Diffuse, 4 taps, 10 ms: held at the floor",
        &[
            ("mode", Choice("Diffuse")),
            ("taps", Number(4.0)),
            ("time", Number(0.010)),
        ],
    ),
];

/// The Simple Delay's cases: the ends of its time and the middle, a note at
/// the tempo, a note held at 2 s, and the longest words.
pub(super) const DELAY_LINE: &[Case] = &[
    Case::of("Time 1.0 ms", &[("time", Number(0.001))]),
    Case::of("Time 200 ms", &[("time", Number(0.2))]),
    Case::of("Time 2.0 s", &[("time", Number(2.0))]),
    Case::of("Notes, 1/8 dotted", &[("time_mode", Choice("Notes"))]),
    Case::of(
        "Notes, 1/16 triplet at High quality",
        &[
            ("time_mode", Choice("Notes")),
            ("note", Choice("1/16 triplet")),
            ("quality", Choice("High")),
        ],
    ),
    Case::of(
        "Notes, 4 bars triplet at 40 BPM: held at 2.0 s",
        &[("time_mode", Choice("Notes")), ("note", Choice("4 bars triplet"))],
    )
    .at(40.0),
];
