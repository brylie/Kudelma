//! The cases of the stereo field face (module-faces.md, The stereo field
//! face).

use super::{Case, Set::Number};

/// Pan's cases: at rest, a mono sound to the right, the same with a cable
/// that moves it, and a balanced stereo sound at an end.
pub(super) const PAN: &[Case] = &[
    Case::of("At rest", &[]),
    Case::of("A mono sound at R 20%", &[("pan", Number(0.2))]).playing("in", [0.5, 0.5]),
    Case::of("The same, moved by a cable to R 80%", &[("pan", Number(0.2))])
        .playing("in", [0.5, 0.5])
        .holding("pan", 0.6),
    Case::of("Hard left", &[("pan", Number(-1.0))]).playing("in", [0.5, 0.5]),
];

/// Width's cases: at rest, as it came in, wide, narrow, and a mono sound.
pub(super) const WIDTH: &[Case] = &[
    Case::of("At rest", &[]),
    Case::of("A stereo sound at 120%", &[("width", Number(1.2))]).playing("in", [0.7, 0.2]),
    Case::of("At 200%", &[("width", Number(2.0))]).playing("in", [0.7, 0.2]),
    Case::of("At 0%: mono", &[("width", Number(0.0))]).playing("in", [0.7, 0.2]),
    Case::of("A mono sound at 0%", &[("width", Number(0.0))]).playing("in", [0.5, 0.5]),
    Case::of("A mono sound at 30%", &[("width", Number(0.3))]).playing("in", [0.5, 0.5]),
    Case::of("A mono sound at 100%", &[]).playing("in", [0.5, 0.5]),
    Case::of("A mono sound at 200%", &[("width", Number(2.0))]).playing("in", [0.5, 0.5]),
    Case::of("A mono sound at 30%, the handle focused", &[("width", Number(0.3))])
        .playing("in", [0.5, 0.5])
        .focused("width"),
];
