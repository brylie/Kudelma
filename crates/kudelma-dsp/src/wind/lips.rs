//! A brass player's lip, after N. H. Fletcher (1999), sections 3 and
//! 7. A locked resonance sets the period. Equation 7.3 gives the
//! flow for lips whose opening follows a sine.
//!
//! The weak return uses the damped comb of J. A. Moorer (1979).
//! Its delay is one trip down the bore and back. The shares, cutoff
//! frequencies and valve contact times come from our own trials.
//! See docs/research/2026-12-29-moving-wind-harmonics.md.

#[cfg(test)]
mod tests;

use super::{
    air::{Mode, ease},
    at_rate,
};
use crate::{oscillator::sine, phase::Phasor};

/// Keep some headroom in the vibrating lip even on a strong note.
#[inline]
pub fn drive(pressure: f32) -> f32 {
    ease(pressure, 0.56, 0.13)
}

/// Steady energy above the loss, at an ordinary playing pressure.
#[inline]
pub fn energy_at(normal: f32) -> f32 {
    drive(normal) - Lips::THRESHOLD
}

/// A resonance that the player's lips can leave for a neighbouring one.
#[derive(Debug, Clone, Copy)]
pub struct Lips {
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
    /// The lip starts when pressure overcomes this loss.
    pub const THRESHOLD: f32 = 0.28;

    /// How strongly the lip is vibrating, independent of phase.
    #[inline]
    pub fn energy(&self) -> f32 {
        self.amplitude.energy()
    }

