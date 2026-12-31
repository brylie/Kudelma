//! Trumpet in the lab. Keep the scene controls in their original units.

use super::{PHASE, SUPPLY, TECHNIQUE, stroke};
use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use kudelma_dsp::wind::trumpet::{Mute, Settings, Trumpet};

/// A player can add any of the three valve loops to a sounding key.
pub const ENTRY: Entry = Entry {
    id: "trumpet",
    name: "Trumpet",
    sketch: false,
    source: "Lip flow, N. H. Fletcher (1999), section 7. Tube lengths, J. Wolfe, Brass acoustics. Mutes, M. Bertsch (1995)",
    struck: false,
    pitches: &[
        164.81,
        220.0,
        261.63,
        329.63,
        440.0,
        523.25,
        659.26,
        880.0,
        1046.5,
        1174.66,
    ],
    tuned: Tuned::Repeats,
    controls: &[
        Control::new("breath", "Pressure", "%", [0.0, 100.0], 60.0),
        Control::new("lip", "Lip slur", "%", [-100.0, 100.0], 0.0),
        Control::new("first", "First valve", "%", [0.0, 100.0], 0.0),
        Control::new("second", "Second valve", "%", [0.0, 100.0], 0.0),
        Control::new("third", "Third valve", "%", [0.0, 100.0], 0.0),
        Control::new("slide", "Third valve slide", "mm", [0.0, 35.0], 0.0),
        Control::choice("mute", "Mute", &["Open", "Straight", "Cup"]),
        TECHNIQUE,
        SUPPLY,
        PHASE,
        crate::instrument::SEED,
    ],
    make: |rate| Box::new(Trumpet::new(rate)),
};

impl Instrument for Trumpet {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        let [
            breath,
            lip,
            first,
            second,
            third,
            slide,
            mute,
            technique,
            supply,
            phase,
            seed,
        ] = play.settings();
        let settings = Settings {
            pressure: breath / 100.0,
            lip_slur: lip / 100.0,
            first: first / 100.0,
            second: second / 100.0,
            third: third / 100.0,
            slide,
            mute: Mute::ALL[mute as usize],
        };
        self.tick(&settings, &stroke(play, technique, supply, phase, seed))
    }

    fn bytes(&self) -> usize {
        size_of::<Self>() + self.heap_bytes()
    }
}
