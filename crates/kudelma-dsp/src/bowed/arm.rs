//! The arm that draws the bow: how fast the bow moves, how it is weighted, and
//! how much of it is used.

use crate::filter::flushed;
use crate::share::per_sample;

/// The fastest the arm can draw the bow, in m/s.
const FASTEST: f32 = 1.0;

/// How fast the weight comes on and goes off, as time constants in seconds.
const WEIGHT_ON: f32 = 0.004;
const WEIGHT_OFF: f32 = 0.03;

/// The most of its length a bow may need to slow down, so that it never has to
/// turn both ways at once. A little less than half.
const HALF_A_BOW: f32 = 0.49;

/// The arm: how fast the bow moves, how it is weighted, and how much of it is
/// used.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Arm {
    rate: f32,
    beat: f32,
    /// How long the bow is, in metres, and how much of it a sample uses at 1 m/s.
    length: f32,
    uses: f32,
    /// The bow's speed now, in m/s.
    pub(super) speed: f32,
    /// How much of the weight is on the string, from 0 to 1.
    pub(super) on: f32,
    /// How much of the bow is used, from 0 to 1.
    pub(super) used: f32,
    /// Which way a drawn bow goes: 1 or -1.
    pub(super) way: f32,
    /// Where the arm was, and how fast it moves, smoothed.
    last: Option<f32>,
    pub(super) moved: f32,
    smooth: f32,
    landing: f32,
    lifting: f32,
    /// The last request, the speed that fits and the distance needed to stop.
    last_drawn: f32,
    last_most: f32,
    limited: f32,
    needs: f32,
}

impl Arm {
    /// Takes a bow of `length` metres, with as much of it used as of the last one.
    pub(super) fn take(&mut self, length: f32) {
        self.length = length;
        // A new length changes the stopping distance. The acceleration
        // is always positive, so zero forces a fresh calculation.
        self.last_most = 0.0;
        self.uses = 1.0 / (length * self.rate);
    }

    /// An arm at rest, with a bow of `length` metres in the air at its start.
    pub(super) fn new(length: f32, rate: f32) -> Self {
        Self {
            rate,
            beat: rate.recip(),
            length,
            uses: 1.0 / (length * rate),
            speed: 0.0,
            on: 0.0,
            used: 0.0,
            way: 1.0,
            last: None,
            moved: 0.0,
            smooth: per_sample(0.004, rate),
            landing: per_sample(WEIGHT_ON, rate),
            lifting: per_sample(WEIGHT_OFF, rate),
            last_drawn: 0.0,
            last_most: 0.0,
            limited: 0.0,
            needs: 0.0,
        }
    }

    /// Takes what has faded far enough to 0. Asked now and then, as the arm is slow.
    #[inline]
    pub(super) fn rest(&mut self) {
        self.moved = flushed(self.moved);
        self.speed = flushed(self.speed);
        self.on = flushed(self.on);
    }

    /// The bow's speed in the next sample. `drawn`
    /// is the speed asked for while a note is held, `place` where the arm is,
    /// from -1 to 1, `most` how fast the speed may change, in m/s²,
    /// and `bows` whether an arm that moves bows.
    #[inline]
    pub(super) fn tick(&mut self, drawn: f32, place: f32, gate: bool, turns: bool, most: f32, bows: bool) -> f32 {
        // After the arm settles, a stationary control adds no motion.
        if self.moved != 0.0 || self.last != Some(place) {
            let moved = (place - self.last.unwrap_or(place)) * 0.5 * self.length * self.rate;
            self.last = Some(place);
            let moved = if bows { moved.clamp(-FASTEST, FASTEST) } else { 0.0 };
            self.moved += self.smooth * (moved - self.moved);
        }
        let mut drawn = if gate { drawn } else { 0.0 };
        if turns {
            // A bow that gathers speed slowly draws no faster than lets it speed
            // up in one half of its length and slow down in the other.
            // The distance depends on speed squared. Reversing the
            // direction leaves it unchanged. Keep following the arm
            // every sample, even when both inputs stay still.
            if drawn != self.last_drawn || most != self.last_most {
                self.last_drawn = drawn;
                self.last_most = most;
                let fits = (2.0 * HALF_A_BOW * most * self.length).sqrt();
                self.limited = drawn.clamp(-fits, fits);
                self.needs = self.limited * self.limited / (2.0 * most) / self.length;
            }
            drawn = self.limited * self.way;
            let needs = self.needs;
            if drawn > 0.0 && self.used + needs >= 1.0 || drawn < 0.0 && self.used - needs <= 0.0 {
                self.way = -self.way;
                drawn = -drawn;
            }
        }
        // An arm that moves goes as fast as it likes.
        let wanted = drawn + self.moved;
        let step = most.max(8.0 * self.moved.abs()) * self.beat;
        self.speed += (wanted - self.speed).clamp(-step, step);
        self.used += self.speed * self.uses;
        self.used = if turns {
            self.used.clamp(0.0, 1.0)
        } else {
            self.used - self.used.floor()
        };
        let playing = gate || self.moved.abs() > 1e-3;
        let (to, share) = if playing {
            (1.0, self.landing)
        } else {
            (0.0, self.lifting)
        };
        self.on += share * (to - self.on);
        self.speed
    }
}

#[cfg(test)]
mod tests;
