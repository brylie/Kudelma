//! Tuba in the lab. Keep the scene controls in their original units.

use super::{PHASE, SUPPLY, TECHNIQUE, stroke};
use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use kudelma_dsp::wind::tuba::{Settings, Tuba};

/// Low C, its pedal and the long combinations of a five-valve tuba.
pub const ENTRY: Entry = Entry {
    id: "tuba",
    name: "Tuba",
    sketch: false,
    source: "Lip flow, N. H. Fletcher (1999), section 7. Pedal notes, J. Wolfe, Brass acoustics. Low fingerings, B. N. Weidner, Brass Techniques and Pedagogy",
    struck: false,
    pitches: &[
        32.70,
        41.20,
        49.0,
        58.27,
        65.41,
        82.41,
        98.0,
        130.81,
        164.81,
        196.0,
        261.63,
    ],
    tuned: Tuned::Repeats,
    controls: &[
        Control::new("breath", "Pressure", "%", [0.0, 100.0], 60.0),
        Control::new("lip", "Lip slur", "%", [-100.0, 100.0], 0.0),
        Control::new("first", "First valve", "%", [0.0, 100.0], 0.0),
        Control::new("fourth", "Fourth valve", "%", [0.0, 100.0], 0.0),
        Control::new("fifth", "Long fifth valve", "%", [0.0, 100.0], 0.0),
        TECHNIQUE,
        SUPPLY,
        PHASE,
        crate::instrument::SEED,
    ],
    make: |rate| Box::new(Tuba::new(rate)),
};

impl Instrument for Tuba {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        let [breath, lip, first, fourth, fifth, technique, supply, phase, seed] = play.settings();
        let settings = Settings {
            pressure: breath / 100.0,
            lip_slur: lip / 100.0,
            first: first / 100.0,
            fourth: fourth / 100.0,
            fifth: fifth / 100.0,
        };
        self.tick(&settings, &stroke(play, technique, supply, phase, seed))
    }

    fn bytes(&self) -> usize {
        size_of::<Self>() + self.heap_bytes()
    }
}
