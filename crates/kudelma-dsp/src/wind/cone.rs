//! Reed-driven cone. A nearly rectangular pressure wave visits the small
//! end once per period. See Dalmont, Gilbert and Kergomard (2000) on
//! Helmholtz motion in reeds, and Fletcher (1999), sections 3 and 6.

#[cfg(test)]
mod tests;

use super::air::Mode;
use crate::{oscillator::sine, phase::Phasor};

/// A cone has modes at all multiples of the note. The time it would
/// take to cross the missing tip sets the length of the short pulse.
#[derive(Debug, Clone, Copy)]
pub struct Cone {
    phase: Phasor,
    amplitude: Mode,
    polarity: f32,
    rate: f32,
    speed: f32,
}

impl Cone {
    /// Put the pulse halfway through the first cycle.
    #[inline]
    pub fn new(rate: f32) -> Self {
        Self {
            phase: Phasor::new(),
            amplitude: Mode::default(),
            polarity: 1.0,
            rate,
            speed: (1450.0 / rate).min(0.06),
        }
    }

    /// Energy in the bore at the last sample, independent of phase.
    #[inline]
    pub fn energy(&self) -> f32 {
        self.amplitude.energy()
    }

    /// The two corners round off as it takes longer to open and close.
    /// Use a cubic with a flat slope at each end. Subtract the mean.
    #[inline]
    pub fn tick(&mut self, hz: f32, drive: f32, tip: f32, edge: f32) -> f32 {
        self.tick_alternating(hz, drive, tip, edge, 0.0)
    }

    /// Let successive pulses differ in height as a lower register breaks
    /// through. At the limit one pulse in two is missing. Change the
    /// multiplier when the pulse is zero, so this adds no step.
    #[inline]
    pub fn tick_alternating(&mut self, hz: f32, drive: f32, tip: f32, edge: f32, lower: f32) -> f32 {
        self.speak(hz, drive, tip, edge, lower, [0.0, 0.0, 0.0])
    }

    /// Tilt the pulse without changing its area. The added slope is
    /// odd about the centre, and the original pulse is even there.
    /// The first two modes are independent. Using twice the angle
    /// gives cos(2x) = 2 cos²(x) - 1. Subtract the second mode to
    /// weaken the octave. Both modes have zero mean.
    #[inline(always)]
    pub fn speak(
        &mut self,
        hz: f32,
        drive: f32,
        tip: f32,
        edge: f32,
        lower: f32,
        [round, slope, second]: [f32; 3],
    ) -> f32 {
        let phase = self.phase.tick(Phasor::step_for(hz, self.rate));
        let width = (hz * tip).min(0.45);
        let turn = (hz * edge).min(width);
        let distance = 0.5 * width - (phase - 0.5).abs();
        // The cubic is zero outside the pulse. Most of a low note
        // lies there, so leave the two divisions for the open part.
        let pulse = if distance <= -0.5 * turn {
            -width
        } else {
            let x = (0.5 + distance / turn).min(1.0);
            let rake = if slope == 0.0 {
                0.0
            } else {
                slope * (1.0 - 2.0 * phase) / (width + turn)
            };
            x * x * (3.0 - 2.0 * x) * (1.0 + lower * self.polarity + rake) - width
        };
        if self.phase.phase() < f64::from(phase) {
            self.polarity = -self.polarity;
        }
        // Below threshold the column loses the energy it has stored.
        // Leave time for the last cycles to ring after the tongue stops
        // the air. Above threshold the reed can build the note quickly.
        let speed = if drive < 0.0 { 0.064 * self.speed } else { self.speed };
        let base = if round == 0.0 && second == 0.0 {
            0.0
        } else {
            let fundamental = sine(phase + 0.75);
            width * (round * fundamental + second * (1.0 - 2.0 * fundamental * fundamental))
        };
        self.amplitude.tick(speed, drive) * (pulse + base)
    }
}
