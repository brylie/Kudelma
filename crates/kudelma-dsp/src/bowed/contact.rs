//! Contact between the moving string and the bow hair or a plucking finger.

use super::{State, flushed, sin_cos};
use std::f32::consts::PI;

/// Friction as a share of the bow's weight: while they stick, at high speed, and
/// the sliding speed, in m/s, at which half of the difference is gone (Guettler,
/// 2002).
pub(super) const STICKING: f32 = 1.0;
pub(super) const SLIDING: f32 = 0.5;
pub(super) const HALVED_AT: f32 = 0.1;

/// How far the hair slides, in metres, while the friction changes by two
/// thirds. Our own number, as the next is.
const WEARS: f32 = 2e-5;
/// How long it takes, in seconds, to come back when the hair is at rest.
const HEALS: f32 = 1e-4;

/// How hard the string is to twist compared with how hard it is to push aside. Between
/// 2 and 4 on real strings.
const TWIST: f32 = 3.0;

/// How much of a twist comes back from the ends of the string, and how soon, in
/// periods of the note. A twist runs several times as fast as the wave, and dies
/// much sooner. One filter stands for all its ways back.
const UNTWISTS: f32 = 0.95;
pub(super) const TWIST_PERIODS: f32 = 0.1;

/// How long a finger rests on the string before it plucks, in seconds. It takes
/// half of each wave that passes, so plucks do not pile up.
pub(super) const TOUCHES: f32 = 0.006;

/// How far a finger pulls the string, as the speed of the wave it lets go, in
/// m/s, how long it takes to slip off, and how soon the string is back at its
/// place, in seconds.
const PLUCKED: f32 = 1.6;
const SLIPS_OFF: f32 = 0.0008;
pub(super) const COMES_BACK: f32 = 0.3;

/// The grip recovers at a constant rate while the hair sticks.
pub(super) fn recovery(rate: f32) -> f32 {
    let worn = (1.0 / HEALS) * rate.recip();
    worn / (1.0 + worn)
}

impl State {
    /// What a finger adds to the string, where the wave would be `free`. It rests
    /// there, pulls, and lets go: a step, as a pulled string springs back, which
    /// is round as the finger is.
    #[inline]
    pub(super) fn finger(&mut self, free: f32) -> f32 {
        if self.touching > 0.0 {
            self.touching -= self.beat;
            // The string comes back to the finger, from the last pluck's place.
            self.pulled = flushed(self.pulled * self.home);
            return self.pulled - 0.5 * free;
        }
        if self.slipping > 0.0 {
            let before = self.slipping;
            self.slipping = (self.slipping - self.beat / SLIPS_OFF).max(0.0);
            let round = |x: f32| 0.5 - 0.5 * sin_cos(PI * x).1;
            self.pulled += PLUCKED * self.pull * (round(before) - round(self.slipping));
        } else {
            self.pulled = flushed(self.pulled * self.back);
        }
        self.pulled
    }

    /// What a bow at speed `bow`, weighted with `force`, adds to the speed of the
    /// string, when the arriving waves alone would move it at `free`.
    #[inline]
    pub(super) fn under_bow(&mut self, bow: f32, force: f32, free: f32) -> f32 {
        // Pushing the string moves it aside and twists it.
        let both = TWIST / (1.0 + TWIST);
        // The twist comes back from both sides.
        let skin = free + 2.0 * self.twist;
        let gap = (bow - skin).abs();
        // The friction holds up to its grip. Past that the hair slides.
        let push = 0.5 * force / both;
        // A positive gap beyond the grip is the slip speed.
        let slip = gap - push * self.grip;
        // The hair sticks for much of the stroke. Then the target is
        // exactly STICKING and both divisions have constant arguments.
        if slip <= 0.0 {
            self.grip += self.heal * (STICKING - self.grip);
        } else {
            let to = SLIDING + (STICKING - SLIDING) / (1.0 + slip * (1.0 / HALVED_AT));
            // The grip goes to what this speed leaves, as the hair slides or rests.
            let worn = (slip * (1.0 / WEARS) + 1.0 / HEALS) * self.beat;
            self.grip += worn / (1.0 + worn) * (to - self.grip);
        }
        // The grip of this sample, not of the last one, holds the string.
        // The hair is rough, but quiet while it rests on the string.
        let slides = (STICKING - self.grip) * (1.0 / (STICKING - SLIDING));
        let rough = 1.0 + slides * self.rough * (2.0 * self.hair.draw() - 1.0);
        let given = gap.min(push * self.grip * rough);
        let shares = (bow - skin).signum() * both;
        let given = given * shares;
        let away = self.twist + given * (1.0 / TWIST);
        self.twist += self.untwist * (-UNTWISTS * away - self.twist);
        given
    }
}
