//! Soprano Recorder (MT-ACOUS-05). See docs/design/wind-instruments.md.

use super::*;
use wind::recorder::{Recorder, Settings};

/// The controls in inspector order. Octave is in the inspector alone.
const PARAMS: [ParamSpec; 8] = [
    share(
        "pressure",
        "Pressure",
        "How hard to blow through the windway. Strong air helps the octave speak.",
        0.51,
    ),
    share(
        "thumb_leak",
        "Thumb leak",
        "How far the thumb uncovers the back hole. At the starting Pressure a small \
            leak can leave the sound unchanged. Blow harder to reach the octave with less leak.",
        0.0,
    ),
    share(
        "windway_height",
        "Windway height",
        "Height of the channel guiding air towards the edge. A taller channel spends \
            more of the breath.",
        0.48,
    ),
    share(
        "tongue_hiss",
        "Tongue hiss",
        "How much air escapes in the first 40 ms of the stroke.",
        0.28,
    ),
    TECHNIQUE,
    LENGTH,
    SEED,
    OCTAVE,
];

/// Number of continuous controls.
const KNOBS: usize = 4;
const PRESSURE: usize = param_index!(SOPRANO_RECORDER, "pressure");
const THUMB_LEAK: usize = param_index!(SOPRANO_RECORDER, "thumb_leak");
const WINDWAY_HEIGHT: usize = param_index!(SOPRANO_RECORDER, "windway_height");
const TONGUE_HISS: usize = param_index!(SOPRANO_RECORDER, "tongue_hiss");

/// The air gauge and the movement of the player on this instrument.
static FACE: FaceSpec = face(
    |_| picture::drawing(WindKind::Recorder),
    |p| p[THUMB_LEAK],
    &["pressure", "thumb_leak"],
    false,
);

/// Soprano Recorder, one player for each key.
pub static SOPRANO_RECORDER: ModuleDescriptor = ModuleDescriptor {
    id: "core.acoustic.recorder",
    version: 1,
    name: "Soprano Recorder",
    category: "Acoustic",
    family: Family::Sources,
    description: "A soprano recorder with a windway to aim the air. Let the thumb leak a little \
            to move to the octave without another tongue stroke.",
    inputs: &INPUTS,
    outputs: &OUTPUTS,
    params: &PARAMS,
    role: ModuleRole::Dsp(Source::<Recorder, { PARAMS.len() }, KNOBS>::create),
    panel: Panel::new(
        22,
        12,
        &[
            Widget::face(0, 0, 22, 6, &FACE),
            Widget::select(0, 6, "technique").wide(9),
            Widget::two_way(9, 6, "breath_length").wide(8),
            Widget::number(17, 6, "seed"),
            Widget::knob(0, 9, "pressure").wide(5),
            Widget::knob(5, 9, "thumb_leak").wide(5),
            Widget::knob(10, 9, "windway_height").wide(7),
            Widget::knob(17, 9, "tongue_hiss").wide(5),
        ],
    ),
    displays: &DISPLAYS,
    data: &[],
    roles: &[],
};

/// One stream per voice. The model splits it among the player's movements.
pub(crate) const SOPRANO_RECORDER_STREAMS: Streams = Streams::of(&SOPRANO_RECORDER, 1);

/// Translate the patch controls to the instrument's physical quantities.
#[inline]
fn settings(p: &[f32]) -> Settings {
    Settings {
        pressure: p[PRESSURE],
        thumb: p[THUMB_LEAK],
        windway: p[WINDWAY_HEIGHT],
        tongue_hiss: p[TONGUE_HISS],
    }
}

impl Instrument<KNOBS> for Recorder {
    player!(
        SOPRANO_RECORDER,
        SOPRANO_RECORDER_STREAMS,
        [PRESSURE, THUMB_LEAK, WINDWAY_HEIGHT, TONGUE_HISS]
    );

    #[inline]
    fn sound(&mut self, p: &[f32], play: &Play) -> f32 {
        self.tick(&settings(p), play)
    }

    fn action(&self, p: &[f32]) -> Action {
        Action::new([523.25, 2349.32], p[THUMB_LEAK])
    }
}
