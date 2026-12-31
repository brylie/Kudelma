//! Tuba (MT-ACOUS-06). See docs/design/wind-instruments.md.

use super::*;
use wind::tuba::{Settings, Tuba};

/// The controls in inspector order. The panel groups the playing movements.
const PARAMS: [ParamSpec; 9] = [
    share(
        "pressure",
        "Pressure",
        "How hard to blow. Higher pressure brings out the upper harmonics and uses more \
                air.",
        0.6,
    ),
    LIP_SLUR_CONTROL,
    share(
        "first_valve",
        "First valve",
        "Press fully to lower the open note a whole tone. With the fourth down, use the \
                long fifth instead for a full tone.",
        0.0,
    )
    .reads_zero_as("Key pitch"),
    share(
        "fourth_valve",
        "Fourth valve",
        "How far the fourth valve moves. Fully down it lowers C2 to G1. Add the long \
                fifth to reach F1.",
        0.0,
    )
    .reads_zero_as("Key pitch"),
    share(
        "long_fifth_valve",
        "Long fifth valve",
        "How far the long fifth valve moves. It adds enough tubing to lower the note a \
                whole tone with the fourth valve down.",
        0.0,
    )
    .reads_zero_as("Key pitch"),
    TECHNIQUE,
    LENGTH,
    SEED,
    OCTAVE,
];

/// Number of continuous controls.
const KNOBS: usize = 5;
const PRESSURE: usize = param_index!(TUBA, "pressure");
const LIP_SLUR: usize = param_index!(TUBA, "lip_slur");
const FIRST_VALVE: usize = param_index!(TUBA, "first_valve");
const FOURTH_VALVE: usize = param_index!(TUBA, "fourth_valve");
const LONG_FIFTH_VALVE: usize = param_index!(TUBA, "long_fifth_valve");

/// Translate the patch controls to the instrument's physical quantities.
#[inline]
fn settings(p: &[f32]) -> Settings {
    Settings {
        pressure: p[PRESSURE],
        lip_slur: p[LIP_SLUR],
        first: p[FIRST_VALVE],
        fourth: p[FOURTH_VALVE],
        fifth: p[LONG_FIFTH_VALVE],
    }
}

/// Air and the movement on the panel, in the same units as the live reading.
static FACE: FaceSpec = face(
    |_| picture::drawing(WindKind::Tuba),
    |p| 0.5 + 0.5 * p[LIP_SLUR],
    &["pressure", "lip_slur"],
    false,
);

/// Tuba, one player for each key.
pub static TUBA: ModuleDescriptor = ModuleDescriptor {
    id: "core.acoustic.tuba",
    version: 1,
    name: "Tuba",
    category: "Acoustic",
    family: Family::Sources,
    description: "A contrabass tuba in C. Slur down to the pedal or combine the fourth and long \
            fifth valves in the low register.",
    inputs: &INPUTS,
    outputs: &OUTPUTS,
    params: &PARAMS,
    role: ModuleRole::Dsp(Source::<Tuba, { PARAMS.len() }, KNOBS>::create),
    panel: Panel::new(
        28,
        12,
        &[
            Widget::face(0, 0, 28, 6, &FACE),
            Widget::select(0, 6, "technique").wide(15),
            Widget::two_way(15, 6, "breath_length").wide(8),
            Widget::number(23, 6, "seed"),
            Widget::knob(0, 9, "pressure").wide(5),
            Widget::knob(5, 9, "lip_slur").wide(5),
            Widget::knob(10, 9, "first_valve").wide(5),
            Widget::knob(15, 9, "fourth_valve").wide(6),
            Widget::knob(21, 9, "long_fifth_valve").wide(7),
        ],
    ),
    displays: &DISPLAYS,
    data: &[],
    roles: &[],
};

/// One stream per voice. The model splits it among the player's movements.
pub(crate) const TUBA_STREAMS: Streams = Streams::of(&TUBA, 1);

impl Instrument<KNOBS> for Tuba {
    player!(
        TUBA,
        TUBA_STREAMS,
        [PRESSURE, LIP_SLUR, FIRST_VALVE, FOURTH_VALVE, LONG_FIFTH_VALVE]
    );

    #[inline]
    fn sound(&mut self, p: &[f32], play: &Play) -> f32 {
        self.tick(&settings(p), play)
    }

    fn action(&self, p: &[f32]) -> Action {
        Action::new([32.7, 261.63], 0.5 + 0.5 * p[LIP_SLUR])
    }
}
