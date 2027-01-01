//! The stick itself vibrates against the hoop. Separate this from the
//! much slower movement of the skin so a soft stroke still clicks.

use crate::exact;
use crate::filter::svf::{Coefficients, Svf};
use crate::noise::next_white;
use crate::ring::{LN_1000, Ring};

/// Short flexural modes of the stick and a burst at the point of contact.
/// Approximate bands from VCSL cross-stick and Big Rusty Drums rim clicks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rim {
    rate: f32,
    seed: u32,
    stick: Ring<8>,
    contact: Svf,
    band: Coefficients,
    level: f32,
    keep: f32,
}

impl Rim {
    /// A silent stick at a positive sample rate with a nonzero seed.
    #[must_use]
    #[inline]
    pub fn new(rate: f32, seed: u32) -> Self {
        Self {
            rate,
            seed,
            stick: Ring::new(rate),
            contact: Svf::new(),
            band: Coefficients::from_gain(0.0, 1.0),
            level: 0.0,
            keep: exact::exp(-LN_1000 / (0.245 * rate)),
        }
    }

    /// Change the stream without cutting a stroke.
    #[inline]
    pub fn reseed(&mut self, seed: u32) {
        self.seed = seed;
    }

    /// Clear the resonators but continue the noise stream.
    #[inline]
    pub fn silence(&mut self) {
        self.stick.stop();
        self.contact = Svf::new();
        self.level = 0.0;
    }

    /// A firmer grip raises the contact band. Moving toward the
    /// hoop shortens the free length of stick and lifts the ring.
    #[inline]
    pub fn strike(&mut self, velocity: f32, hardness: f32, hoop: f32) {
        let scale = 0.82 + 0.22 * hoop;
        let strength = velocity * (0.12 + 0.88 * hoop);
        self.stick.stop();
        for (i, (hz, time, weight)) in [
            (1010.0, 0.14, 0.037),
            (1380.0, 0.16, -0.041),
            (1690.0, 0.17, 0.046),
            (2070.0, 0.13, 0.049),
            (2860.0, 0.11, -0.051),
            (3440.0, 0.095, 0.045),
            (4600.0, 0.09, 0.031),
            (5940.0, 0.08, -0.034),
        ]
        .into_iter()
        .enumerate()
        {
            self.stick.set(i, hz * scale, time, weight);
            self.stick.hit(i, strength * (0.54 + hardness));
        }
        let hz = (2000.0 + 4200.0 * hardness).min(0.4 * self.rate);
        self.band = Coefficients::new(hz, 1.2, self.rate);
        self.level = 0.085 * strength * (self.rate / hz).sqrt();
    }

    /// The next sample of stick vibration and contact noise.
    #[inline]
    pub fn tick(&mut self) -> f32 {
        if self.level < 1e-8 {
            self.stick.rest();
            return self.stick.tick(0.0, 1.0);
        }
        let noise = self.contact.tick(next_white(&mut self.seed), self.band).band;
        self.level *= self.keep;
        self.stick.tick(0.0, 1.0) + self.level * noise
    }
}
