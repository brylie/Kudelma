//! Piccolo in the lab. Keep controls in scene units until the last step.

use super::{PHASE, SUPPLY, TECHNIQUE, stroke};
use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use kudelma_dsp::wind::piccolo::{Piccolo, Settings};

/// A small transverse flute with its own register break and bore.
pub const ENTRY: Entry = Entry {
    id: "piccolo",
    name: "Piccolo",
    sketch: false,
    source: "Air modes and jet, N. H. Fletcher (1999), sections 3 and 8. Bore comparison, J. H. Rindel (2021), figure 17",
    struck: false,
    pitches: &[587.33, 783.99, 880.0, 1046.5, 1567.98, 2093.0, 3135.96, 4186.01],
    tuned: Tuned::Repeats,
    controls: &[
        Control::new("breath", "Pressure", "%", [0.0, 100.0], 58.0),
        Control::new("focus", "Lip focus", "%", [0.0, 100.0], 55.0),
        Control::choice("bore", "Bore", &["Tapered", "Straight"]),
        Control::new("noise", "Breath noise", "%", [0.0, 100.0], 16.0),
        TECHNIQUE,
        SUPPLY,
        PHASE,
        crate::instrument::SEED,
    ],
    make: |rate| Box::new(Piccolo::new(rate)),
};

impl Instrument for Piccolo {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        let [breath, focus, straight, noise, technique, supply, phase, seed] = play.settings();
        let settings = Settings {
            pressure: breath / 100.0,
            focus: focus / 100.0,
            straight: straight != 0.0,
            breath_noise: noise / 100.0,
        };
        self.tick(&settings, &stroke(play, technique, supply, phase, seed))
    }

    fn bytes(&self) -> usize {
        size_of::<Self>()
    }
}
