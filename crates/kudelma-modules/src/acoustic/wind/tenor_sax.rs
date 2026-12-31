//! Tenor Saxophone (MT-ACOUS-04). See docs/design/wind-instruments.md.

use super::saxophone::PARAMS;
use super::*;
use wind::saxophone::{Settings, Tenor};

saxophone::bind!(TENOR_SAX);

/// Air and the movement on the panel, in the same units as the live reading.
static FACE: FaceSpec = face(
    |_| picture::drawing(WindKind::TenorSax),
    |p| p[GROWL],
    &["pressure", "growl"],
    false,
);

/// Tenor Saxophone, one player for each key.
pub static TENOR_SAX: ModuleDescriptor = ModuleDescriptor {
    id: "core.acoustic.tenor-sax",
    version: 1,
    name: "Tenor Saxophone",
    category: "Acoustic",
    family: Family::Sources,
    description: "A B flat tenor saxophone. Hum into the mouthpiece on a held note, then drop \
            the jaw to bend it down.",
    inputs: &INPUTS,
    outputs: &OUTPUTS,
    params: &PARAMS,
    role: ModuleRole::Dsp(Source::<Tenor, { PARAMS.len() }, KNOBS>::create),
    panel: Panel::new(
        20,
        12,
        &[
            Widget::face(0, 0, 20, 6, &FACE),
            Widget::select(0, 6, "technique").wide(7),
            Widget::two_way(7, 6, "breath_length").wide(8),
            Widget::number(15, 6, "seed"),
            Widget::knob(0, 9, "pressure").wide(6),
            Widget::knob(6, 9, "growl").wide(7),
            Widget::knob(13, 9, "jaw_drop").wide(7),
        ],
    ),
    displays: &DISPLAYS,
    data: &[],
    roles: &[],
};

/// One stream per voice. The model splits it among the player's movements.
pub(crate) const TENOR_SAX_STREAMS: Streams = Streams::of(&TENOR_SAX, 1);

impl Instrument<KNOBS> for Tenor {
    player!(
        TENOR_SAX,
        TENOR_SAX_STREAMS,
        [PRESSURE, REED_OPENING, JAW_DROP, SUBTONE, GROWL, JAW_VIBRATO]
    );

    #[inline]
    fn sound(&mut self, p: &[f32], play: &Play) -> f32 {
        self.tick(&settings(p), play)
    }

    fn action(&self, p: &[f32]) -> Action {
        let reed = settings(p);
        Action::new([103.83, 659.26], p[GROWL]).reed(reed.closing(), reed.threshold())
    }
}
