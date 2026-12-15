//! A drum: the modes of a round skin, with a pitch that drops after the hit,
//! and snares.

use super::{Modes, per_sample, share};
use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use loom_dsp::modal::Body;
use loom_dsp::noise::next_white;
use std::f32::consts::PI;

/// The instrument's line in the catalogue.
pub const ENTRY: Entry = Entry {
    id: "drum",
    name: "Drum",
    sketch: true,
    source: "Modal synthesis of a membrane: P. M. Morse, Vibration and Sound, 1948; N. H. Fletcher and T. D. Rossing, The Physics of Musical Instruments, 2nd ed., 1998",
    struck: true,
    pitches: &[],
    tuned: Tuned::Repeats,
    controls: &[
        Control::new("place", "Distance from the middle", "%", [0.0, 95.0], 30.0),
        Control::new("drop", "Pitch drop", "%", [0.0, 50.0], 15.0),
        Control::new("ring", "Ring", "s", [0.1, 2.0], 0.75).ratio(),
        Control::new("snare", "Snares", "%", [0.0, 100.0], 0.0),
    ],
    make: |rate| Box::new(Drum::new(rate)),
};

/// How many modes of the skin ring.
const MODES: usize = 12;

/// Samples between two tunings of the skin.
const LOOK: u32 = 32;

/// How long the stick touches the skin, in seconds.
const TOUCH: f32 = 0.0015;

/// One drum.
struct Drum {
    rate: f32,
    modes: Modes<MODES>,
    ratios: [f32; MODES],
    hz: f32,
    age: u32,
    /// How tight the hit has pulled the skin, from 1 down to 0.
    pull: f32,
    ease: f32,
    seed: u32,
    low: f32,
}

impl Drum {
    /// A skin at rest.
    fn new(rate: f32) -> Self {
        Self {
            rate,
            modes: Modes::new(rate),
            ratios: std::array::from_fn(|k| Body::Membrane.ratio(k) as f32),
            hz: 220.0,
            age: u32::MAX,
            pull: 0.0,
            ease: per_sample(0.11, rate),
            seed: 88_172_645,
            low: 0.0,
        }
    }

    /// Tunes the skin for how tight it is now. The skin sounds an octave below
    /// the note, so a drum sits in a drum's range on the same keys.
    fn tune(&mut self, [place, drop, ring, _]: [f32; 4]) {
        let tight = 1.0 + share(drop) * self.pull;
        // The skin's shapes run from the rim at 0 to the middle at 0.5.
        let place = f64::from(0.5 - 0.5 * share(place));
        for k in 0..MODES {
            let gain = Body::Membrane.shape(k, place) as f32;
            let hz = self.hz * 0.5 * self.ratios[k] * tight;
            self.modes.set(k, hz, ring / self.ratios[k], gain);
        }
    }
}

impl Instrument for Drum {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        if play.strike {
            if self.hz != play.hz {
                self.modes.stop();
                self.hz = play.hz;
            }
            self.age = 0;
            // A harder hit stretches the skin more.
            self.pull = play.velocity;
        }
        self.pull -= self.ease * self.pull;
        if self.age.is_multiple_of(LOOK) {
            self.tune(play.settings());
        }
        let touch = self.rate * TOUCH;
        let age = self.age as f32;
        let push = if age < touch {
            (PI * age / touch).sin() / touch
        } else {
            0.0
        };
        self.age = self.age.saturating_add(1);
        let skin = self.modes.tick(push * play.velocity);
        let hiss = next_white(&mut self.seed);
        self.low += 0.5 * (hiss - self.low);
        let snare = (hiss - self.low) * share(play.controls[3]) * skin.abs().min(1.0).sqrt() * self.pull;
        skin * 0.6 + snare * 0.35
    }

    fn bytes(&self) -> usize {
        size_of::<Self>()
    }
}
