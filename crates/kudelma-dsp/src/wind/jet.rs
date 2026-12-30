//! Colour at the edge of a windway.

use super::{Steady, per_sample};
use crate::filter::flushed;

#[cfg(test)]
mod tests;

/// A fraction of the jet, according to which side of the edge it meets.
/// Approximate Fletcher's tanh by an odd curve of slope one at the
/// centre that joins the two flat ends with zero slope.
#[inline]
pub(super) fn split(x: f32) -> f32 {
    // Near a flat end the numerator and denominator are nearly
    // equal. Round only the final fraction so it stays monotone.
    let x = f64::from(x.clamp(-3.0, 3.0));
    let square = x * x;
    (x * (27.0 + square) / (27.0 + 9.0 * square)) as f32
}

/// Flow past the edge, relative to a jet at rest. Apply the same
/// instantaneous bias to both terms. Interpolating the split separately
/// would make a change of fingering audible with no breath at all.
#[inline]
pub(super) fn flow(bias: f32, width: f32, wave: f32, hiss: f32) -> f32 {
    (split(bias + width * wave + hiss) - split(bias)) / width
}

/// Remove the steady pressure. Lift the high part before rolling off
/// above the mouth's pass band. The two times are in seconds.
#[derive(Debug, Clone, Copy)]
pub(super) struct Radiation {
    steady: Steady,
    high: Steady,
    low: f32,
    cut: f32,
}

impl Radiation {
    /// Set the two corners in real time, independent of sample rate.
    #[inline]
    pub fn new(rate: f32, lift: f32, roll: f32) -> Self {
        Self {
            steady: Steady::new(0.002, rate),
            high: Steady::new(lift, rate),
            low: 0.0,
            cut: per_sample(roll, rate),
        }
    }

    /// One sample, including the contribution from the top of the band.
    #[inline]
    pub fn tick(&mut self, sound: f32, lift: f32) -> f32 {
        let body = self.steady.tick(sound);
        let blend = body + self.high.tick(body) * lift;
        self.low = flushed(self.low + self.cut * (blend - self.low));
        self.low
    }
}
