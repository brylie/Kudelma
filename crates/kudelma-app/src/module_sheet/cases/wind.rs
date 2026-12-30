//! Held keys for each wind instrument. The two shared cases show the
//! choice that dims when a cable leads, and the pause at the last tenth.

use super::{
    Case, Set,
    Set::{Choice, Number},
};

/// Take a picture of this key with only Gate and Pitch connected.
const fn note(label: &'static str, midi: f32, values: &'static [(&'static str, Set)]) -> Case {
    Case::of(label, values)
        .holding("gate", 1.0)
        .and_holding("pitch", (midi - 60.0) / 120.0)
        .played()
        .lasting(0.35)
}

/// An outside leader in the middle of a breath.
const LED: Case = Case::of("A cable leads", &[])
    .holding("gate", 1.0)
    .and_holding("lungs", 0.5)
    .played();
/// The leader stops to breathe in before the next cycle.
const INHALE: Case = Case::of("Breathing in", &[])
    .holding("gate", 1.0)
    .and_holding("lungs", 0.95)
    .played();

/// Bassoon with its own playing controls.
pub(super) const BASSOON: &[Case] = &[
    note("Vent on A3", 57.0, &[("vent", Number(1.0))]).lasting(0.025),
    note("Without the vent on A3", 57.0, &[("vent", Number(0.0))]).lasting(0.025),
    LED,
    INHALE,
];

/// Bass Clarinet with its own playing controls.
pub(super) const BASS_CLARINET: &[Case] = &[
    note("Low E2", 40.0, &[("brightness", Number(0.66))]),
    note("Quiet attack on G4", 67.0, &[("technique", Choice("Soft"))]),
    note("Overblown", 52.0, &[("pressure", Number(1.1))]),
    LED,
    INHALE,
];

/// Clarinet with its own playing controls.
pub(super) const CLARINET: &[Case] = &[
    note("Reed shut", 60.0, &[("pressure", Number(1.1))]),
    note("Open reed on D3", 50.0, &[("reed_opening", Number(0.9))]),
    note("Below the threshold", 64.0, &[("pressure", Number(0.1))]),
    LED,
    INHALE,
];

/// Duduk with its own playing controls.
pub(super) const DUDUK: &[Case] = &[
    note("Dam on A3", 57.0, &[("breath_length", Choice("Endless"))]),
    note("Whole tone down", 62.0, &[("hole_cover", Number(1.0))]),
    note("Bend up", 64.0, &[("lip_bend", Number(200.0))]),
    LED,
    INHALE,
];

/// Flute with its own playing controls.
pub(super) const FLUTE: &[Case] = &[
    note("Turn the jet in", 60.0, &[("jet_angle", Number(0.04))]),
    note("Turn it out", 69.0, &[("jet_angle", Number(0.98))]),
    LED,
    INHALE,
];

/// Horn with its own playing controls.
pub(super) const HORN: &[Case] = &[
    note("Hand in the bell", 53.0, &[("hand", Number(1.0))]),
    note("Bell open", 60.0, &[("cuivre", Number(0.9))]),
    LED,
    INHALE,
];

/// Oboe with its own playing controls.
pub(super) const OBOE: &[Case] = &[
    note("Blades closed", 69.0, &[("pressure", Number(1.1))]),
    note("Blades apart", 67.0, &[("blade_gap", Number(0.9))]),
    LED,
    INHALE,
];

/// Ocarina with its own playing controls.
pub(super) const OCARINA: &[Case] = &[
    note("A finger moves", 76.0, &[("finger_vibrato", Number(0.06))]),
    note("Small vessel", 84.0, &[("vessel", Choice("Small"))]),
    LED,
    INHALE,
];

/// Pan Flute with its own playing controls.
pub(super) const PAN_FLUTE: &[Case] = &[
    note("The pipe tilts away", 69.0, &[("tilt_away", Number(1.0))]),
    note("Air across the rim", 65.0, &[("percussive_air", Number(1.0))]),
    LED,
    INHALE,
];

/// Piccolo with its own playing controls.
pub(super) const PICCOLO: &[Case] = &[
    note("A flat 6", 92.0, &[("bore", Choice("Straight"))]),
    note("G7 with the lips narrowed", 103.0, &[("lip_focus", Number(0.95))]),
    LED,
    INHALE,
];

/// Soprano Recorder with its own playing controls.
pub(super) const SOPRANO_RECORDER: &[Case] = &[
    note("The thumb lifts", 79.0, &[("thumb_leak", Number(1.0))]),
    note("Closed on C5", 72.0, &[("thumb_leak", Number(0.0))]),
    LED,
    INHALE,
];

/// Trombone with its own playing controls.
pub(super) const TROMBONE: &[Case] = &[
    note("Slide out", 58.0, &[("slide_travel", Number(620.0))]),
    note("Trigger down", 58.0, &[("f_trigger", Number(1.0))]),
    LED,
    INHALE,
];
