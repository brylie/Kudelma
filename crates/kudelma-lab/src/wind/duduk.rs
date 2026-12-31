//! Duduk in the lab. Keep controls in scene units until the last step.

use super::{PHASE, SUPPLY, TECHNIQUE, stroke};
use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use kudelma_dsp::wind::duduk::{Duduk, Settings};

/// Sounding F sharp 3 to A4, with continuous control of the intervals.
pub const ENTRY: Entry = Entry {
    id: "duduk",
    name: "Duduk in A",
    sketch: false,
    source: "Closing reed and phase-locked modes, N. H. Fletcher (1999), sections 3 and 6. Harmonic measurements, S. Maugeais and J. P. Dalmont (2024), figures 4, 15 and 16",
    struck: false,
    pitches: &[
        185.0,
        196.0,
        207.65,
        220.0,
        246.94,
        277.18,
        293.66,
        329.63,
        369.99,
        392.0,
        440.0,
    ],
    tuned: Tuned::Repeats,
    controls: &[
        Control::new("breath", "Pressure", "%", [0.0, 110.0], 54.0),
        Control::new("bridle", "Reed opening at the bridle", "%", [10.0, 90.0], 50.0),
        Control::new("lip", "Lip bend", "cent", [-120.0, 200.0], 0.0),
        Control::new("hole", "Cover a tone hole", "%", [0.0, 100.0], 0.0),
        Control::new("vibrato", "Lip vibrato", "cent", [0.0, 38.0], 1.6),
        TECHNIQUE,
        SUPPLY,
        PHASE,
        crate::instrument::SEED,
    ],
    make: |rate| Box::new(Duduk::new(rate)),
};

impl Instrument for Duduk {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        let [breath, bridle, lip, hole, vibrato, technique, supply, phase, seed] = play.settings();
        let settings = Settings {
            pressure: breath / 100.0,
            bridle: bridle / 100.0,
            lip_bend: lip,
            hole_cover: hole / 100.0,
            lip_vibrato: vibrato,
        };
        self.tick(&settings, &stroke(play, technique, supply, phase, seed))
    }

    fn bytes(&self) -> usize {
        size_of::<Self>()
    }
}
