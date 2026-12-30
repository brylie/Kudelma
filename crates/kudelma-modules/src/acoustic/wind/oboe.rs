//! Oboe (MT-ACOUS-04). See docs/design/wind-instruments.md.

use super::*;
use wind::oboe::{Oboe, Settings};

/// The controls in inspector order. Octave is in the inspector alone.
const PARAMS: [ParamSpec; 8] = [
    reed_pressure(0.52),
    fraction(
        "blade_gap",
        "Blade gap",
        "The gap at rest between the two blades. A wider gap takes more pressure to close.",
        [0.1, 0.9],
        0.5,
    ),
    share(
        "reed_roll",
        "Reed roll",
        "Roll the reed under the lips. Below the middle the note bends down. Above it \
            the note bends up.",
        0.5,
    ),
    control(
        "vibrato",
        "Vibrato",
        "How far the player rocks the pitch either way in cents. The movement grows \
            after the attack.",
        "cents",
        [0.0, 36.0],
        1.3,
    )
    .smooth(GLIDE),
    TECHNIQUE,
    LENGTH,
    SEED,
    OCTAVE,
];

/// Number of continuous controls.
const KNOBS: usize = 4;
const PRESSURE: usize = param_index!(OBOE, "pressure");
const BLADE_GAP: usize = param_index!(OBOE, "blade_gap");
const REED_ROLL: usize = param_index!(OBOE, "reed_roll");
const VIBRATO: usize = param_index!(OBOE, "vibrato");

/// The air gauge and the movement of the player on this instrument.
static FACE: FaceSpec = face(
    |_| picture::drawing(WindKind::Oboe),
    |p| p[BLADE_GAP],
    &["pressure", "blade_gap"],
    false,
);

/// Oboe, one player for each key.
pub static OBOE: ModuleDescriptor = ModuleDescriptor {
    id: "core.acoustic.oboe",
    version: 1,
    name: "Oboe",
    category: "Acoustic",
    family: Family::Sources,
    description: "A double reed on a narrow cone. Press the blades together with air or roll the \
            reed under the lips to bend a note.",
    inputs: &INPUTS,
    outputs: &OUTPUTS,
    params: &PARAMS,
    role: ModuleRole::Dsp(Source::<Oboe, { PARAMS.len() }, KNOBS>::create),
    panel: Panel::new(
        22,
        12,
        &[
            Widget::face(0, 0, 22, 6, &FACE),
            Widget::select(0, 6, "technique").wide(9),
            Widget::two_way(9, 6, "breath_length").wide(8),
            Widget::number(17, 6, "seed"),
            Widget::knob(0, 9, "pressure").wide(5),
            Widget::knob(5, 9, "blade_gap").wide(6),
            Widget::knob(11, 9, "reed_roll").wide(6),
            Widget::knob(17, 9, "vibrato").wide(5),
        ],
    ),
    displays: &DISPLAYS,
    data: &[],
    roles: &[],
};

/// One stream per voice. The model splits it among the player's movements.
pub(crate) const OBOE_STREAMS: Streams = Streams::of(&OBOE, 1);

/// Translate the patch controls to the instrument's physical quantities.
#[inline]
fn settings(p: &[f32]) -> Settings {
    Settings {
        pressure: p[PRESSURE],
        gap: p[BLADE_GAP],
        roll: p[REED_ROLL],
        vibrato: p[VIBRATO],
    }
}

impl Instrument<KNOBS> for Oboe {
    player!(OBOE, OBOE_STREAMS, [PRESSURE, BLADE_GAP, REED_ROLL, VIBRATO]);

    #[inline]
    fn sound(&mut self, p: &[f32], play: &Play) -> f32 {
        self.tick(&settings(p), play)
    }

    fn action(&self, p: &[f32]) -> Action {
        Action::new(
            [233.08, 1661.22],
            p[BLADE_GAP] * (1.0 - self.breath().pressure / settings(p).closing()).max(0.0),
        )
        .reed(settings(p).closing(), 0.29)
    }
}
