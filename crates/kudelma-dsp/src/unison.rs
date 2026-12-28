//! Unison: one to eight copies of one oscillator, each a little out of tune
//! with the others, so together they beat and shimmer.
//!
//! The copies all read one phase, `φ`, and copy `k` reads it at `φ + δₖ`. Its
//! place `δₖ` gathers each frame the copy's extra cycles, `(rₖ − 1)` times the
//! step of `φ`, where `rₖ` is its pitch over the oscillator's. So at any one
//! frame the sum of the copies is still a function of `φ` alone. Phase
//! modulation moves every copy, a phase from anywhere is detuned by its own
//! speed, and hard sync restarts the sum in one run ([`Together`]). The
//! partials of [`crate::additive`] gather their places in the same way.
//!
//! **The number of copies is continuous.** At `n + p`, with `p` from 0 to 1,
//! `n` copies are full and one more is at `p` of their level.
//!
//! - **The level** is that of one copy: the gains keep the sum of their
//!   squares at 1 at every number of copies, since signals that are not alike
//!   add in power ([`crate::blend::unison_gain`]).
//! - **The pitches** of `n` full copies stand evenly between the detune below
//!   and above the oscillator's ([`crate::blend::spread_offset`]). One more
//!   comes in at the top, and the others move down to make room, by `p²` of
//!   the way to where they stand among `n + 1`. All `n + 1` even places add up
//!   to 0 with the top one at 1, so the other `n` add up to `−1`, and at `p²`
//!   of the way to `−p²`. The new copy has the power `p²` at 1, so the centre of
//!   the pitches, weighted by power, is the oscillator's at every value.
//! - **The drift.** Each copy wanders on its own from goal to goal, each trip
//!   at a speed of its own around the one that is set, so a far goal takes
//!   longer than a near one. How far and how fast are settings.
//! - **The places** start a quarter of a cycle from the sum of the copies
//!   before, give or take a little, by the seed. Two sines a quarter apart add
//!   in power, exactly, so the sound starts neither with a peak, as it does
//!   when the copies start together, nor in a hole where they cancel. From
//!   there on they beat, so the level at any later moment is any of theirs.
//!
//! **The sides.** Each copy also has a gain for the right side. `stereo` says how
//! far each copy stands from the centre, in the order of the pitches: the lowest
//! at the left, the highest at the right, and the other way round below 0. So a
//! caller with several voices can mirror every other one, and voices on one
//! note do not lean to a side. A copy at place `x`, from -1 to 1, has
//! `1 - x` of its mono power on the left and `1 + x` on the right, so its gains
//! are the square roots of those. At 0 both sides are the mono sum, bit for bit.
//! The places, weighted by power, add up to 0 at every number of copies, as the
//! pitches do, so each side alone keeps the power of the mono sum.
//!
//! A copy that is not heard costs nothing and keeps its place, so nothing ever
//! restarts. Back at one copy, that copy's place creeps home to 0, by
//! [`HOME`] of its speed. Then [`Unison::is_plain`] is true, and a caller plays
//! its wave as if there were no unison at all.
//!
//! The pitches and the gains are worked out every [`TICK_SECONDS`], in whole
//! frames counted from the start, so the block size does not matter. A pitch that
//! steps moves no place, so it never clicks. The gains move on straight lines.
//! The number of copies is taken as it is: a caller that lets it jump smooths
//! it first, as it does its other parameters.
//!
//! Built from first principles. The beating of two tones is that of H. von
//! Helmholtz, *On the Sensations of Tone*, 1885; the source of the gain law is
//! in [`crate::blend`]. See `docs/learn/unison.md`.
//!
//! ```
//! use kudelma_dsp::oscillator::sine;
//! use kudelma_dsp::unison::{Settings, Unison};
//!
//! // Three sines around 220 Hz at 48 kHz.
//! let mut unison = Unison::new(48_000.0, 1);
//! let settings = Settings { copies: 3.0, ..Settings::DEFAULT };
//! let step = 220.0 / 48_000.0;
//! let mut phase = 0.0_f64;
//! for _ in 0..480 {
//!     let copies = unison.tick(settings, step);
//!     let sum: f32 = copies.iter().map(|copy| copy.gain * sine((phase + copy.now) as f32)).sum();
//!     assert!(sum.abs() <= 3.0_f32.sqrt() + 1e-3);
//!     phase = (phase + step).fract();
//! }
//! ```

use crate::blend::spread_offset;
use crate::exact::exp2_unrounded;
use crate::hard_sync::Wave;
use crate::random::{Rng, fold_wide};

