//! Bassoon (MT-ACOUS-04). See docs/design/wind-instruments.md.

use super::*;
use wind::bassoon::{Bassoon, Settings};

/// The controls in inspector order. Octave is in the inspector alone.
const PARAMS: [ParamSpec; 9] = [
    reed_pressure(0.54),
    control(
        "bocal",
        "Bocal",
        "Millimetres added to the curved tube between the reed and bore. Pull it out to \
            lower the note, especially on high keys.",
        "mm",
        [-15.0, 15.0],
        0.0,
    )
    .smooth(GLIDE)
    .signed(),
    control(
        "vent",
        "Vent",
        "How far the vent opens on the next attack. On A3 through C4 and D4, open it \
            further to hear less of the lower octave. Other notes ignore it.",
        "",
        [0.0, 1.0],
        1.0,
    )
    .percent(),
    share(
        "lip_cushion",
        "Lip cushion",
        "How far the lips cushion the reed. A softer edge takes less air and the blades \
            close sooner.",
        0.5,
    ),
    control(
        "vibrato",
        "Vibrato",
        "How far the player rocks the pitch either way in cents. The movement grows \
            after the attack.",
        "cents",
        [0.0, 26.0],
        3.4,
    )
    .smooth(GLIDE),
    TECHNIQUE,
    LENGTH,
    SEED,
    OCTAVE,
];

/// Number of continuous controls.
const KNOBS: usize = 4;
const PRESSURE: usize = param_index!(BASSOON, "pressure");
const BOCAL: usize = param_index!(BASSOON, "bocal");
const VENT: usize = param_index!(BASSOON, "vent");
const LIP_CUSHION: usize = param_index!(BASSOON, "lip_cushion");
const VIBRATO: usize = param_index!(BASSOON, "vibrato");

/// The air gauge and the movement of the player on this instrument.
static FACE: FaceSpec = face(
    |_| picture::drawing(WindKind::Bassoon),
    |_| 0.0,
    &["pressure", "vent"],
    false,
);

/// Bassoon, one player for each key.
pub static BASSOON: ModuleDescriptor = ModuleDescriptor {
    id: "core.acoustic.bassoon",
    version: 1,
    name: "Bassoon",
    category: "Acoustic",
    family: Family::Sources,
    description: "A low double reed with a curved bocal. Vent selected attacks to start in the \
            upper register or cushion the reed with the lips as the note grows.",
    inputs: &INPUTS,
    outputs: &OUTPUTS,
    params: &PARAMS,
    role: ModuleRole::Dsp(Source::<Bassoon, { PARAMS.len() }, KNOBS>::create),
    panel: Panel::new(
        25,
        12,
        &[
            Widget::face(0, 0, 25, 6, &FACE),
            Widget::select(0, 6, "technique").wide(12),
            Widget::two_way(12, 6, "breath_length").wide(8),
            Widget::number(20, 6, "seed"),
            Widget::knob(0, 9, "pressure").wide(5),
            Widget::knob(5, 9, "bocal").wide(4),
            Widget::knob(9, 9, "vent").captioned("Vent next attack").wide(6),
            Widget::knob(15, 9, "lip_cushion").wide(5),
            Widget::knob(20, 9, "vibrato").wide(5),
        ],
    ),
    displays: &DISPLAYS,
    data: &[],
    roles: &[],
};

/// One stream per voice. The model splits it among the player's movements.
pub(crate) const BASSOON_STREAMS: Streams = Streams::of(&BASSOON, 1);

/// Translate the patch controls to the instrument's physical quantities.
#[inline]
fn settings(p: &[f32]) -> Settings {
    Settings {
        pressure: p[PRESSURE],
        bocal: p[BOCAL],
        vent: p[VENT],
        cushion: p[LIP_CUSHION],
        vibrato: p[VIBRATO],
    }
}

impl Instrument<KNOBS> for Bassoon {
    player!(BASSOON, BASSOON_STREAMS, [PRESSURE, BOCAL, LIP_CUSHION, VIBRATO]);

    #[inline]
    fn sound(&mut self, p: &[f32], play: &Play) -> f32 {
        self.tick(&settings(p), play)
    }

    fn action(&self, p: &[f32]) -> Action {
        Action::new([58.27, 587.33], self.vent()).reed(settings(p).closing(), 0.30)
    }
}
