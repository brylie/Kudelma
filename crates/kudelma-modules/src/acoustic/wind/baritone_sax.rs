//! Baritone Saxophone (MT-ACOUS-04). See docs/design/wind-instruments.md.

use super::saxophone::PARAMS;
use super::*;
use wind::saxophone::{Baritone, Settings};

saxophone::bind!(BARITONE_SAX);

/// Air and the movement on the panel, in the same units as the live reading.
static FACE: FaceSpec = face(
    |_| picture::drawing(WindKind::BaritoneSax),
    |p| p[JAW_VIBRATO] / 35.0,
    &["pressure", "jaw_vibrato"],
    false,
);

/// Baritone Saxophone, one player for each key.
pub static BARITONE_SAX: ModuleDescriptor = ModuleDescriptor {
    id: "core.acoustic.baritone-sax",
    version: 1,
    name: "Baritone Saxophone",
    category: "Acoustic",
    family: Family::Sources,
    description: "An E flat baritone saxophone with a low A key. Open the reed for a broader low \
            note and bring in vibrato with the jaw.",
    inputs: &INPUTS,
    outputs: &OUTPUTS,
    params: &PARAMS,
    role: ModuleRole::Dsp(Source::<Baritone, { PARAMS.len() }, KNOBS>::create),
    panel: Panel::new(
        20,
        12,
        &[
            Widget::face(0, 0, 20, 6, &FACE),
            Widget::select(0, 6, "technique").wide(7),
            Widget::two_way(7, 6, "breath_length").wide(8),
            Widget::number(15, 6, "seed"),
            Widget::knob(0, 9, "pressure").wide(6),
            Widget::knob(6, 9, "reed_opening").wide(7),
            Widget::knob(13, 9, "jaw_vibrato").wide(7),
        ],
    ),
    displays: &DISPLAYS,
    data: &[],
    roles: &[],
};

/// One stream per voice. The model splits it among the player's movements.
pub(crate) const BARITONE_SAX_STREAMS: Streams = Streams::of(&BARITONE_SAX, 1);

impl Instrument<KNOBS> for Baritone {
    player!(
        BARITONE_SAX,
        BARITONE_SAX_STREAMS,
        [PRESSURE, REED_OPENING, JAW_DROP, SUBTONE, GROWL, JAW_VIBRATO]
    );

    #[inline]
    fn sound(&mut self, p: &[f32], play: &Play) -> f32 {
        self.tick(&settings(p), play)
    }

    fn action(&self, p: &[f32]) -> Action {
        let reed = settings(p);
        Action::new([65.41, 440.0], p[JAW_VIBRATO] / 35.0).reed(reed.closing(), reed.threshold())
    }
}
