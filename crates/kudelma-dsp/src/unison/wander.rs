//! How a copy's pitch wanders: from goal to goal, each trip at a speed of its
//! own.

use crate::exact::exp2_unrounded;
use crate::random::Rng;

/// How long a place takes to stop, in seconds, when it has the room. A turn
/// takes this long twice: long enough to see that it slows, turns, and goes.
const TURN: f64 = 0.6;

/// How much of the reach it may take to stop. A place that goes fast in a small
/// reach turns sooner, or it would never get to its speed.
const ROOM: f64 = 0.15;

/// The least reach that [`ROOM`] is taken of, in cents. A smaller one is not
/// heard as movement.
const LEAST_REACH: f64 = 1.0;

/// The longest step it moves on by at once, in seconds, so a step is always
/// well within a turn.
const LONGEST_STEP: f64 = 0.02;

/// How uneven the speeds are: a trip goes from the speed that is asked for
/// divided by this to that speed times this.
pub(super) const UNEVEN: f64 = 1.3;

/// [`UNEVEN`] in octaves: its logarithm to base 2.
const UNEVEN_OCTAVES: f64 = 0.378_511_623_253_729_8;

/// A place that wanders between seeded goals.
///
/// The goals are even from `-reach` to `reach`. The way to a goal takes as long
/// as it is far, so a near goal is not slow nor a far one fast, as it is when
/// each takes the same time ([`crate::random::Drift`]). Each trip draws its own
/// speed, even in ratio around the one asked for ([`UNEVEN`]), so the places do not move in
/// step, as living things do not.
///
/// It speeds up and slows down at one rate, the same on every trip. So
/// from any speed it can say where it would stop. It takes its next goal when
/// that point reaches the goal: if the next one lies further on, it goes on
/// with no pause, and if it lies behind, it stops at the goal and comes back.
/// Either way it stays within the reach. Built from first principles: a body
/// that brakes evenly from the speed `v` with the force `f` stops `v² / 2f` on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Wander {
    /// Where it is, in the unit of the reach.
    at: f64,
    /// How fast it goes, signed, in that unit a second.
    speed: f64,
    /// The goal, from -1 to 1 of the reach.
    goal: f64,
    /// How this trip's speed differs: from -1, the slowest, to 1, the
    /// fastest.
    pace: f64,
    /// 1 on the way up to the goal, and -1 on the way down.
    heading: f64,
    /// How much its speed may change in a second.
    force: f64,
    rng: Rng,
    /// True until the first move after a reset, which starts at a goal.
    fresh: bool,
}

impl Wander {
    /// A wander from `seed`.
    pub(super) fn new(seed: u32) -> Self {
        Self {
            at: 0.0,
            speed: 0.0,
            goal: 0.0,
            pace: 0.0,
            heading: 1.0,
            force: 0.0,
            rng: Rng::new(seed),
            fresh: true,
        }
    }

    /// Takes its goals from `seed` from the next one on. The place and the way
    /// to the goal stay.
    pub(super) fn reseed(&mut self, seed: u32) {
        self.rng = Rng::new(seed);
    }

    /// The place now, then on by `seconds`, within `reach` and at about `speed`
    /// a second, which is above 0. Both may change at any time, and its own
    /// speed never jumps. A place left outside a reach that shrank comes back in
    /// at the speed it wanders at.
    pub(super) fn tick(&mut self, reach: f64, speed: f64, seconds: f64) -> f64 {
        if self.fresh {
            self.fresh = false;
            self.force = force(reach, speed);
            self.at = self.draw() * reach;
            self.depart(reach);
        }
        self.ease(reach, speed);
        if (self.goal * reach - self.stop(self.force)) * self.heading <= 0.0 {
            self.depart(reach);
        }
        let now = self.at;
        let step = seconds.min(LONGEST_STEP);
        let change = self.force * step;
        // With no reach it comes to rest, exactly.
        if reach == 0.0 && self.at.abs() <= 2.0 * change * step && self.speed.abs() <= 2.0 * change {
            self.at = 0.0;
            self.speed = 0.0;
            return now;
        }
        let before = self.speed;
        let trip = self.heading * speed * exp2_unrounded(self.pace * UNEVEN_OCTAVES);
        self.speed += (trip - before).clamp(-change, change);
        self.at += 0.5 * (before + self.speed) * step;
        now
    }

    /// Sets out for a new goal, at a new speed.
    fn depart(&mut self, reach: f64) {
        self.goal = self.draw();
        self.pace = self.draw();
        self.heading = if self.goal * reach < self.stop(self.force) {
            -1.0
        } else {
            1.0
        };
    }

    /// Sets the force for the speed that is asked for. After a turn down from a
    /// higher one, the greater force stays until the place can stop within `reach`
    /// without it, or it would run on far past the reach.
    fn ease(&mut self, reach: f64, speed: f64) {
        let force = force(reach, speed);
        let fits = self.speed.abs() <= UNEVEN * speed && self.stop(force).abs() <= reach.max(LEAST_REACH);
        if force >= self.force || fits {
            self.force = force;
        }
    }

    /// Where it would stop from here with `force` against it.
    fn stop(&self, force: f64) -> f64 {
        self.at + self.speed * self.speed.abs() / (2.0 * force)
    }

    /// A random value from -1 to 1.
    fn draw(&mut self) -> f64 {
        f64::from(self.rng.draw()) * 2.0 - 1.0
    }
}

/// How much the speed changes in a second on the way to `speed` and to a stop:
/// enough to stop within [`TURN`] and within [`ROOM`] of `reach`.
fn force(reach: f64, speed: f64) -> f64 {
    let room = ROOM * reach.max(LEAST_REACH);
    (speed / TURN).max(speed * speed / (2.0 * room))
}

#[cfg(test)]
mod tests;
