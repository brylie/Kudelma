//! Bassoon in the lab. Keep controls in scene units until the last step.

use super::{PHASE, SUPPLY, TECHNIQUE, stroke};
use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use kudelma_dsp::wind::bassoon::{Bassoon, Settings};

/// Bassoon from B flat 1 to D5. Extra bocal length lowers the note.
pub const ENTRY: Entry = Entry {
    id: "bassoon",
    name: "Bassoon",
    sketch: false,
    source: "Double reed, N. H. Fletcher (1997, 1999). Conical reed pressure, J. P. Dalmont, J. Gilbert and J. Kergomard (2000)",
    struck: false,
    pitches: &[
        58.27,
        65.41,
        98.0,
        130.81,
        164.81,
        220.0,
        261.63,
        293.66,
        392.0,
        440.0,
        523.25,
        587.33,
    ],
    tuned: Tuned::Repeats,
    controls: &[
        Control::new("breath", "Pressure", "%", [0.0, 110.0], 54.0),
        Control::new("bocal", "Bocal length change", "mm", [-15.0, 15.0], 0.0),
        Control::new("flick", "Vent on the next attack", "%", [0.0, 100.0], 100.0),
        Control::new("cushion", "Lip cushion", "%", [0.0, 100.0], 50.0),
        Control::new("vibrato", "Vibrato", "cent", [0.0, 26.0], 3.4),
        TECHNIQUE,
        SUPPLY,
        PHASE,
        crate::instrument::SEED,
    ],
    make: |rate| Box::new(Bassoon::new(rate)),
};

impl Instrument for Bassoon {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        let [breath, bocal, flick, cushion, vibrato, technique, supply, phase, seed] = play.settings();
        let settings = Settings {
            pressure: breath / 100.0,
            bocal,
            vent: flick / 100.0,
            cushion: cushion / 100.0,
            vibrato,
        };
        self.tick(&settings, &stroke(play, technique, supply, phase, seed))
    }

    fn bytes(&self) -> usize {
        size_of::<Self>()
    }
}