mod wander;
use wander::Wander;

/// The most copies a [`Unison`] plays.
pub const MOST_COPIES: usize = 8;

/// The widest detune, in cents: the outer copies a semitone either way.
pub const MOST_DETUNE: f64 = 100.0;

/// How far a copy wanders at the most, in cents, with the drift at 1. Its
/// goals are even from this below to this above.
pub const MOST_DRIFT: f64 = 20.0;

/// The slowest and the fastest a copy wanders, in cents a second.
pub const DRIFT_SPEEDS: [f64; 2] = [0.5, 50.0];

/// How far apart the pitches and the gains are worked out, in seconds: 32
/// frames at 48 kHz, far faster than any drift. A gain takes this long to reach
/// a new value, so it is a time, and a jump sounds the same at every rate.
pub const TICK_SECONDS: f64 = 32.0 / 48_000.0;

/// How much faster or slower than the shared phase the last copy runs on its
/// way home: 5 cents. Half a cycle, the farthest it can be, takes 172 cycles
/// of the oscillator: 0.4 s at 440 Hz, and 9 s at 20 Hz.
pub const HOME: f64 = 0.0029;

/// How far a first place may be from its quarter cycle, in cycles, either way.
const LOOSE: f64 = 1.0 / 64.0;

/// How far the sum of `k + 1` sines, each a quarter cycle from the sum of
/// those before, turns when the next one joins, in cycles: `atan(1 / √(k + 1))`
/// over a turn.
const TURNS: [f64; MOST_COPIES - 1] = [
    0.125,
    0.097_956_6,
    0.083_333_3,
    0.073_791_8,
    0.066_930_1,
    0.061_687_9,
    0.057_513_4,
];

/// What the player sets.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Settings {
    /// How many copies play, from 1 to [`MOST_COPIES`]. Between two whole
    /// numbers, one copy is part way in.
    pub copies: f32,
    /// How far the outer copies are from the pitch, in cents, from 0 to
    /// [`MOST_DETUNE`].
    pub detune: f64,
    /// How far each copy wanders, from 0 to 1 ([`MOST_DRIFT`]).
    pub drift: f64,
    /// How fast each copy wanders, in cents a second, within [`DRIFT_SPEEDS`].
    pub drift_speed: f64,
    /// How far the copies stand apart between left and right, from 0, all in
    /// the middle, to 1, the lowest hard left and the highest hard right.
    /// Below 0 the sides change places, down to -1. Not a number is 0.
    pub stereo: f32,
}

/// `value`, or `lowest` for one under it and for a value that is not a number,
/// which `clamp` would keep.
#[inline]
fn at_least<T: PartialOrd>(value: T, lowest: T) -> T {
    if value > lowest { value } else { lowest }
}

impl Settings {
    /// One copy, and the detune and drift a second one starts with.
    pub const DEFAULT: Self = Self {
        copies: 1.0,
        detune: 14.0,
        drift: 0.3,
        drift_speed: 6.0,
        stereo: 0.0,
    };

    /// The settings with each value held in its range. A value that is not a
    /// number becomes its lowest, and the stereo 0.
    #[inline]
    fn held(self) -> Self {
        Self {
            copies: at_least(self.copies, 1.0).min(MOST_COPIES as f32),
            detune: at_least(self.detune, 0.0).min(MOST_DETUNE),
            drift: at_least(self.drift, 0.0).min(1.0),
            drift_speed: at_least(self.drift_speed, DRIFT_SPEEDS[0]).min(DRIFT_SPEEDS[1]),
            stereo: if self.stereo.is_nan() {
                0.0
            } else {
                self.stereo.clamp(-1.0, 1.0)
            },
        }
    }
}

impl Default for Settings {
    #[inline]
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// One copy for one frame: where it reads the shared phase, and how loud.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CopyAt {
    /// How far ahead of the shared phase it reads, in cycles, from 0 to 1.
    pub now: f64,
    /// The same on the frame before, so a reader knows how far it moved.
    pub before: f64,
    /// Its gain, on the left side or in mono.
    pub gain: f32,
    /// Its gain on the right side.
    pub right: f32,
}

impl CopyAt {
    /// A copy that is not heard.
    const SILENT: Self = Self {
        now: 0.0,
        before: 0.0,
        gain: 0.0,
        right: 0.0,
    };

    /// The oscillator's own wave, as it is.
    const PLAIN: Self = Self {
        gain: 1.0,
        right: 1.0,
        ..Self::SILENT
    };
}

/// The copies heard on one frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Copies {
    all: [CopyAt; MOST_COPIES],
    heard: usize,
}

