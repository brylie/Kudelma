//! Soprano Recorder in the lab. Keep controls in scene units until the last step.

use super::{PHASE, SUPPLY, TECHNIQUE, stroke};
use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use kudelma_dsp::wind::recorder::{Recorder, Settings};

/// A recorder with a nearly centred edge and a fixed windway.
pub const ENTRY: Entry = Entry {
    id: "recorder",
    name: "Recorder",
    sketch: false,
    source: "Windway and harmonics, N. H. Fletcher and L. M. Douglas (1980), figure 5. Air modes, Fletcher (1999), section 3",
    struck: false,
    pitches: &[
        523.25,
        587.33,
        659.26,
        830.61,
        932.33,
        1046.5,
        1318.51,
        1479.98,
        1567.98,
        2093.0,
        2349.32,
    ],
    tuned: Tuned::Repeats,
    controls: &[
        Control::new("breath", "Pressure", "%", [0.0, 100.0], 51.0),
        Control::new("thumb", "Thumb leak", "%", [0.0, 100.0], 0.0),
        Control::new("windway", "Windway height", "%", [0.0, 100.0], 48.0),
        Control::new("chiff", "Tongue hiss", "%", [0.0, 100.0], 28.0),
        TECHNIQUE,
        SUPPLY,
        PHASE,
        crate::instrument::SEED,
    ],
    make: |rate| Box::new(Recorder::new(rate)),
};

impl Instrument for Recorder {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        let [breath, thumb, windway, chiff, technique, supply, phase, seed] = play.settings();
        let settings = Settings {
            pressure: breath / 100.0,
            thumb: thumb / 100.0,
            windway: windway / 100.0,
            tongue_hiss: chiff / 100.0,
        };
        self.tick(&settings, &stroke(play, technique, supply, phase, seed))
    }

    fn bytes(&self) -> usize {
        size_of::<Self>()
    }
}
