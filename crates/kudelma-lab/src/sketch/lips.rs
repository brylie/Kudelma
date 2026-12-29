//! A brass player's lip, after N. H. Fletcher (1999), sections 3 and
//! 7. A locked resonance sets the period. Equation 7.3 gives the
//! flow for lips whose opening follows a sine.

#[cfg(test)]
mod tests;

use super::{air::Mode, at_rate};
use kudelma_dsp::{oscillator::sine, phase::Phasor};

/// A resonance that the player's lips can leave for a neighbouring one.
pub(super) struct Lips {
    rate: f32,
    phase: Phasor,
    amplitude: Mode,
    speed: f32,
    fall: f32,
    shift: f32,
    settled: bool,
    neighbour: i8,
    glide: f32,
}

impl Lips {
    /// An instrument at rest. The onset rate depends on the bore.
    pub fn new(rate: f32, speed: f32) -> Self {
        Self {
            rate,
            phase: Phasor::new(),
            amplitude: Mode::default(),
            fall: 0.08,
            speed: (speed / rate).min(0.08),
            shift: 0.0,
            settled: true,
            neighbour: 0,
            glide: at_rate(0.006, rate),
        }
    }

    /// A lighter mouthpiece can let the pulse die more quickly
    /// after the pressure falls below the threshold.
    pub fn with_fall(mut self, share: f32) -> Self {
        self.fall = share;
        self
    }

    /// The tube keeps the lips near the note until the player reaches
    /// the next partial. A slur carries the phase over the break.
    /// Two thresholds (Schmitt, 1938) keep a wavering wheel from
    /// switching back and forth. A fresh attack picks its own note.
    #[inline]
    pub fn slur(&mut self, lip: f32, partial: f32, strike: bool) -> f32 {
        if lip == 0.0 && self.shift == 0.0 {
            self.neighbour = 0;
            self.settled = true;
            return 1.0;
        }
        if lip.abs() > 0.72 {
            self.neighbour = if lip > 0.0 { 1 } else { -1 };
        } else if strike || lip * f32::from(self.neighbour) <= 0.68 {
            self.neighbour = 0;
        }
        let step = if self.neighbour == 0 {
            0.18 * lip
        } else {
            f32::from(self.neighbour)
        };
        let next = step / partial;
        let before = self.shift;
        self.shift = kudelma_dsp::filter::flushed(self.shift + self.glide * (next - self.shift));
        self.settled = self.shift == before;
        1.0 + self.shift
    }

    /// A held note can keep the same pipe length once the glide ends.
    #[inline]
    pub fn slur_has_settled(&self) -> bool {
        self.settled
    }

    /// A width proportional to the frequency keeps the lip open
    /// for the same share of the period on different notes.
    #[inline(always)]
    pub fn buzz(&mut self, hz: f32, pressure: f32, width: f32, first: f32) -> f32 {
        let drive = (pressure - 0.28).min(0.39);
        let speed = if drive < 0.0 {
            self.fall * self.speed
        } else {
            self.speed
        };
        let strength = self.amplitude.tick(speed, drive);
        let base = sine(self.phase.tick(Phasor::step_for(hz, self.rate)));
        let ratio = (width / hz.max(12.0)).clamp(0.36, 45.0);
        let opening = ratio * ratio * (1.0 - base);
        strength * (deficit(opening) + first * base)
    }
}

/// The flow u as a fraction of its maximum obeys u = x sqrt(1 - u),
/// with the opening x in units of the steady pressure's square root.
/// The radiated pulse is its shortfall 1 - u. Rationalising the root
/// keeps the loss of flow accurate for a wide opening.
#[inline]
fn deficit(x: f32) -> f32 {
    let twice = (x * x + 4.0).sqrt() + x;
    4.0 / (twice * twice)
}
