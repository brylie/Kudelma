//! Oboe in the lab. Keep controls in scene units until the last step.

use super::{PHASE, SUPPLY, TECHNIQUE, stroke};
use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use kudelma_dsp::wind::oboe::{Oboe, Settings};

/// Oboe in C, from B flat 3 to A flat 6.
pub const ENTRY: Entry = Entry {
    id: "oboe",
    name: "Oboe",
    sketch: false,
    source: "Blown-closed double reed, N. H. Fletcher (1997, 1999). Conical reed pressure, J. P. Dalmont, J. Gilbert and J. Kergomard (2000)",
    struck: false,
    pitches: &[
        233.08,
        261.63,
        329.63,
        392.0,
        440.0,
        523.25,
        659.26,
        880.0,
        1046.50,
        1318.51,
        1661.22,
    ],
    tuned: Tuned::Repeats,
    controls: &[
        Control::new("breath", "Pressure", "%", [0.0, 110.0], 52.0),
        Control::new("gap", "Space between blades", "%", [10.0, 90.0], 50.0),
        Control::new("roll", "Reed under the lips", "%", [0.0, 100.0], 50.0),
        Control::new("vibrato", "Vibrato", "cent", [0.0, 36.0], 1.3),
        TECHNIQUE,
        SUPPLY,
        PHASE,
        crate::instrument::SEED,
    ],
    make: |rate| Box::new(Oboe::new(rate)),
};

impl Instrument for Oboe {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        let [breath, gap, roll, vibrato, technique, supply, phase, seed] = play.settings();
        let settings = Settings {
            pressure: breath / 100.0,
            gap: gap / 100.0,
            roll: roll / 100.0,
            vibrato,
        };
        self.tick(&settings, &stroke(play, technique, supply, phase, seed))
    }

    fn bytes(&self) -> usize {
        size_of::<Self>()
    }
}
