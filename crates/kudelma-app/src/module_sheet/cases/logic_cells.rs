//! The cases of the logic modules whose picture is a time trace.

use super::Case;
use super::Set::{Choice, Number};

/// Compare's cases (p1-modules.md, Compare): the level set by Threshold
/// alone, drawn solid and dim; the level live, B plus Threshold, dashed,
/// with a cable in B; Window with Width shown; and a negative Threshold
/// with its hold zone.
pub(super) const COMPARE: &[Case] = &[
    Case::of("Threshold 0.5, no cable in B, A at 0.3", &[("threshold", Number(0.5))]).holding("a", 0.3),
    Case::of("Threshold 0.5 over a cable in B, driven", &[("threshold", Number(0.5))]).driven(),
    Case::of(
        "Window round Threshold 0.5, Width 0.2, A at 0.4",
        &[
            ("mode", Choice("Window")),
            ("threshold", Number(0.5)),
            ("width", Number(0.2)),
        ],
    )
    .holding("a", 0.4),
    Case::of(
        "Above, Threshold −0.25, Hysteresis 0.1, A at 0",
        &[("threshold", Number(-0.25)), ("hysteresis", Number(0.1))],
    )
    .holding("a", 0.0),
];
