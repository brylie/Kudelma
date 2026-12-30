//! Duduk (MT-ACOUS-04). See docs/design/wind-instruments.md.

use super::*;
use wind::duduk::{Duduk, Settings};

/// The controls in inspector order. Octave is in the inspector alone.
const PARAMS: [ParamSpec; 9] = [
    reed_pressure(0.54),
    fraction(
        "bridle",
        "Bridle",
        "Reed opening set by the band around the blades. A wider opening lowers the \
            pitch and spends more air.",
        [0.1, 0.9],
        0.5,
    ),
    control(
        "lip_bend",
        "Lip bend",
        "How far the lips bend the note up or down in cents, before the finger moves.",
        "cents",
        [-120.0, 200.0],
        0.0,
    )
    .smooth(GLIDE)
    .signed(),
    share(
        "hole_cover",
        "Hole cover",
        "How far a finger covers the tone hole. Full cover lowers the pitch a whole \
            tone. Half cover lets more air through.",
        0.0,
    ),
    control(
        "lip_vibrato",
        "Lip vibrato",
        "How far the lips rock the note in cents. Set it to 0 for a steady dam under a \
            moving part.",
        "cents",
        [0.0, 38.0],
        1.6,
    )
    .smooth(GLIDE),
    TECHNIQUE,
    LENGTH,
    SEED,
    OCTAVE,
];

/// Number of continuous controls.
const KNOBS: usize = 5;
const PRESSURE: usize = param_index!(DUDUK, "pressure");
const BRIDLE: usize = param_index!(DUDUK, "bridle");
const LIP_BEND: usize = param_index!(DUDUK, "lip_bend");
const HOLE_COVER: usize = param_index!(DUDUK, "hole_cover");
const LIP_VIBRATO: usize = param_index!(DUDUK, "lip_vibrato");

/// The air gauge and the movement of the player on this instrument.
static FACE: FaceSpec = face(
    |_| picture::drawing(WindKind::Duduk),
    |p| p[HOLE_COVER],
    &["pressure", "hole_cover"],
    true,
);

/// Duduk, one player for each key.
pub static DUDUK: ModuleDescriptor = ModuleDescriptor {
    id: "core.acoustic.duduk",
    version: 1,
    name: "Duduk",
    category: "Acoustic",
    family: Family::Sources,
    description: "An Armenian duduk in A with a wide double reed on a cylindrical bore. Bend \
            with the lips, change the bridle or cover a tone hole.",
    inputs: &INPUTS,
    outputs: &OUTPUTS,
    params: &PARAMS,
    role: ModuleRole::Dsp(Source::<Duduk, { PARAMS.len() }, KNOBS>::create),
    panel: Panel::new(
        25,
        12,
        &[
            Widget::face(0, 0, 25, 6, &FACE),
            Widget::select(0, 6, "technique").wide(12),
            Widget::two_way(12, 6, "breath_length").wide(8),
            Widget::number(20, 6, "seed"),
            Widget::knob(0, 9, "pressure").wide(5),
            Widget::knob(5, 9, "bridle").wide(4),
            Widget::knob(9, 9, "lip_bend").wide(5),
            Widget::knob(14, 9, "hole_cover").wide(5),
            Widget::knob(19, 9, "lip_vibrato").wide(6),
        ],
    ),
    displays: &picture::DUDUK_DISPLAYS,
    data: &[],
    roles: &[],
};

/// One stream per voice. The model splits it among the player's movements.
pub(crate) const DUDUK_STREAMS: Streams = Streams::of(&DUDUK, 1);

/// Translate the patch controls to the instrument's physical quantities.
#[inline]
fn settings(p: &[f32]) -> Settings {
    Settings {
        pressure: p[PRESSURE],
        bridle: p[BRIDLE],
        lip_bend: p[LIP_BEND],
        hole_cover: p[HOLE_COVER],
        lip_vibrato: p[LIP_VIBRATO],
    }
}

impl Instrument<KNOBS> for Duduk {
    player!(
        DUDUK,
        DUDUK_STREAMS,
        [PRESSURE, BRIDLE, LIP_BEND, HOLE_COVER, LIP_VIBRATO]
    );

    #[inline]
    fn sound(&mut self, p: &[f32], play: &Play) -> f32 {
        self.tick(&settings(p), play)
    }

    fn action(&self, p: &[f32]) -> Action {
        Action::new([185.0, 493.88], p[HOLE_COVER])
            .reed(settings(p).closing(), 0.28)
            .bent(settings(p).bend_cents())
    }
}
