//! A player's small adjustments between breaths. The instrument
//! decides how these affect a lip, a reed or a jet.
//!
//! Join seeded draws by cubic Hermite interpolation with zero slopes
//! at both ends. The polynomial is fixed by those slopes and the two
//! values. Differentiate it to find the speed. The paths, timings and
//! shares in each instrument are our own experiments with held notes.
//! See docs/research/2026-12-29-moving-wind-harmonics.md.

use super::breath::{Ramp, gesture_rate};
use crate::noise::next_white;

#[cfg(test)]
mod tests;

/// A smooth movement between two draws from a repeatable stream.
#[derive(Debug, Clone, Copy)]
struct Path {
    seed: u32,
    pace: f32,
    step: f32,
    at: f32,
    start: f32,
    end: f32,
}

impl Path {
    /// Start at rest and choose where to go with the first breath.
    fn new(rate: f32, hz: f32) -> Self {
        let pace = hz / gesture_rate(rate);
        Self {
            seed: 1,
            pace,
            step: pace,
            at: 1.0,
            start: 0.0,
            end: 0.0,
        }
    }

    /// One stream per movement. Changing the sample rate can change
    /// the order in which the paths need their next draw.
    fn choose(&mut self, seed: u32) {
        self.seed = seed.max(1);
    }

    /// Position and rate of change. Let the player take a little
    /// more or less time on each move. Following the slope gives a
    /// pitch motion whose integral stays bounded through a long note.
    #[inline]
    fn step(&mut self) -> (f32, f32) {
        if self.at >= 1.0 {
            self.start = self.end;
            self.end = next_white(&mut self.seed);
            let next = self.pace * (1.0 + 0.23 * next_white(&mut self.seed));
            self.at = (self.at - 1.0) * (next / self.step);
            self.step = next;
        }
        let t = self.at;
        self.at += self.step;
        let delta = self.end - self.start;
        (
            self.start + delta * t * t * (3.0 - 2.0 * t),
            delta * 6.0 * t * (1.0 - t) * (self.step / self.pace),
        )
    }
}

/// A slower change of focus, an adjustment of tension, the width
/// of the opening and a quicker variation at the edge.
#[derive(Debug, Clone, Copy)]
pub struct Embouchure<const N: usize> {
    salt: u32,
    seed: u32,
    started: bool,
    focus: Path,
    flex: Path,
    opening: Path,
    edge: Path,
    ramp: Ramp<N>,
}

impl<const N: usize> Embouchure<N> {
    /// Start a player at rest.
    #[inline]
    pub fn new(rate: f32, salt: u32, rest: [f32; N]) -> Self {
        Self {
            salt,
            seed: salt,
            started: false,
            focus: Path::new(rate, 2.24),
            flex: Path::new(rate, 10.3),
            opening: Path::new(rate, 8.7),
            edge: Path::new(rate, 29.1),
            ramp: Ramp::new(rest),
        }
    }

    /// Keep the movement smooth on a repeated key. Each instrument,
    /// seed and voice takes a different path, even in unison.
    #[inline]
    pub fn strike(&mut self, hz: f32, mix: Option<u32>) {
        self.started = true;
        if let Some(key) = mix {
            self.seed = self.salt ^ key;
        }
        self.seed = (self.seed ^ hz.to_bits().wrapping_mul(2_654_435_761)).max(1);
        for path in [&mut self.focus, &mut self.flex, &mut self.opening, &mut self.edge] {
            next_white(&mut self.seed);
            path.choose(self.seed.wrapping_mul(3_266_489_917));
        }
    }

    /// Only the interpolation runs at audio rate. The instrument
    /// turns these gestures into changes of pitch, drive and colour.
    #[inline(always)]
    pub fn tick(&mut self, shape: impl FnOnce(f32, f32, f32, f32) -> [f32; N]) -> [f32; N] {
        self.tick_with_speed(|focus, tension, jaw, grain, _| shape(focus, tension, jaw, grain))
    }

    /// Also give the signed speed of the change in focus. Measure
    /// it per nominal movement, like the tension path. A peak
    /// can then lead or follow the opening of a reed without
    /// a second source of random motion.
    #[inline(always)]
    pub fn tick_with_speed(&mut self, shape: impl FnOnce(f32, f32, f32, f32, f32) -> [f32; N]) -> [f32; N] {
        self.ramp.tick(|| {
            // Idle copies do not yet know the seed or voice of their
            // first key. Keep their movement at rest until they do.
            if !self.started {
                return shape(0.0, 0.0, 0.0, 0.0, 0.0);
            }
            let (focus, speed) = self.focus.step();
            let (_, tension) = self.flex.step();
            let (opening, _) = self.opening.step();
            let (grain, _) = self.edge.step();
            shape(focus, tension, opening, grain, speed)
        })
    }
}

/// How much of the rounded start of the note remains.
#[inline]
pub fn settling(age: f32, start: f32, end: f32) -> f32 {
    let t = ((age - start) / (end - start)).clamp(0.0, 1.0);
    1.0 - t * t * (3.0 - 2.0 * t)
}

/// The resonance draws the pitch back as it approaches the edge
/// of the slot. Leave small adjustments alone. Beyond that point
/// the extra bend x falls to x / (1 + x / room). The limit applies
/// only to the wandering pitch of a held note, never to a slur.
#[inline]
pub fn centred(bend: f32) -> f32 {
    let extra = (bend.abs() - 0.0017).max(0.0);
    bend - (extra * extra / (0.00135 + extra)).copysign(bend)
}