impl Copies {
    /// The plain wave alone.
    pub const PLAIN: Self = {
        let mut all = [CopyAt::SILENT; MOST_COPIES];
        all[0] = CopyAt::PLAIN;
        Self { all, heard: 1 }
    };

    /// True when the plain wave plays alone, as it is.
    #[inline]
    #[must_use]
    pub fn is_plain(&self) -> bool {
        self.heard == 1 && self.all[0] == CopyAt::PLAIN
    }

    /// Each copy that is heard.
    #[inline]
    pub fn iter(&self) -> core::slice::Iter<'_, CopyAt> {
        self.all[..self.heard].iter()
    }

    /// The copies as the right side hears them: each one's gain is its gain
    /// there.
    #[inline]
    #[must_use]
    pub fn on_the_right(mut self) -> Self {
        for copy in &mut self.all {
            copy.gain = copy.right;
        }
        self
    }
}

/// The copies of a wave as one [`Wave`] of the shared phase, so hard sync
/// makes the sum in one run.
#[derive(Debug, Clone, Copy)]
pub struct Together<W> {
    /// The wave each copy plays.
    pub wave: W,
    /// The copies of this frame.
    pub copies: Copies,
}

impl<W: Wave> Wave for Together<W> {
    #[inline]
    fn value(&self, t: f64) -> f64 {
        if self.copies.is_plain() {
            return self.wave.value(t);
        }
        self.copies
            .iter()
            .map(|copy| f64::from(copy.gain) * self.wave.value(wrap(t + copy.now)))
            .sum()
    }

    #[inline]
    fn jumps(&self, from: f64, to: f64) -> bool {
        self.copies
            .iter()
            .any(|copy| self.wave.jumps(from + copy.now, to + copy.now))
    }
}

/// A gain that moves on straight lines, one for each tick.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Line {
    /// The gain now, the one it is on its way to, and how far it moves in a
    /// frame.
    gain: f32,
    aim: f32,
    slide: f32,
}

impl Line {
    /// Resting at `gain`.
    const fn at(gain: f32) -> Self {
        Self {
            gain,
            aim: gain,
            slide: 0.0,
        }
    }

    /// True while it is not heard, nor about to be.
    #[inline]
    fn is_silent(self) -> bool {
        self.gain == 0.0 && self.aim == 0.0
    }
}

/// What one copy keeps between frames.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Voice {
    /// Its place now and on the frame before, in cycles.
    now: f64,
    before: f64,
    /// Its pitch over the oscillator's, less 1.
    extra: f64,
    /// Its distance from the oscillator's pitch, in cents.
    cents: f64,
    drift: Wander,
    /// How far it is in, from 0 to 1.
    presence: f32,
    /// Its gain on the left and on the right.
    sides: [Line; 2],
}

/// The state of the copies of one oscillator: their number, their places, and
/// their drift.
///
/// It knows nothing of the wave. Each frame, [`Unison::tick`] says where each
/// copy reads the oscillator's phase and how loud it is, and moves on by the
/// step that phase makes. It is plain data, so a copy carries the sound on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Unison {
    voices: [Voice; MOST_COPIES],
    seed: u32,
    /// How long a tick is, in frames and in seconds.
    every: u32,
    tick_seconds: f64,
    /// How many copies play since the last tick.
    count: f32,
    /// Frames until the next tick.
    until: u32,
    /// True while the plain wave plays.
    plain: bool,
    /// True until the first frame after a reset, which has no glide.
    fresh: bool,
}

impl Unison {
    /// One plain copy, at `sample_rate` hertz. The copies start and wander by
    /// `seed`.
    #[inline]
    #[must_use]
    pub fn new(sample_rate: f32, seed: u32) -> Self {
        // A rate that is not one gives a drift that stands still, not NaN.
        let rate = if sample_rate.is_finite() && sample_rate > 1.0 {
            sample_rate
        } else {
            1.0
        };
        let every = (TICK_SECONDS * f64::from(rate)).round().max(1.0) as u32;
        let mut unison = Self {
            voices: core::array::from_fn(|_| Voice {
                now: 0.0,
                before: 0.0,
                extra: 0.0,
                cents: 0.0,
                drift: Wander::new(0),
                presence: 0.0,
                sides: [Line::at(0.0); 2],
            }),
            seed,
            every,
            tick_seconds: f64::from(every) / f64::from(rate),
            count: 1.0,
            until: 0,
            plain: true,
            fresh: true,
        };
        unison.reset();
        unison
    }

