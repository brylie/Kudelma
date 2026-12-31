//! Soprano Saxophone (MT-ACOUS-04). See docs/design/wind-instruments.md.

use super::saxophone::PARAMS;
use super::*;
use wind::saxophone::{Settings, Soprano};

saxophone::bind!(SOPRANO_SAX);

/// Air and the movement on the panel, in the same units as the live reading.
static FACE: FaceSpec = face(
    |_| picture::drawing(WindKind::SopranoSax),
    |p| p[JAW_DROP],
    &["pressure", "jaw_drop"],
    false,
);

/// Soprano Saxophone, one player for each key.
pub static SOPRANO_SAX: ModuleDescriptor = ModuleDescriptor {
    id: "core.acoustic.soprano-sax",
    version: 1,
    name: "Soprano Saxophone",
    category: "Acoustic",
    family: Family::Sources,
    description: "A straight B flat soprano saxophone. Let the jaw fall on a high note and lift \
            it to bring the pitch back.",
    inputs: &INPUTS,
    outputs: &OUTPUTS,
    params: &PARAMS,
    role: ModuleRole::Dsp(Source::<Soprano, { PARAMS.len() }, KNOBS>::create),
    panel: Panel::new(
        20,
        12,
        &[
            Widget::face(0, 0, 20, 6, &FACE),
            Widget::select(0, 6, "technique").wide(7),
            Widget::two_way(7, 6, "breath_length").wide(8),
            Widget::number(15, 6, "seed"),
            Widget::knob(0, 9, "pressure").wide(6),
            Widget::knob(6, 9, "jaw_drop").wide(7),
            Widget::knob(13, 9, "jaw_vibrato").wide(7),
        ],
    ),
    displays: &DISPLAYS,
    data: &[],
    roles: &[],
};

/// One stream per voice. The model splits it among the player's movements.
pub(crate) const SOPRANO_SAX_STREAMS: Streams = Streams::of(&SOPRANO_SAX, 1);

impl Instrument<KNOBS> for Soprano {
    player!(
        SOPRANO_SAX,
        SOPRANO_SAX_STREAMS,
        [PRESSURE, REED_OPENING, JAW_DROP, SUBTONE, GROWL, JAW_VIBRATO]
    );

    #[inline]
    fn sound(&mut self, p: &[f32], play: &Play) -> f32 {
        self.tick(&settings(p), play)
    }

    fn action(&self, p: &[f32]) -> Action {
        let reed = settings(p);
        Action::new([207.65, 1318.51], p[JAW_DROP]).reed(reed.closing(), reed.threshold())
    }
}
