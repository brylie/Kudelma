//! Trombone in the lab. Keep controls in scene units until the last step.

use super::{PHASE, SUPPLY, TECHNIQUE, stroke};
use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use kudelma_dsp::wind::trombone::{Settings, Trombone};

/// A B flat instrument with an outer slide and an extra length in F.
pub const ENTRY: Entry = Entry {
    id: "trombone",
    name: "Trombone",
    sketch: false,
    source: "Lip flow, N. H. Fletcher (1999), section 7. Tube lengths, J. Wolfe, Brass acoustics. Slide, F attachment and plunger, Brass Techniques and Pedagogy",
    struck: false,
    pitches: &[
        82.41,
        98.0,
        116.54,
        130.81,
        164.81,
        196.0,
        261.63,
        329.63,
        440.0,
        523.25,
    ],
    tuned: Tuned::Repeats,
    controls: &[
        Control::new("breath", "Pressure", "%", [0.0, 100.0], 60.0),
        Control::new("slide", "Slide travel", "mm", [0.0, 620.0], 0.0),
        Control::new("lip", "Lip slur", "%", [-100.0, 100.0], 0.0),
        Control::new("trigger", "F trigger", "%", [0.0, 100.0], 0.0),
        Control::new("plunger", "Close the plunger", "%", [0.0, 100.0], 0.0),
        TECHNIQUE,
        SUPPLY,
        PHASE,
        crate::instrument::SEED,
    ],
    make: |rate| Box::new(Trombone::new(rate)),
};

impl Instrument for Trombone {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        let [breath, slide, lip, trigger, plunger, technique, supply, phase, seed] = play.settings();
        let settings = Settings {
            pressure: breath / 100.0,
            slide,
            lip_slur: lip / 100.0,
            trigger: trigger / 100.0,
            plunger: plunger / 100.0,
        };
        self.tick(&settings, &stroke(play, technique, supply, phase, seed))
    }

    fn bytes(&self) -> usize {
        size_of::<Self>() + self.heap_bytes()
    }
}
