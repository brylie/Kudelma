//! The cases of the bodies that a mallet strikes: Bars and drums.

use super::Case;
use super::Set::{Choice, Number};

/// The six instruments of Bars at rest, two of them while they swing, the
/// softest and the hardest mallet, and the tube half shut,
/// moved, and shut (module-faces.md, The body form, A struck bar). Velocity is held:
/// the test sources' velocity is often 0 where a strike at a new pitch replaces
/// the ring, which would show a silenced bar under the name.
pub(super) const BARS: &[Case] = &[
    Case::of("Struck: marimba", &[("instrument", Choice("Marimba"))])
        .driven()
        .holding("velocity", 0.8),
    Case::of("Plucked: kalimba", &[("instrument", Choice("Kalimba"))])
        .driven()
        .holding("velocity", 0.8),
    Case::of("Xylophone", &[("instrument", Choice("Xylophone"))]),
    Case::of("Vibraphone", &[("instrument", Choice("Vibraphone"))]),
    Case::of("Glockenspiel", &[("instrument", Choice("Glockenspiel"))]),
    Case::of("Celesta", &[("instrument", Choice("Celesta"))]),
    Case::of("Kalimba", &[("instrument", Choice("Kalimba"))]),
    Case::of("The softest mallet", &[("hardness", Number(0.0))]),
    Case::of("The hardest mallet", &[("hardness", Number(1.0))]),
    Case::of("Struck at the end", &[("position", Number(0.0))]),
    Case::of(
        "Vibraphone, Resonator at 50%",
        &[("instrument", Choice("Vibraphone")), ("resonator", Number(0.5))],
    ),
    Case::of(
        "Vibraphone, Resonator moved by an LFO",
        &[("instrument", Choice("Vibraphone")), ("resonator", Number(0.5))],
    )
    .assigned("resonator"),
    Case::of("Marimba, Resonator at 0%", &[("resonator", Number(0.0))]),
];

/// How long a drum's case plays, in seconds: a little past the stroke at one
/// second, while the skin still swings wide.
const STROKE: f32 = 1.02;

/// A short envelope and a softened attack on every drum.
pub(super) const HITS: &[Case] = &[
    Case::of("Short hit", &[("decay", Number(0.06))])
        .driven_for(STROKE)
        .holding("velocity", 0.9),
    Case::of("Soft attack", &[("attack", Number(0.025)), ("decay", Number(0.35))])
        .driven_for(STROKE)
        .holding("velocity", 0.8),
];
