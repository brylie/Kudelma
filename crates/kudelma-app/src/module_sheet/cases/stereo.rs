//! The cases of the modules whose level or stereo parts show in a port row
//! (module-faces.md, Mute's meter, The mid and side meter).

use super::{Case, Set::Number};

/// Mute's cases: a cable in the gate decides, against the button's own value
/// both times, so the picture shows that the button shows what sounds. Then a
/// sound that plays, and the same sound muted, whose meter is dark.
pub(super) const MUTE: &[Case] = &[
    Case::of("Gate high over a button that is off", &[("mute", Number(0.0))]).holding("gate", 1.0),
    Case::of("Gate low over a button that is on", &[("mute", Number(1.0))]).holding("gate", 0.0),
    Case::of("Playing at \u{2212}12 dB", &[]).playing("in", [0.25, 0.25]),
    Case::of("The same sound, muted", &[("mute", Number(1.0))]).playing("in", [0.25, 0.25]),
];

/// Mid/Side Split's cases: a mono sound, a wide one, and one on one side only.
pub(super) const MID_SIDE_SPLIT: &[Case] = &[
    Case::of("Mono: no side", &[]).playing("in", [0.5, 0.5]),
    Case::of("Louder on the left", &[]).playing("in", [0.7, 0.5]),
    Case::of("On the left only", &[]).playing("in", [0.7, 0.0]),
];

/// Mid/Side Join's cases: a mid part alone, a side part alone, and both.
pub(super) const MID_SIDE_JOIN: &[Case] = &[
    Case::of("A mid part only: mono", &[]).playing("mid", [0.5, 0.5]),
    Case::of("A side part only", &[]).playing("side", [0.5, 0.5]),
    Case::of("Both parts", &[])
        .playing("mid", [0.5, 0.5])
        .holding("side", 0.05),
];
