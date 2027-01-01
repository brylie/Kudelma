//! A few hand contacts and the air caught between cupped palms.
//!
//! Fletcher, “Shock waves and the sound of a hand-clap”, 2013, describes
//! a broad impact and a lower resonance for domed hands. Here each
//! contact releases a short pulse of
//! turbulent air. A damped resonator picks out the palm cavity and a
//! broader, higher band carries the slap. A slower noise tail starts
//! at the last contact. The times and band weights are estimates.
//!
//! ```
//! use kudelma_dsp::clap::{Clap, Strike};
//! let mut hands = Clap::new(48000.0, 7);
//! hands.strike(Strike { hz: 950.0, spacing: 0.011, spread: 0.6, velocity: 0.8 });
//! let sample = hands.tick();
//! ```

use crate::exact;
use crate::filter::svf::{Coefficients, Svf};
use crate::noise::next_white;
use crate::ring::LN_1000;

/// One group of hands. The settings hold for the whole group.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Strike {
    /// Centre of the palm resonance in hertz, from 300 to 2400.
    pub hz: f32,
    /// Time between hands in seconds, from 0.002 to 0.035.
    pub spacing: f32,
    /// From a single pair of hands at 0 to a loose group at 1.
    pub spread: f32,
    /// Strength of the whole clap, from 0 to 1.
    pub velocity: f32,
}

/// A fixed train of four pressure bursts. A new clap replaces pending contacts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Clap {
    rate: f32,
    seed: u32,
    filters: [Svf; 2],
    bands: [Coefficients; 2],
    levels: [f32; 2],
    keep: [f32; 2],
    gain: f32,
    strength: f32,
    spread: f32,
    age: u32,
    contacts: [u32; 3],
}

impl Clap {
    /// Silent hands at a positive sample rate with a nonzero seed.
    #[must_use]
    #[inline]
    pub fn new(rate: f32, seed: u32) -> Self {
        debug_assert!(rate > 0.0 && seed != 0);
        Self {
            rate,
            seed,
            filters: [Svf::new(); 2],
            bands: [Coefficients::from_gain(0.0, 1.0); 2],
            levels: [0.0; 2],
            keep: [0.035, 0.49].map(|time| exact::exp(-LN_1000 / (time * rate))),
            gain: 0.0,
            strength: 0.0,
            spread: 0.0,
            age: 0,
            contacts: [0; 3],
        }
    }

    /// Starts the noise again without interrupting the hands.
    #[inline]
    pub fn reseed(&mut self, seed: u32) {
        debug_assert_ne!(seed, 0);
        self.seed = seed;
    }

    /// Returns to silence with the given nonzero seed.
    #[inline]
    pub fn reset(&mut self, seed: u32) {
        *self = Self::new(self.rate, seed);
    }

    /// Stops the stroke without repeating the noise on the next hit.
    #[inline]
    pub fn silence(&mut self) {
        self.reset(self.seed);
    }

    /// Schedules the contacts, with intervals that widen slightly across the group.
    #[inline]
    pub fn strike(&mut self, strike: Strike) {
        let Strike {
            hz,
            spacing,
            spread,
            velocity,
        } = strike;
        debug_assert!((300.0..=2400.0).contains(&hz));
        debug_assert!((0.002..=0.035).contains(&spacing));
        debug_assert!((0.0..=1.0).contains(&spread) && (0.0..=1.0).contains(&velocity));
        self.age = 0;
        self.spread = spread;
        self.contacts =
            [1.0, 2.0 - 0.12 * spread, 3.0 + 0.2 * spread].map(|n| (n * spacing * self.rate).round() as u32);
        self.strength = velocity;
        self.levels = [velocity * (1.0 - 0.60 * spread), 0.14 * velocity * (1.0 - spread)];
        self.bands = [
            Coefficients::new(hz.min(0.4 * self.rate), 0.48, self.rate),
            Coefficients::new((hz * 2.2).min(0.4 * self.rate), 1.1, self.rate),
        ];
        // White noise power in a given band scales with bandwidth / sample rate.
        self.gain = 0.076 * (self.rate / hz).sqrt();
    }

    /// The next sample. The random stream advances through silence too.
    #[inline]
    pub fn tick(&mut self) -> f32 {
        let noise = next_white(&mut self.seed);
        if self.spread > 0.0 && self.age <= self.contacts[2] {
            let burst = self.strength * self.spread;
            if self.age == self.contacts[0] {
                self.levels[0] = self.levels[0].max(0.98 * burst);
            } else if self.age == self.contacts[1] {
                self.levels[0] = self.levels[0].max(1.25 * burst);
            } else if self.age == self.contacts[2] {
                self.levels = [self.levels[0].max(1.48 * burst), self.levels[1].max(0.49 * burst)];
            }
            self.age += 1;
        }
        let [snap, air] = self.levels;
        if snap + air < 1e-8 {
            self.levels = [0.0; 2];
            self.filters = [Svf::new(); 2];
            return 0.0;
        }
        self.levels = [snap * self.keep[0], air * self.keep[1]];
        let palm = self.filters[0].tick(noise, self.bands[0]).band;
        let fingers = self.filters[1].tick(noise, self.bands[1]).band;
        self.gain * ((snap + air) * palm + (0.29 * snap + 0.12 * air) * fingers)
    }
}

#[cfg(test)]
mod tests;