    /// An instrument at rest. The onset rate depends on the bore.
    #[inline]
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
    #[inline]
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
        self.shift = crate::filter::flushed(self.shift + self.glide * (next - self.shift));
        self.settled = self.shift == before;
        1.0 + self.shift
    }

    /// A held note can keep the same pipe length once the glide ends.
    #[inline]
    pub fn slur_has_settled(&self) -> bool {
        self.settled
    }

    /// The lip position at the start of this frame. It is already
    /// known while the player sets the speed for the next frame.
    #[inline]
    pub fn position(&self) -> f32 {
        sine(self.phase.phase() as f32)
    }

    /// A width proportional to the frequency keeps the lip open
    /// for the same share of the period on different notes.
    #[inline(always)]
    pub fn buzz(&mut self, hz: f32, pressure: f32, width: f32, first: f32) -> f32 {
        let position = self.position();
        let (strength, missing) = self.pulse(position, hz, drive(pressure), width);
        strength * (missing + first * position)
    }

    /// The mode's amplitude and the fraction missing from a full
    /// flow. Use the position at the start of this frame and advance
    /// once. A player can shape the flow before scaling the pulse.
    #[inline(always)]
    pub fn pulse(&mut self, position: f32, hz: f32, pressure: f32, width: f32) -> (f32, f32) {
        let drive = (pressure - Self::THRESHOLD).min(0.39);
        let speed = if drive < 0.0 {
            self.fall * self.speed
        } else {
            self.speed
        };
        let strength = self.amplitude.tick(speed, drive);
        self.phase.advance(Phasor::step_for(hz, self.rate));
        let ratio = (width / hz.max(12.0)).clamp(0.36, 45.0);
        let opening = ratio * ratio * (1.0 - position);
        (strength, deficit(opening))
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

/// The top of a compression wave catches the leading edge as it
/// travels out through the bore (Hirschberg et al., 1996). Keep the
/// first correction in the slope of the squared pulse. See
/// docs/research/2026-12-29-moving-wind-harmonics.md.
#[derive(Debug, Clone, Copy)]
pub struct Wavefront {
    steep: f32,
    history: [f32; 4],
}

impl Wavefront {
    /// Scale the delay in seconds for the time between samples.
    #[inline]
    pub fn new(rate: f32, seconds: f32) -> Self {
        Self {
            steep: seconds * rate / 12.0,
            history: [0.0; 4],
        }
    }

    /// Our pulse is the loss of flow, so subtract the correction.
    /// Take a centred difference over five samples. Using just the
    /// nearest two neighbours dulled the edge at 44.1 kHz.
    #[inline]
    pub fn tick(&mut self, pulse: f32, pressure: f32) -> f32 {
        let [a, b, centre, d] = self.history;
        self.history = [b, centre, d, pulse];
        let slope = 8.0 * (d * d - b * b) - (pulse * pulse - a * a);
        centre - self.steep * pressure * slope
    }
}

/// The wave returning from the flare loses high frequencies as it
/// travels. It reinforces some partials more than their neighbours.
#[derive(Debug)]
pub struct Return {
    waves: Box<[f32]>,
    head: usize,
    trip: f32,
    loss: f32,
    low: f32,
}

impl Return {
    /// Round trip from the mouthpiece to the flare of the open bore.
    /// Even the trombone at full extension with its trigger down
    /// uses less than twice the open length.
    #[inline]
    pub fn new(rate: f32, fundamental: f32, cutoff: f32) -> Self {
        debug_assert!(rate.is_finite() && fundamental.is_finite() && fundamental > 0.0);
        debug_assert!(cutoff.is_finite() && cutoff > 0.0 && rate > 0.0);
        let trip = rate / fundamental;
        let size = ((2.0 * trip) as usize + 2).next_power_of_two();
        Self {
            waves: vec![0.0; size].into_boxed_slice(),
            head: 0,
            trip,
            loss: super::per_sample(1.0 / (std::f32::consts::TAU * cutoff), rate),
            low: 0.0,
        }
    }

    /// The note is already locked. Let a little of the return wave
    /// colour it. A slide or valve changes the time of return. A lip
    /// slur does not. The effective ends of the tube can shift a
    /// little as the player blows. A two-point read is enough for
    /// the damped wave.
    #[inline]
    pub fn ring(&mut self, signal: f32, length: f32, amount: f32) -> f32 {
        let delay = self.trip * length;
        let whole = delay as usize;
        let mask = self.waves.len() - 1;
        let at = self.head.wrapping_sub(whole) & mask;
        let now = self.waves[at];
        let before = self.waves[at.wrapping_sub(1) & mask];
        let delayed = now + (before - now) * (delay - whole as f32);
        self.low = crate::filter::flushed(self.low + self.loss * (delayed - self.low));
        self.waves[self.head] = signal + 0.36 * self.low;
        self.head = (self.head + 1) & mask;
        signal + amount * self.low
    }

    /// Clear the travelling wave without replacing the delay line.
    pub(super) fn reset(&mut self) {
        self.waves.fill(0.0);
        self.head = 0;
        self.low = 0.0;
    }

    /// Copy the wave between two instances of the same bore and rate.
    pub(super) fn copy_from(&mut self, other: &Self) {
        self.waves.copy_from_slice(&other.waves);
        self.head = other.head;
        self.low = other.low;
    }

    /// Storage besides the player.
    #[inline]
    pub fn bytes(&self) -> usize {
        size_of_val(self.waves.as_ref())
    }
}

/// Turbulence at the lips. The air loses the top of its spectrum
/// before it reaches the bell. Scale the noise for equal power in
/// the same band at different rates.
#[derive(Debug, Clone, Copy)]
pub struct Air {
    seed: u32,
    start: u32,
    low: f32,
    shade: f32,
    wind: f32,
}

impl Air {
    /// Choose the depth of the roll-off and the player's random stream.
    #[inline]
    pub fn new(rate: f32, seconds: f32, seed: u32) -> Self {
        Self {
            seed,
            start: seed,
            low: 0.0,
            shade: super::per_sample(seconds, rate),
            wind: (rate / 48_000.0).sqrt(),
        }
    }

    /// A change of player gives a different stream.
    #[inline]
    pub fn choose(&mut self, mix: u32) {
        self.seed = (self.start ^ mix).max(1);
    }

    /// Smooth before applying the breath envelope so silence stays silent.
    #[inline]
    pub fn tick(&mut self) -> f32 {
        let white = crate::noise::next_white(&mut self.seed);
        self.low += self.shade * (white - self.low);
        self.low * self.wind
    }
}

/// A piston or a rotary valve can touch either stop. The contact
/// excites the air in the instrument for a few milliseconds.
#[derive(Debug, Clone, Copy)]
pub struct Stops<const N: usize> {
    last: [i8; N],
    level: f32,
    decay: f32,
}

impl<const N: usize> Stops<N> {
    /// The valves start up. Listen for contact at the gesture rate.
    #[inline]
    pub fn new(rate: f32, seconds: f32) -> Self {
        let decay = 1.0 - super::per_sample(seconds, super::breath::gesture_rate(rate));
        Self {
            last: [-1; N],
            level: 0.0,
            decay,
        }
    }

    /// Each position runs from 0 (open) to 1 (down).
    /// Let a valve move clear before it can hit the same stop again.
    /// A slide has no stop in this range and does not go through here.
    #[inline]
    pub fn contact(&mut self, positions: [f32; N]) -> f32 {
        self.level = crate::filter::flushed(self.level * self.decay);
        for (seat, position) in self.last.iter_mut().zip(positions) {
            debug_assert!((0.0..=1.0).contains(&position));
            let next = if position >= 0.99 {
                1
            } else if position <= 0.01 {
                -1
            } else if (0.05..0.95).contains(&position) {
                0
            } else {
                *seat
            };
            if next != 0 && *seat != next {
                self.level = 1.0;
            }
            *seat = next;
        }
        self.level
    }
}
