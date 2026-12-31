//! Trumpet (MT-ACOUS-06). See docs/design/wind-instruments.md.

use super::*;
use wind::trumpet::{Mute, Settings, Trumpet};

/// The controls in inspector order. The panel groups the playing movements.
const PARAMS: [ParamSpec; 11] = [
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
        "How far the first piston moves. At 50% the air path narrows. At 100% the pitch \
                falls a whole tone.",
        0.0,
    )
    .reads_zero_as("Key pitch"),
    share(
        "second_valve",
        "Second valve",
        "How far the second piston moves. Press it all the way to lower the open note \
                one semitone.",
        0.0,
    )
    .reads_zero_as("Key pitch"),
    share(
        "third_valve",
        "Third valve",
        "How far the third piston moves. Fully down, it lowers the open note three \
                semitones.",
        0.0,
    )
    .reads_zero_as("Key pitch"),
    control(
        "third_slide",
        "Third slide",
        "Millimetres the third slide moves out. With the first and third valves down, \
                pull it out about 17 mm to correct the pitch. It has no effect with the third \
                valve up.",
        "mm",
        [0.0, 35.0],
        0.0,
    )
    .smooth(GLIDE)
    .reads_zero_as("Key pitch"),
    control(
        "mute",
        "Mute",
        "Change the bell while you play. Straight brings out a narrow, bright band. Cup \
                softens the upper harmonics.",
        "",
        [0.0, 2.0],
        0.0,
    )
    .integer()
    .choices(&["Open", "Straight", "Cup"]),
    TECHNIQUE,
    LENGTH,
    SEED,
    OCTAVE,
];

/// Number of continuous controls.
const KNOBS: usize = 6;
const PRESSURE: usize = param_index!(TRUMPET, "pressure");
const LIP_SLUR: usize = param_index!(TRUMPET, "lip_slur");
const FIRST_VALVE: usize = param_index!(TRUMPET, "first_valve");
const SECOND_VALVE: usize = param_index!(TRUMPET, "second_valve");
const THIRD_VALVE: usize = param_index!(TRUMPET, "third_valve");
const THIRD_SLIDE: usize = param_index!(TRUMPET, "third_slide");
const MUTE: usize = param_index!(TRUMPET, "mute");

/// Translate the patch controls to the instrument's physical quantities.
#[inline]
fn settings(p: &[f32]) -> Settings {
    Settings {
        pressure: p[PRESSURE],
        lip_slur: p[LIP_SLUR],
        first: p[FIRST_VALVE],
        second: p[SECOND_VALVE],
        third: p[THIRD_VALVE],
        slide: p[THIRD_SLIDE],
        mute: Mute::ALL[p[MUTE].round() as usize],
    }
}

/// Air and the movement on the panel, in the same units as the live reading.
static FACE: FaceSpec = face(
    |_| picture::drawing(WindKind::Trumpet),
    |p| p[FIRST_VALVE],
    &["pressure", "first_valve"],
    false,
);

/// Trumpet, one player for each key.
pub static TRUMPET: ModuleDescriptor = ModuleDescriptor {
    id: "core.acoustic.trumpet",
    version: 1,
    name: "Trumpet",
    category: "Acoustic",
    family: Family::Sources,
    description: "A B flat trumpet. Stop the first valve halfway to hear air through the piston, \
            or change the mute on a held note.",
    inputs: &INPUTS,
    outputs: &OUTPUTS,
    params: &PARAMS,
    role: ModuleRole::Dsp(Source::<Trumpet, { PARAMS.len() }, KNOBS>::create),
    panel: Panel::new(
        25,
        12,
        &[
            Widget::face(0, 0, 25, 6, &FACE),
            Widget::select(0, 6, "technique").wide(12),
            Widget::two_way(12, 6, "breath_length").wide(8),
            Widget::number(20, 6, "seed"),
            Widget::knob(0, 9, "pressure").wide(5),
            Widget::knob(5, 9, "lip_slur").wide(5),
            Widget::knob(10, 9, "first_valve")
                .captioned("Half valve at 50%")
                .wide(8),
            Widget::select(18, 9, "mute").wide(7),
        ],
    ),
    displays: &DISPLAYS,
    data: &[],
    roles: &[],
};

/// One stream per voice. The model splits it among the player's movements.
pub(crate) const TRUMPET_STREAMS: Streams = Streams::of(&TRUMPET, 1);

impl Instrument<KNOBS> for Trumpet {
    player!(
        TRUMPET,
        TRUMPET_STREAMS,
        [PRESSURE, LIP_SLUR, FIRST_VALVE, SECOND_VALVE, THIRD_VALVE, THIRD_SLIDE]
    );

    #[inline]
    fn sound(&mut self, p: &[f32], play: &Play) -> f32 {
        self.tick(&settings(p), play)
    }

    fn action(&self, p: &[f32]) -> Action {
        Action::new([164.81, 1174.66], p[FIRST_VALVE])
    }
}
