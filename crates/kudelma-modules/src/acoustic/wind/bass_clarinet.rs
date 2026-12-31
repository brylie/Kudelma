//! Bass Clarinet (MT-ACOUS-04). See docs/design/wind-instruments.md.

use super::*;
use wind::reed::{BassClarinet, Settings};

/// The controls in inspector order. Octave is in the inspector alone.
const PARAMS: [ParamSpec; 8] = [
    reed_pressure(0.5),
    fraction(
        "reed_opening",
        "Reed opening",
        "The gap at rest. A wider opening passes more air and shortens the breath.",
        [0.15, 0.9],
        0.49,
    ),
    share(
        "breath_noise",
        "Breath noise",
        "How much air you hear around the note as it passes the reed.",
        0.1,
    ),
    share(
        "brightness",
        "Brightness",
        "How far the upper harmonics carry through the bore and bell. Move it while \
            holding a note.",
        0.5,
    ),
    TECHNIQUE,
    LENGTH,
    SEED,
    OCTAVE,
];

/// Number of continuous controls.
const KNOBS: usize = 4;
const PRESSURE: usize = param_index!(BASS_CLARINET, "pressure");
const REED_OPENING: usize = param_index!(BASS_CLARINET, "reed_opening");
const BREATH_NOISE: usize = param_index!(BASS_CLARINET, "breath_noise");
const BRIGHTNESS: usize = param_index!(BASS_CLARINET, "brightness");

/// The air gauge and the movement of the player on this instrument.
static FACE: FaceSpec = face(
    |_| picture::drawing(WindKind::BassClarinet),
    |p| p[REED_OPENING],
    &["pressure", "reed_opening"],
    false,
);

/// Bass Clarinet, one player for each key.
pub static BASS_CLARINET: ModuleDescriptor = ModuleDescriptor {
    id: "core.acoustic.bass-clarinet",
    version: 1,
    name: "Bass Clarinet",
    category: "Acoustic",
    family: Family::Sources,
    description: "A bass clarinet with a long tube that takes time to fill. Low notes settle \
            from slightly sharp and the third harmonic can lead.",
    inputs: &INPUTS,
    outputs: &OUTPUTS,
    params: &PARAMS,
    role: ModuleRole::Dsp(Source::<BassClarinet, { PARAMS.len() }, KNOBS>::create),
    panel: Panel::new(
        22,
        12,
        &[
            Widget::face(0, 0, 22, 6, &FACE),
            Widget::select(0, 6, "technique").wide(9),
            Widget::two_way(9, 6, "breath_length").wide(8),
            Widget::number(17, 6, "seed"),
            Widget::knob(0, 9, "pressure").wide(5),
            Widget::knob(5, 9, "reed_opening").wide(6),
            Widget::knob(11, 9, "breath_noise").wide(6),
            Widget::knob(17, 9, "brightness").wide(5),
        ],
    ),
    displays: &DISPLAYS,
    data: &[],
    roles: &[],
};

/// One stream per voice. The model splits it among the player's movements.
pub(crate) const BASS_CLARINET_STREAMS: Streams = Streams::of(&BASS_CLARINET, 1);

/// Translate the patch controls to the instrument's physical quantities.
#[inline]
fn settings(p: &[f32]) -> Settings {
    Settings {
        pressure: p[PRESSURE],
        opening: p[REED_OPENING],
        breath_noise: p[BREATH_NOISE],
        brightness: p[BRIGHTNESS],
    }
}

impl Instrument<KNOBS> for BassClarinet {
    player!(
        BASS_CLARINET,
        BASS_CLARINET_STREAMS,
        [PRESSURE, REED_OPENING, BREATH_NOISE, BRIGHTNESS]
    );

    #[inline]
    fn sound(&mut self, p: &[f32], play: &Play) -> f32 {
        self.tick(&settings(p), play)
    }

    fn action(&self, p: &[f32]) -> Action {
        Action::new(
            [69.3, 466.16],
            p[REED_OPENING] * (1.0 - self.breath().pressure).max(0.0),
        )
        .reed(1.0, 1.0 / 3.0)
    }
}
