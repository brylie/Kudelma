//! Trombone (MT-ACOUS-06). See docs/design/wind-instruments.md.

use super::*;
use wind::trombone::{Settings, Trombone};

/// The controls in inspector order. Octave is in the inspector alone.
const PARAMS: [ParamSpec; 9] = [
    share(
        "pressure",
        "Pressure",
        "How hard to blow into the mouthpiece. A firm stroke fills the bell sooner and \
            brings out the upper harmonics.",
        0.6,
    ),
    control(
        "slide_travel",
        "Slide travel",
        "How far the slide travels from the keyed pitch, in millimetres. Each arm adds \
            that length to the air column.",
        "mm",
        [0.0, 620.0],
        0.0,
    )
    .smooth(GLIDE)
    .reads_zero_as("Key pitch"),
    LIP_SLUR_CONTROL,
    share(
        "f_trigger",
        "F trigger",
        "How far the trigger opens the F attachment. Fully down it lowers the keyed \
            note by a fourth with the slide in.",
        0.0,
    )
    .reads_zero_as("Key pitch"),
    share(
        "plunger",
        "Plunger",
        "How far the plunger closes over the bell. Move it while playing to shape the \
            upper harmonics.",
        0.0,
    ),
    TECHNIQUE,
    LENGTH,
    SEED,
    OCTAVE,
];

/// Number of continuous controls.
const KNOBS: usize = 5;
const PRESSURE: usize = param_index!(TROMBONE, "pressure");
const SLIDE_TRAVEL: usize = param_index!(TROMBONE, "slide_travel");
const LIP_SLUR: usize = param_index!(TROMBONE, "lip_slur");
const F_TRIGGER: usize = param_index!(TROMBONE, "f_trigger");
const PLUNGER: usize = param_index!(TROMBONE, "plunger");

/// The air gauge and the movement of the player on this instrument.
static FACE: FaceSpec = face(
    |_| picture::drawing(WindKind::Trombone),
    |p| p[SLIDE_TRAVEL] / 620.0,
    &["pressure", "slide_travel"],
    false,
);

/// Trombone, one player for each key.
pub static TROMBONE: ModuleDescriptor = ModuleDescriptor {
    id: "core.acoustic.trombone",
    version: 1,
    name: "Trombone",
    category: "Acoustic",
    family: Family::Sources,
    description: "A tenor trombone. Slide between pitches, add the F attachment and open or \
            close a plunger over the bell.",
    inputs: &INPUTS,
    outputs: &OUTPUTS,
    params: &PARAMS,
    role: ModuleRole::Dsp(Source::<Trombone, { PARAMS.len() }, KNOBS>::create),
    panel: Panel::new(
        27,
        12,
        &[
            Widget::face(0, 0, 27, 6, &FACE),
            Widget::select(0, 6, "technique").wide(14),
            Widget::two_way(14, 6, "breath_length").wide(8),
            Widget::number(22, 6, "seed"),
            Widget::knob(0, 9, "pressure").wide(5),
            Widget::fader_horizontal(5, 9, "slide_travel").wide(9),
            Widget::knob(14, 9, "lip_slur").wide(4),
            Widget::knob(18, 9, "f_trigger").wide(5),
            Widget::knob(23, 9, "plunger").wide(4),
        ],
    ),
    displays: &DISPLAYS,
    data: &[],
    roles: &[],
};

/// One stream per voice. The model splits it among the player's movements.
pub(crate) const TROMBONE_STREAMS: Streams = Streams::of(&TROMBONE, 1);

/// Translate the patch controls to the instrument's physical quantities.
#[inline]
fn settings(p: &[f32]) -> Settings {
    Settings {
        pressure: p[PRESSURE],
        slide: p[SLIDE_TRAVEL],
        lip_slur: p[LIP_SLUR],
        trigger: p[F_TRIGGER],
        plunger: p[PLUNGER],
    }
}

impl Instrument<KNOBS> for Trombone {
    player!(
        TROMBONE,
        TROMBONE_STREAMS,
        [PRESSURE, SLIDE_TRAVEL, LIP_SLUR, F_TRIGGER, PLUNGER]
    );

    #[inline]
    fn sound(&mut self, p: &[f32], play: &Play) -> f32 {
        self.tick(&settings(p), play)
    }

    fn action(&self, p: &[f32]) -> Action {
        Action::new([82.41, 523.25], p[SLIDE_TRAVEL] / 620.0)
    }
}
