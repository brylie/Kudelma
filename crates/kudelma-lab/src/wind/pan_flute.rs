//! Pan Flute in the lab. Keep controls in scene units until the last step.

use super::{PHASE, SUPPLY, TECHNIQUE, stroke};
use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use kudelma_dsp::wind::pan_flute::{PanFlute, Settings};

/// A row of stopped pipes, with a choice of sustained or percussive air.
pub const ENTRY: Entry = Entry {
    id: "pan-flute",
    name: "Pan Flute",
    sketch: false,
    source: "Stopped pipes and air jets, N. H. Fletcher (2005), figures 5 and 6. Air modes, Fletcher (1999), section 3",
    struck: false,
    pitches: &[
        349.23,
        392.0,
        440.0,
        523.25,
        659.26,
        783.99,
        1046.5,
        1318.51,
        1567.98,
        2093.0,
    ],
    tuned: Tuned::Repeats,
    controls: &[
        Control::new("breath", "Pressure", "%", [0.0, 100.0], 54.0),
        Control::new("tilt", "Tilt away", "%", [0.0, 100.0], 0.0),
        Control::new("lips", "Lip opening", "%", [0.0, 100.0], 50.0),
        Control::new("puff", "Percussive air", "%", [0.0, 100.0], 12.0),
        Control::new("vibrato", "Breath vibrato", "%", [0.0, 100.0], 0.0),
        TECHNIQUE,
        SUPPLY,
        PHASE,
        crate::instrument::SEED,
    ],
    make: |rate| Box::new(PanFlute::new(rate)),
};

impl Instrument for PanFlute {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        let [breath, tilt, lips, puff, vibrato, technique, supply, phase, seed] = play.settings();
        let settings = Settings {
            pressure: breath / 100.0,
            tilt: tilt / 100.0,
            lip_opening: lips / 100.0,
            percussive_air: puff / 100.0,
            breath_vibrato: vibrato / 100.0,
        };
        self.tick(&settings, &stroke(play, technique, supply, phase, seed))
    }

    fn bytes(&self) -> usize {
        size_of::<Self>()
    }
}
