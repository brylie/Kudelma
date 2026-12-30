//! Flute in the lab. Keep controls in scene units until the last step.

use super::{PHASE, SUPPLY, TECHNIQUE, stroke};
use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use kudelma_dsp::wind::flute::{Flute, Settings};

/// Concert flute, with the lips free to move across the mouth hole.
pub const ENTRY: Entry = Entry {
    id: "flute",
    name: "Flute",
    sketch: false,
    source: concat!(
        "Air jet and edge, N. H. Fletcher (1999), section 8. Vibrato, Fletcher (1975), section V. ",
        "Jet offset, Fletcher and L. M. Douglas (1980), equations 2 and 4. ",
        "Travelling waves, M. E. McIntyre, R. T. Schumacher and J. Woodhouse (1983), section I",
    ),
    struck: false,
    pitches: &[
        246.94,
        261.63,
        329.63,
        440.0,
        523.25,
        659.26,
        880.0,
        1046.5,
        1318.51,
        1760.0,
        2093.0,
    ],
    tuned: Tuned::Repeats,
    controls: &[
        Control::new("breath", "Pressure", "%", [0.0, 100.0], 60.0),
        Control::new("angle", "Jet angle", "%", [0.0, 100.0], 50.0),
        Control::new("aperture", "Lip opening", "%", [0.0, 100.0], 50.0),
        Control::new("noise", "Breath noise", "%", [0.0, 100.0], 20.0),
        Control::new("vibrato", "Breath vibrato", "%", [0.0, 100.0], 0.0),
        TECHNIQUE,
        SUPPLY,
        PHASE,
        crate::instrument::SEED,
    ],
    make: |rate| Box::new(Flute::new(rate)),
};

impl Instrument for Flute {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        let [breath, angle, aperture, noise, vibrato, technique, supply, phase, seed] = play.settings();
        let settings = Settings {
            pressure: breath / 100.0,
            angle: angle / 100.0,
            lip_opening: aperture / 100.0,
            breath_noise: noise / 100.0,
            breath_vibrato: vibrato / 100.0,
        };
        self.tick(&settings, &stroke(play, technique, supply, phase, seed))
    }

    fn bytes(&self) -> usize {
        size_of::<Self>()
    }
}
