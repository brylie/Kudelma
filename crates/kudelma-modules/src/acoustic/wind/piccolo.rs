//! Piccolo (MT-ACOUS-05). See docs/design/wind-instruments.md.

use super::*;
use wind::piccolo::{Piccolo, Settings};

/// The controls in inspector order. Octave is in the inspector alone.
const PARAMS: [ParamSpec; 8] = [
    share(
        "pressure",
        "Pressure",
        "How hard to blow. Focused lips need less pressure to reach the upper register.",
        0.58,
    ),
    share(
        "lip_focus",
        "Lip focus",
        "How tightly the lips focus the jet. Narrow lips reach the octave at a lower pressure.",
        0.55,
    ),
    pair(
        "bore",
        "Bore",
        "The shape inside the pipe. Straight gives more of the third harmonic and less \
            of the second.",
        &["Tapered", "Straight"],
    ),
    share(
        "breath_noise",
        "Breath noise",
        "How much of the air crossing the lip plate reaches the listener as hiss.",
        0.16,
    ),
    TECHNIQUE,
    LENGTH,
    SEED,
    OCTAVE,
];

/// Number of continuous controls.
const KNOBS: usize = 3;
const PRESSURE: usize = param_index!(PICCOLO, "pressure");
const LIP_FOCUS: usize = param_index!(PICCOLO, "lip_focus");
const BORE: usize = param_index!(PICCOLO, "bore");
const BREATH_NOISE: usize = param_index!(PICCOLO, "breath_noise");

/// The air gauge and the movement of the player on this instrument.
static FACE: FaceSpec = face(
    |_| picture::drawing(WindKind::Piccolo),
    |p| p[LIP_FOCUS],
    &["pressure", "lip_focus"],
    false,
);

/// Piccolo, one player for each key.
pub static PICCOLO: ModuleDescriptor = ModuleDescriptor {
    id: "core.acoustic.piccolo",
    version: 1,
    name: "Piccolo",
    category: "Acoustic",
    family: Family::Sources,
    description: "A small high flute with a tapered or straight bore. Focus the air with the \
            lips to reach the second register.",
    inputs: &INPUTS,
    outputs: &OUTPUTS,
    params: &PARAMS,
    role: ModuleRole::Dsp(Source::<Piccolo, { PARAMS.len() }, KNOBS>::create),
    panel: Panel::new(
        26,
        12,
        &[
            Widget::face(0, 0, 26, 6, &FACE),
            Widget::select(0, 6, "technique").wide(6),
            Widget::two_way(6, 6, "breath_length").wide(8),
            Widget::two_way(14, 6, "bore").wide(7),
            Widget::number(21, 6, "seed"),
            Widget::knob(0, 9, "pressure").wide(7),
            Widget::knob(7, 9, "lip_focus").wide(9),
            Widget::knob(16, 9, "breath_noise").wide(10),
        ],
    ),
    displays: &DISPLAYS,
    data: &[],
    roles: &[],
};

/// One stream per voice. The model splits it among the player's movements.
pub(crate) const PICCOLO_STREAMS: Streams = Streams::of(&PICCOLO, 1);

/// Translate the patch controls to the instrument's physical quantities.
#[inline]
fn settings(p: &[f32]) -> Settings {
    Settings {
        pressure: p[PRESSURE],
        focus: p[LIP_FOCUS],
        straight: p[BORE] >= 0.5,
        breath_noise: p[BREATH_NOISE],
    }
}

impl Instrument<KNOBS> for Piccolo {
    player!(PICCOLO, PICCOLO_STREAMS, [PRESSURE, LIP_FOCUS, BREATH_NOISE]);

    #[inline]
    fn sound(&mut self, p: &[f32], play: &Play) -> f32 {
        self.tick(&settings(p), play)
    }

    fn action(&self, p: &[f32]) -> Action {
        Action::new([587.33, 4186.01], p[LIP_FOCUS])
    }
}
