//! Horn in the lab. Keep controls in scene units until the last step.

use super::{PHASE, SUPPLY, TECHNIQUE, stroke};
use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use kudelma_dsp::wind::horn::{Horn, Settings};

/// A horn player can close the bell and slur to a higher partial.
pub const ENTRY: Entry = Entry {
    id: "horn",
    name: "French horn in F",
    sketch: false,
    source: "Lip flow, N. H. Fletcher (1999), section 7. Hand position compared with A. Watts (2009), figure 14",
    struck: false,
    pitches: &[58.27, 65.41, 98.0, 130.81, 196.0, 261.63, 329.63, 440.0, 523.25, 698.46],
    tuned: Tuned::Repeats,
    controls: &[
        Control::new("breath", "Pressure", "%", [0.0, 100.0], 58.0),
        Control::new("lip", "Lip slur", "%", [-100.0, 100.0], 0.0),
        Control::new("hand", "Close the hand", "%", [0.0, 100.0], 0.0),
        Control::new("edge", "Cuivré", "%", [0.0, 100.0], 22.0),
        TECHNIQUE,
        SUPPLY,
        PHASE,
        crate::instrument::SEED,
    ],
    make: |rate| Box::new(Horn::new(rate)),
};

impl Instrument for Horn {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        let [breath, lip, hand, edge, technique, supply, phase, seed] = play.settings();
        let settings = Settings {
            pressure: breath / 100.0,
            lip_slur: lip / 100.0,
            hand: hand / 100.0,
            cuivre: edge / 100.0,
        };
        self.tick(&settings, &stroke(play, technique, supply, phase, seed))
    }

    fn bytes(&self) -> usize {
        size_of::<Self>() + self.heap_bytes()
    }
}
