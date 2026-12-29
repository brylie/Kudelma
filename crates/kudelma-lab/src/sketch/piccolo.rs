//! Piccolo. The bore changes the balance between the second and third
//! harmonics. Rindel (2021), figure 17, compares two such instruments.

use super::air::Registers;
use super::breath::{Breath, PHASE, SUPPLY, TECHNIQUE};
use super::jet::{Radiation, split};
use super::{Steady, per_sample, share};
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
        Control::new("breath", "Pressure", "%", [0.0, 100.0], 58.0),
        Control::new("focus", "Lip focus", "%", [0.0, 100.0], 55.0),
        Control::choice("bore", "Bore", &["Tapered", "Straight"]),
        Control::new("noise", "Breath noise", "%", [0.0, 100.0], 16.0),
        TECHNIQUE,
        SUPPLY,
        PHASE,
        crate::instrument::SEED,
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
    wind: f32,
    leak: Steady,
    roll: Steady,
}

impl Piccolo {
    /// A tapered bore with still air.
    fn new(rate: f32) -> Self {
        Self {
            breath: Breath::with_release(rate, 0.082).with_motion(5.0, 0.6),
            bore: Registers::new(rate),
            mouth: Radiation::new(rate, 0.000065, 0.000032),
            straight: 0.0,
            approach: per_sample(0.008, rate),
            seed: 8_641_903,
            wind: (rate / 48000.0).sqrt(),
            leak: Steady::new(0.000059, rate),
            roll: Steady::new(0.000045, rate),
        }
    }
}

impl Instrument for Piccolo {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        let [breath, focus, straight, noise, technique, supply, phase, seed] = play.settings();
        if let Some(mix) = self.breath.stream(play, seed) {
            self.seed = (8_641_903 ^ mix).max(1);
        }
        let focus = share(focus);
        self.breath
            .tick(play, share(breath), 1.0 - 0.45 * focus, [technique, supply, phase]);
        let hz = self.breath.hz;
        let pressure = self.breath.pressure;
        let over = ((self.breath.held_pressure + 0.13 * focus - 0.75) * 5.5).clamp(0.0, 1.0);
        let sway = self.breath.aim(play);
        let motion = self.bore.tick(hz * (1.0 + 0.0012 * sway), pressure, over);
        let wave = motion.wave;

        // A straight bore favours the third. Moving the resting jet
        // towards the edge centre weakens even harmonics as well.
        self.straight += self.approach * (straight - self.straight);
        let high = ((hz * (1.0 + over) - 1500.0) / 2200.0).clamp(0.0, 1.0);
        // The middle notes in the MTG examples have the widest
        // change in level and a stronger band of breath noise.
        let middle = (1.0 - (hz - 1770.0).abs() * 0.00090).max(0.0);
        let bias =
            (0.15 + middle * (0.52 - 0.123 * sway) + 0.12 * high) * (1.0 - 0.76 * self.straight) * (1.0 - 0.6 * high);
        let width = (1.58 + 1.85 * focus + 0.88 * self.straight + sway * middle * 0.145) * (1.0 - 0.62 * high);
        // Most of the air around the jet sits above the low register.
        // Cut the bottom and roll off the top before mixing it in.
        let wind = self.leak.tick(next_white(&mut self.seed));
        let hiss = (wind - self.roll.tick(wind)) * share(noise) * pressure * self.wind * (0.69 + 1.48 * middle);
        let aim = 1.0 + sway * (0.165 - 0.035 * focus + 0.406 * middle);
        let jet = (split(bias + width * wave + hiss) - split(bias)) / width;
        let third = motion.third() * (0.03 * middle + self.straight * (0.077 - 0.054 * high));
        // At the foot the fourth stands out beside the third.
        let fourth = motion.fourth() * 0.068 * (1.0 - (hz - 585.0).abs() * 0.0032).max(0.0);
        let sound = ((jet + third + fourth) * aim + 0.16 * hiss) * 1.22;
        let top = ((hz - 700.0) / 2200.0).clamp(0.0, 1.0);
        self.mouth.tick(sound, 0.35 + focus * 0.32) * (0.37 - 0.12 * top) / (1.0 + 0.7 * over)
    }

    fn bytes(&self) -> usize {
        size_of::<Self>()
    }
}
