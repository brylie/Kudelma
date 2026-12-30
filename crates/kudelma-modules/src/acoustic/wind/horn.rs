//! Horn (MT-ACOUS-06). See docs/design/wind-instruments.md.

use super::*;
use wind::horn::{Horn, Settings};

/// The controls in inspector order. Octave is in the inspector alone.
const PARAMS: [ParamSpec; 8] = [
    share(
        "pressure",
        "Pressure",
        "How hard to blow into the mouthpiece. Firmer air gives a brighter attack and \
            spends the breath faster.",
        0.58,
    ),
    LIP_SLUR_CONTROL,
    share(
        "hand",
        "Hand",
        "How far the hand closes the bell. The note falls and softens, then gains a \
            bright edge near full closure.",
        0.0,
    ),
    share(
        "cuivre",
        "Cuivré",
        "The brassy edge of the note. Raise it for a firmer sound, even with the bell open.",
        0.22,
    ),
    TECHNIQUE,
    LENGTH,
    SEED,
    OCTAVE,
];

/// Number of continuous controls.
const KNOBS: usize = 4;
const PRESSURE: usize = param_index!(HORN, "pressure");
const LIP_SLUR: usize = param_index!(HORN, "lip_slur");
const HAND: usize = param_index!(HORN, "hand");
const CUIVRE: usize = param_index!(HORN, "cuivre");

/// The air gauge and the movement of the player on this instrument.
static FACE: FaceSpec = face(
    |_| picture::drawing(WindKind::Horn),
    |p| p[HAND],
    &["pressure", "hand"],
    false,
);

/// Horn, one player for each key.
pub static HORN: ModuleDescriptor = ModuleDescriptor {
    id: "core.acoustic.horn",
    version: 1,
    name: "Horn",
    category: "Acoustic",
    family: Family::Sources,
    description: "A French horn in F. Bring a hand into the bell to soften and lower the note, \
            then close it further to bring out the upper harmonics.",
    inputs: &INPUTS,
    outputs: &OUTPUTS,
    params: &PARAMS,
    role: ModuleRole::Dsp(Source::<Horn, { PARAMS.len() }, KNOBS>::create),
    panel: Panel::new(
        20,
        12,
        &[
            Widget::face(0, 0, 20, 6, &FACE),
            Widget::select(0, 6, "technique").wide(7),
            Widget::two_way(7, 6, "breath_length").wide(8),
            Widget::number(15, 6, "seed"),
            Widget::knob(0, 9, "pressure").wide(5),
            Widget::knob(5, 9, "lip_slur").wide(5),
            Widget::knob(10, 9, "hand").wide(5),
            Widget::knob(15, 9, "cuivre").wide(5),
        ],
    ),
    displays: &DISPLAYS,
    data: &[],
    roles: &[],
};

/// One stream per voice. The model splits it among the player's movements.
pub(crate) const HORN_STREAMS: Streams = Streams::of(&HORN, 1);

/// Translate the patch controls to the instrument's physical quantities.
#[inline]
fn settings(p: &[f32]) -> Settings {
    Settings {
        pressure: p[PRESSURE],
        lip_slur: p[LIP_SLUR],
        hand: p[HAND],
        cuivre: p[CUIVRE],
    }
}

impl Instrument<KNOBS> for Horn {
    player!(HORN, HORN_STREAMS, [PRESSURE, LIP_SLUR, HAND, CUIVRE]);

    #[inline]
    fn sound(&mut self, p: &[f32], play: &Play) -> f32 {
        self.tick(&settings(p), play)
    }

    fn action(&self, p: &[f32]) -> Action {
        Action::new([58.27, 698.46], p[HAND])
    }
}