    /// Back to the start: the next frame plays the copies its settings ask
    /// for, at their first places, with no glide.
    #[inline]
    pub fn reset(&mut self) {
        // Where the sum of the copies before this one stands, in cycles.
        let mut sum = 0.0;
        for (copy, voice) in self.voices.iter_mut().enumerate() {
            voice.drift = Wander::new(word(self.seed, copy, 1));
            voice.now = 0.0;
            if let Some(before) = copy.checked_sub(1) {
                let mut rng = Rng::new(word(self.seed, copy, 0));
                // The second copy starts behind the first and is the higher
                // of the two, so they swell before they first cancel.
                let side = if copy == 1 || rng.draw() < 0.5 { -1.0 } else { 1.0 };
                let loose = LOOSE * (2.0 * f64::from(rng.draw()) - 1.0);
                voice.now = wrap(sum + 0.25 * side + loose);
                sum += TURNS[before] * side;
            }
            voice.before = voice.now;
            voice.presence = 0.0;
            voice.sides = [Line::at(0.0); 2];
        }
        let first = &mut self.voices[0];
        first.presence = 1.0;
        first.sides = [Line::at(1.0); 2];
        self.count = 1.0;
        self.until = 0;
        self.plain = true;
        self.fresh = true;
    }

    /// Takes a new seed, and starts again from it as [`reset`](Self::reset)
    /// does.
    #[inline]
    pub fn restart(&mut self, seed: u32) {
        self.seed = seed;
        self.reset();
    }

    /// Takes a new seed with no click. While copies play they keep their
    /// places, and each one's drift goes on to where it was going and follows
    /// `seed` from there; the first places of `seed` wait for the next reset.
    /// While the plain wave plays, no copy is heard, so they start again from
    /// `seed` at once.
    #[inline]
    pub fn reseed(&mut self, seed: u32) {
        if self.plain {
            let fresh = self.fresh;
            self.restart(seed);
            self.fresh = fresh;
            return;
        }
        self.seed = seed;
        for (copy, voice) in self.voices.iter_mut().enumerate() {
            voice.drift.reseed(word(seed, copy, 1));
        }
    }

    /// True while the plain wave plays alone, so a caller whose settings ask
    /// for one copy can play its wave directly. It then calls
    /// [`rest`](Self::rest) in place of [`tick`](Self::tick).
    #[inline]
    #[must_use]
    pub fn is_plain(&self) -> bool {
        self.plain
    }

    /// Says that the caller played one or more frames of the plain wave
    /// itself, so copies that come next fade in from silence.
    #[inline]
    pub fn rest(&mut self) {
        self.fresh = false;
    }

    /// Each copy's distance from the oscillator's pitch now, in cents, its
    /// drift with it, and how far it is in, from 0 to 1, for a picture. `None`
    /// for a copy that is not heard.
    #[inline]
    #[must_use]
    pub fn shown(&self, copy: usize) -> Option<(f64, f32)> {
        let voice = self.voices.get(copy)?;
        (voice.presence > 0.0).then_some((voice.cents, voice.presence))
    }

    /// The copies of this frame, then one frame on. `step` is how far the
    /// shared phase moves from this frame to the next, in cycles, signed.
    /// Settings out of range are held to it, and a step that is not finite
    /// moves nothing.
    #[inline]
    pub fn tick(&mut self, settings: Settings, step: f64) -> Copies {
        if self.plain {
            // `max` gives 1 for a value that is not a number.
            if settings.copies.max(1.0) == 1.0 {
                self.fresh = false;
                return Copies::PLAIN;
            }
            self.plain = false;
            self.until = 0;
        }
        if self.until == 0 {
            self.until = self.every;
            self.work_out(settings.held());
            if self.plain {
                return Copies::PLAIN;
            }
        }
        self.until -= 1;
        let step = if step.is_finite() { step } else { 0.0 };
        let alone = self.count == 1.0;
        let mut copies = Copies {
            all: [CopyAt::SILENT; MOST_COPIES],
            heard: 0,
        };
        for voice in &mut self.voices {
            let [left, right] = voice.sides;
            if left.is_silent() && right.is_silent() {
                continue;
            }
            copies.all[copies.heard] = CopyAt {
                now: voice.now,
                before: voice.before,
                gain: left.gain,
                right: right.gain,
            };
            copies.heard += 1;
            voice.before = voice.now;
            voice.now = if alone && voice.presence > 0.0 {
                homeward(voice.now, HOME * step.abs())
            } else {
                wrap(voice.now + voice.extra * step)
            };
            for side in &mut voice.sides {
                side.gain += side.slide;
            }
        }
        copies
    }

