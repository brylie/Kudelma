//! The cases of the bodies that a mallet strikes: Bars and the Drum.

use super::Case;
use super::Set::{Choice, Number};

/// The six instruments of Bars at rest, two of them while they swing, the
/// softest and the hardest mallet, the handle in use, and the tube half shut,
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
    Case::of("Position in use", &[]).hovered("position"),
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

/// The skin struck at its rim, in its middle, and with the softest mallet, the
/// wires, a muffled bass drum, and the kick drum, all at one velocity, then the
/// softest and the hardest mallet at rest, and the handle in use.
pub(super) const DRUM: &[Case] = &[
    Case::of("Kick drum", &[("instrument", Choice("Kick drum"))])
        .driven_for(STROKE)
        .holding("velocity", 0.8),
    Case::of(
        "Muffled bass drum",
        &[("instrument", Choice("Bass drum")), ("damp", Number(0.5))],
    )
    .driven_for(STROKE)
    .holding("velocity", 0.8),
    Case::of(
        "Struck: snare drum, ringing long",
        &[("instrument", Choice("Snare drum")), ("ring", Number(3.0))],
    )
    .driven_for(STROKE)
    .holding("velocity", 0.8),
    Case::of("Struck: at the rim", &[("position", Number(0.05))])
        .driven_for(STROKE)
        .holding("velocity", 0.8),
    Case::of("Struck: in the middle", &[("position", Number(1.0))])
        .driven_for(STROKE)
        .holding("velocity", 0.8),
    Case::of("Struck: the softest mallet", &[("hardness", Number(0.0))])
        .driven_for(STROKE)
        .holding("velocity", 0.8),
    Case::of("At rest: the softest mallet", &[("hardness", Number(0.0))]),
    Case::of("At rest: the hardest mallet", &[("hardness", Number(1.0))]),
    Case::of("Position in use", &[]).hovered("position"),
];
