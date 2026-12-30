//! Ocarina (MT-ACOUS-05). See docs/design/wind-instruments.md.

use super::*;
use wind::ocarina::{Ocarina, Settings};

/// The controls in inspector order. Octave is in the inspector alone.
const PARAMS: [ParamSpec; 10] = [
    share(
        "pressure",
        "Pressure",
        "How hard to blow. More pressure raises the note a little without a register jump.",
        0.5,
    ),
    fraction(
        "area_covered",
        "Area covered",
        "How much of the open area a finger covers. Less open area lowers the pitch.",
        [0.0, 0.25],
        0.0,
    ),
    fraction(
        "finger_vibrato",
        "Finger vibrato",
        "How much more of the opening a finger covers on each dip, about five times a second.",
        [0.0, 0.06],
        0.0,
    ),
    pair(
        "vessel",
        "Vessel",
        "Size and colour of the hollow body. Standard suits A4 to D flat 6. Small suits \
            B flat 5 to B6.",
        &["Standard", "Small"],
    ),
    share(
        "wind_noise",
        "Wind noise",
        "How much of the hiss around the jet reaches the listener.",
        0.18,
    ),
    share(
        "breath_movement",
        "Breath movement",
        "How far the flow of air varies on its own. Raise it for a more uneven held note.",
        0.5,
    ),
    TECHNIQUE,
    LENGTH,
    SEED,
    OCTAVE,
];

/// Number of continuous controls.
const KNOBS: usize = 5;
const PRESSURE: usize = param_index!(OCARINA, "pressure");
const AREA_COVERED: usize = param_index!(OCARINA, "area_covered");
const FINGER_VIBRATO: usize = param_index!(OCARINA, "finger_vibrato");
const VESSEL: usize = param_index!(OCARINA, "vessel");
const WIND_NOISE: usize = param_index!(OCARINA, "wind_noise");
const BREATH_MOVEMENT: usize = param_index!(OCARINA, "breath_movement");

/// The air gauge and the movement of the player on this instrument.
static FACE: FaceSpec = face(
    |_| picture::drawing(WindKind::Ocarina),
    |p| p[AREA_COVERED] / 0.25,
    &["pressure", "area_covered"],
    false,
);

/// Ocarina, one player for each key.
pub static OCARINA: ModuleDescriptor = ModuleDescriptor {
    id: "core.acoustic.ocarina",
    version: 1,
    name: "Ocarina",
    category: "Acoustic",
    family: Family::Sources,
    description: "A vessel flute with one main resonance. Dip the pitch with a finger or vary \
            the air without jumping an octave.",
    inputs: &INPUTS,
    outputs: &OUTPUTS,
    params: &PARAMS,
    role: ModuleRole::Dsp(Source::<Ocarina, { PARAMS.len() }, KNOBS>::create),
    panel: Panel::new(
        28,
        12,
        &[
            Widget::face(0, 0, 28, 6, &FACE),
            Widget::select(0, 6, "technique").wide(8),
            Widget::two_way(8, 6, "breath_length").wide(8),
            Widget::two_way(16, 6, "vessel").wide(7),
            Widget::number(23, 6, "seed"),
            Widget::knob(0, 9, "pressure").wide(5),
            Widget::knob(5, 9, "area_covered").wide(6),
            Widget::knob(11, 9, "finger_vibrato").wide(6),
            Widget::knob(17, 9, "wind_noise").wide(5),
            Widget::knob(22, 9, "breath_movement").wide(6),
        ],
    ),
    displays: &DISPLAYS,
    data: &[],
    roles: &[],
};

/// One stream per voice. The model splits it among the player's movements.
pub(crate) const OCARINA_STREAMS: Streams = Streams::of(&OCARINA, 1);

/// Translate the patch controls to the instrument's physical quantities.
#[inline]
fn settings(p: &[f32]) -> Settings {
    Settings {
        pressure: p[PRESSURE],
        area_covered: p[AREA_COVERED],
        finger_vibrato: p[FINGER_VIBRATO],
        small: p[VESSEL] >= 0.5,
        wind_noise: p[WIND_NOISE],
        breath_movement: p[BREATH_MOVEMENT],
    }
}

impl Instrument<KNOBS> for Ocarina {
    player!(
        OCARINA,
        OCARINA_STREAMS,
        [PRESSURE, AREA_COVERED, FINGER_VIBRATO, WIND_NOISE, BREATH_MOVEMENT]
    );

    #[inline]
    fn sound(&mut self, p: &[f32], play: &Play) -> f32 {
        self.tick(&settings(p), play)
    }

    fn action(&self, p: &[f32]) -> Action {
        Action::new(
            if p[VESSEL] >= 0.5 {
                [932.33, 1975.53]
            } else {
                [440.0, 1108.73]
            },
            self.covered() / 0.25,
        )
    }
}