    /// The number of copies, the pitches, and the gains for the next tick.
    fn work_out(&mut self, settings: Settings) {
        let jump = self.fresh;
        self.fresh = false;
        self.count = settings.copies;
        for voice in &mut self.voices {
            // Each line ends exactly where it aimed.
            for side in &mut voice.sides {
                side.gain = side.aim;
            }
        }
        let [first, others @ ..] = &self.voices;
        if self.count == 1.0
            && (first.now, first.before) == (0.0, 0.0)
            && first.sides.iter().all(|side| side.gain == 1.0)
            && others
                .iter()
                .all(|voice| voice.sides.iter().all(|side| side.gain == 0.0))
        {
            self.voices[0].sides = [Line::at(1.0); 2];
            self.until = 0;
            self.plain = true;
            return;
        }
        let full = self.count as usize;
        let part = self.count - full as f32;
        let level = 1.0 / (full as f32 + part * part).sqrt();
        for (copy, voice) in self.voices.iter_mut().enumerate() {
            let stand = Stand::of(copy, self.count);
            voice.presence = stand.level;
            let mut place = 0.0;
            if voice.presence > 0.0 {
                place = stand.offset * settings.stereo;
                let offset = f64::from(stand.offset);
                let wander = voice
                    .drift
                    .tick(settings.drift * MOST_DRIFT, settings.drift_speed, self.tick_seconds);
                voice.cents = offset * settings.detune + wander * f64::from(stand.drifts);
                voice.extra = exp2_unrounded(voice.cents / 1200.0) - 1.0;
            }
            let mono = voice.presence * level;
            for (side, share) in voice.sides.iter_mut().zip(shares(place)) {
                side.aim = mono * share;
                if jump {
                    side.gain = side.aim;
                }
                side.slide = (side.aim - side.gain) / self.every as f32;
            }
        }
    }
}

/// How much of a copy's mono gain each side gets at `place`, from -1 at the
/// left to 1 at the right. In the middle it is all of it, exactly.
#[inline]
fn shares(place: f32) -> [f32; 2] {
    [1.0 - place, 1.0 + place].map(|power| power.max(0.0).sqrt())
}

/// The seed of copy `copy` from the whole unison's: of its first place on lane
/// 0, and of its drift on lane 1.
#[inline]
fn word(seed: u32, copy: usize, lane: u64) -> u32 {
    fold_wide(u64::from(seed) << 32 | (copy as u64) << 1 | lane)
}

/// How one copy stands among the others while nothing drifts: what the engine
/// plays by, and what a picture of the copies is made from.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Stand {
    /// Where its pitch is, from -1, the lowest, to 1, the highest, as a share
    /// of the detune.
    pub offset: f32,
    /// How far it is in: 1 when it is full, and 0 when it is not heard.
    pub level: f32,
    /// How much of the drift it takes, from 0 to 1. Alone, the first copy is
    /// on the pitch, so its drift comes in as the second copy does.
    pub drifts: f32,
}

impl Stand {
    /// How copy `copy` stands with `copies` of them playing, from 1 to
    /// [`MOST_COPIES`].
    #[inline]
    #[must_use]
    pub fn of(copy: usize, copies: f32) -> Self {
        let full = copies as usize;
        let part = copies - full as f32;
        let level = match copy {
            _ if copy < full => 1.0,
            _ if copy == full => part,
            _ => return Self::default(),
        };
        Self {
            offset: offset(copy, full, part),
            level,
            drifts: if copy == 0 { (copies - 1.0).min(1.0) } else { 1.0 },
        }
    }
}

/// Where copy `copy` stands between the lowest pitch, -1, and the highest, 1,
/// with `full` copies in and one more at `part` of their level: that one is
/// at the top, and the others are on their way to make room for it.
#[inline]
fn offset(copy: usize, full: usize, part: f32) -> f32 {
    if copy >= full {
        return 1.0;
    }
    let among = |count: usize| spread_offset(copy as u32, count as u32);
    among(full) + part * part * (among(full + 1) - among(full))
}

/// `place` moved to 0 the shorter way round, by at most `most`.
#[inline]
fn homeward(place: f64, most: f64) -> f64 {
    let away = place - place.round();
    if away.abs() <= most {
        0.0
    } else {
        wrap(away - most.copysign(away))
    }
}

/// `x - floor(x)`, from 0 up to but not including 1, in `f64`.
#[inline]
fn wrap(x: f64) -> f64 {
    let wrapped = x - x.floor();
    if wrapped >= 1.0 { 0.0 } else { wrapped }
}

#[cfg(test)]
mod tests;
