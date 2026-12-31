//! Pan Flute (MT-ACOUS-05). See docs/design/wind-instruments.md.

use super::*;
use wind::pan_flute::{PanFlute, Settings};

/// The controls in inspector order. Octave is in the inspector alone.
const PARAMS: [ParamSpec; 9] = [
    share(
        "pressure",
        "Pressure",
        "How hard to blow across the rim. Overblowing favours the third harmonic.",
        0.54,
    ),
    share(
        "tilt_away",
        "Tilt away",
        "How far to tip the pipe away. At full tilt the note falls one semitone.",
        0.0,
    ),
    share(
        "lip_opening",
        "Lip opening",
        "How wide the lips open. A wider jet uses more air.",
        0.5,
    ),
    share(
        "percussive_air",
        "Percussive air",
        "How much of the jet spills over the rim. A strong puff leaves the low tone \
            under bands of air.",
        0.12,
    ),
    share(
        "breath_vibrato",
        "Breath vibrato",
        "Depth of a pulse in the jet at 4.7 Hz. It changes both strength and pitch.",
        0.0,
    ),
    TECHNIQUE,
    LENGTH,
    SEED,
    OCTAVE,
];

/// Number of continuous controls.
const KNOBS: usize = 5;
const PRESSURE: usize = param_index!(PAN_FLUTE, "pressure");
const TILT_AWAY: usize = param_index!(PAN_FLUTE, "tilt_away");
const LIP_OPENING: usize = param_index!(PAN_FLUTE, "lip_opening");
const PERCUSSIVE_AIR: usize = param_index!(PAN_FLUTE, "percussive_air");
const BREATH_VIBRATO: usize = param_index!(PAN_FLUTE, "breath_vibrato");

/// The air gauge and the movement of the player on this instrument.
static FACE: FaceSpec = face(
    |_| picture::drawing(WindKind::PanFlute),
    |p| p[TILT_AWAY],
    &["pressure", "tilt_away"],
    false,
);

/// Pan Flute, one player for each key.
pub static PAN_FLUTE: ModuleDescriptor = ModuleDescriptor {
    id: "core.acoustic.pan-flute",
    version: 1,
    name: "Pan Flute",
    category: "Acoustic",
    family: Family::Sources,
    description: "A row of stopped pipes. Tilt a pipe to lower its note, blow across the rim for \
            a puff of air or overblow to the third harmonic.",
    inputs: &INPUTS,
    outputs: &OUTPUTS,
    params: &PARAMS,
    role: ModuleRole::Dsp(Source::<PanFlute, { PARAMS.len() }, KNOBS>::create),
    panel: Panel::new(
        26,
        12,
        &[
            Widget::face(0, 0, 26, 6, &FACE),
            Widget::select(0, 6, "technique").wide(13),
            Widget::two_way(13, 6, "breath_length").wide(8),
            Widget::number(21, 6, "seed"),
            Widget::knob(0, 9, "pressure").wide(5),
            Widget::knob(5, 9, "tilt_away").wide(4),
            Widget::knob(9, 9, "lip_opening").wide(5),
            Widget::knob(14, 9, "percussive_air").wide(6),
            Widget::knob(20, 9, "breath_vibrato").wide(6),
        ],
    ),
    displays: &DISPLAYS,
    data: &[],
    roles: &[],
};

/// One stream per voice. The model splits it among the player's movements.
pub(crate) const PAN_FLUTE_STREAMS: Streams = Streams::of(&PAN_FLUTE, 1);

/// Translate the patch controls to the instrument's physical quantities.
#[inline]
fn settings(p: &[f32]) -> Settings {
    Settings {
        pressure: p[PRESSURE],
        tilt: p[TILT_AWAY],
        lip_opening: p[LIP_OPENING],
        percussive_air: p[PERCUSSIVE_AIR],
        breath_vibrato: p[BREATH_VIBRATO],
    }
}

impl Instrument<KNOBS> for PanFlute {
    player!(
        PAN_FLUTE,
        PAN_FLUTE_STREAMS,
        [PRESSURE, TILT_AWAY, LIP_OPENING, PERCUSSIVE_AIR, BREATH_VIBRATO]
    );

    #[inline]
    fn sound(&mut self, p: &[f32], play: &Play) -> f32 {
        self.tick(&settings(p), play)
    }

    fn action(&self, p: &[f32]) -> Action {
        Action::new([349.23, 2093.0], p[TILT_AWAY])
    }
}
