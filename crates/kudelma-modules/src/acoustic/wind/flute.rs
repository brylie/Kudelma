//! Flute (MT-ACOUS-05). See docs/design/wind-instruments.md.

use super::*;
use wind::flute::{Flute, Settings};

/// The controls in inspector order. Octave is in the inspector alone.
const PARAMS: [ParamSpec; 9] = [
    share(
        "pressure",
        "Pressure",
        "How hard to blow across the hole. Strong air can take the note up an octave.",
        0.6,
    ),
    share(
        "jet_angle",
        "Jet angle",
        "Where the jet meets the edge. Moving it across the hole changes the balance of \
            even and odd harmonics.",
        0.5,
    ),
    share(
        "lip_opening",
        "Lip opening",
        "How wide the lips open. A wider jet uses more air.",
        0.5,
    ),
    share(
        "breath_noise",
        "Breath noise",
        "How much of the air crossing the lip plate reaches the listener as hiss.",
        0.2,
    ),
    share(
        "breath_vibrato",
        "Breath vibrato",
        "Depth of the pulse in the breath. The pitch and upper harmonics move together. \
            At 0 the player holds a straight note.",
        0.0,
    ),
    TECHNIQUE,
    LENGTH,
    SEED,
    OCTAVE,
];

/// Number of continuous controls.
const KNOBS: usize = 5;
const PRESSURE: usize = param_index!(FLUTE, "pressure");
const JET_ANGLE: usize = param_index!(FLUTE, "jet_angle");
const LIP_OPENING: usize = param_index!(FLUTE, "lip_opening");
const BREATH_NOISE: usize = param_index!(FLUTE, "breath_noise");
const BREATH_VIBRATO: usize = param_index!(FLUTE, "breath_vibrato");

/// The air gauge and the movement of the player on this instrument.
static FACE: FaceSpec = face(
    |_| picture::drawing(WindKind::Flute),
    |p| p[JET_ANGLE],
    &["pressure", "jet_angle"],
    false,
);

/// Flute, one player for each key.
pub static FLUTE: ModuleDescriptor = ModuleDescriptor {
    id: "core.acoustic.flute",
    version: 1,
    name: "Flute",
    category: "Acoustic",
    family: Family::Sources,
    description: "A transverse flute. Aim a jet across the lip plate to change the balance of \
            harmonics, then pulse the breath or rise an octave.",
    inputs: &INPUTS,
    outputs: &OUTPUTS,
    params: &PARAMS,
    role: ModuleRole::Dsp(Source::<Flute, { PARAMS.len() }, KNOBS>::create),
    panel: Panel::new(
        25,
        12,
        &[
            Widget::face(0, 0, 25, 6, &FACE),
            Widget::select(0, 6, "technique").wide(12),
            Widget::two_way(12, 6, "breath_length").wide(8),
            Widget::number(20, 6, "seed"),
            Widget::knob(0, 9, "pressure").wide(5),
            Widget::knob(5, 9, "jet_angle").wide(4),
            Widget::knob(9, 9, "lip_opening").wide(5),
            Widget::knob(14, 9, "breath_noise").wide(5),
            Widget::knob(19, 9, "breath_vibrato").wide(6),
        ],
    ),
    displays: &DISPLAYS,
    data: &[],
    roles: &[],
};

/// One stream per voice. The model splits it among the player's movements.
pub(crate) const FLUTE_STREAMS: Streams = Streams::of(&FLUTE, 1);

/// Translate the patch controls to the instrument's physical quantities.
#[inline]
fn settings(p: &[f32]) -> Settings {
    Settings {
        pressure: p[PRESSURE],
        angle: p[JET_ANGLE],
        lip_opening: p[LIP_OPENING],
        breath_noise: p[BREATH_NOISE],
        breath_vibrato: p[BREATH_VIBRATO],
    }
}

impl Instrument<KNOBS> for Flute {
    player!(
        FLUTE,
        FLUTE_STREAMS,
        [PRESSURE, JET_ANGLE, LIP_OPENING, BREATH_NOISE, BREATH_VIBRATO]
    );

    #[inline]
    fn sound(&mut self, p: &[f32], play: &Play) -> f32 {
        self.tick(&settings(p), play)
    }

    fn action(&self, p: &[f32]) -> Action {
        Action::new([246.94, 2093.0], p[JET_ANGLE])
    }
}
