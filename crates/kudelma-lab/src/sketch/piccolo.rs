//! Piccolo. The bore changes the balance between the second and third
//! harmonics. Rindel (2021), figure 17, compares two such instruments.

use super::air::Registers;
use super::breath::{Breath, PHASE, SUPPLY, TECHNIQUE};
use super::jet::{Radiation, split};
use super::{per_sample, share};
use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use kudelma_dsp::noise::next_white;

/// A small transverse flute with its own register break and bore.
pub const ENTRY: Entry = Entry {
    id: "piccolo",
    name: "Piccolo",
    sketch: true,
    source: "Air modes and jet, N. H. Fletcher (1999), sections 3 and 8. Bore comparison, J. H. Rindel (2021), figure 17",
    struck: false,
    pitches: &[587.33, 783.99, 880.0, 1046.5, 1567.98, 2093.0, 3135.96, 4186.01],
    tuned: Tuned::Repeats,
    controls: &[
        Control::new("breath", "Breath", "%", [0.0, 100.0], 58.0),
        Control::new("focus", "Lip focus", "%", [0.0, 100.0], 55.0),
        Control::choice("bore", "Bore", &["Tapered", "Straight"]),
        Control::new("noise", "Breath noise", "%", [0.0, 100.0], 16.0),
        TECHNIQUE,
        SUPPLY,
        PHASE,
    ],
    make: |rate| Box::new(Piccolo::new(rate)),
};

/// A narrow jet across a short pipe.
struct Piccolo {
    breath: Breath,
    bore: Registers,
    mouth: Radiation,
    straight: f32,
    approach: f32,
    seed: u32,
}

impl Piccolo {
    /// A tapered bore with still air.
    fn new(rate: f32) -> Self {
        Self {
            breath: Breath::new(rate),
            bore: Registers::new(rate),
            mouth: Radiation::new(rate, 0.000065, 0.000032),
            straight: 0.0,
            approach: per_sample(0.008, rate),
            seed: 8_641_903,
        }
    }
}

impl Instrument for Piccolo {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        let [breath, focus, straight, noise, technique, supply, phase] = play.settings();
        let focus = share(focus);
        self.breath
            .tick(play, share(breath), 1.0 - 0.45 * focus, [technique, supply, phase]);
        let hz = self.breath.hz;
        let pressure = self.breath.pressure;
        let over = ((pressure + 0.13 * focus - 0.75) * 5.5).clamp(0.0, 1.0);
        let sway = self.breath.aim(play);
        let wave = self.bore.tick(hz * (1.0 + 0.0012 * sway), pressure, over).wave;

        // A straight bore favours the third. Moving the resting jet
        // towards the edge centre weakens even harmonics as well.
        self.straight += self.approach * (straight - self.straight);
        let high = ((hz * (1.0 + over) - 1500.0) / 2200.0).clamp(0.0, 1.0);
        let bias = (0.50 - 0.37 * self.straight) * (1.0 - 0.6 * high);
        let width = (0.88 + 1.12 * focus + 0.55 * self.straight) * (1.0 - 0.55 * high);
        let hiss = next_white(&mut self.seed) * share(noise) * pressure * 0.075;
        let aim = 1.0 + sway * (0.17 - 0.065 * focus);
        let sound = (split(bias + width * wave * aim + hiss) - split(bias)) / width;
        let top = ((hz - 700.0) / 2200.0).clamp(0.0, 1.0);
        self.mouth.tick(sound, 0.35 + focus * 0.32) * (0.37 - 0.12 * top) / (1.0 + 0.7 * over)
    }

    fn bytes(&self) -> usize {
        size_of::<Self>()
    }
}
