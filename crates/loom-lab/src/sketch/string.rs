//! One string fixed at both ends, for a pluck to set in motion.
//!
//! A delay line one period long holds the wave that runs up and down the
//! string (K. Karplus and A. Strong, and D. A. Jaffe and J. O. Smith, *Computer
//! Music Journal* 7(2), 1983). Once round it passes:
//!
//! - **a loss filter**, one pole, set so that the first partial and a high one
//!   each die in the time asked for (V. Välimäki, J. Huopaniemi, M.
//!   Karjalainen, and Z. Jánosy, *J. Audio Eng. Soc.* 44(5), 1996: the same
//!   filter, fitted to measured decays);
//! - **all-pass filters** that let high partials go round a little faster, as a
//!   stiff string does (D. A. Jaffe and J. O. Smith, 1983; a chain of equal
//!   ones: S. A. Van Duyne and J. O. Smith, *Proc. ICMC*, 1994).
//!
//! The line is shortened by what the filters delay at the string's pitch, so
//! it plays in tune.

use super::ring::LN_1000;
use loom_dsp::interpolate::lagrange6;
use std::f32::consts::{PI, TAU};

/// How many all-pass filters make the stiffness.
const STAGES: usize = 4;

/// What a string is like at one pitch.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Make {
    /// The pitch of its first partial, in hertz.
    pub hz: f32,
    /// How long the first partial takes to fall by 60 dB, in seconds.
    pub ring: f32,
    /// The same for a partial near `high_hz`.
    pub high_ring: f32,
    /// The pitch of that partial, in hertz.
    pub high_hz: f32,
    /// How stiff it is: partial `n` is at `n hz sqrt((1 + B n²) / (1 + B))`.
    pub stiffness: f32,
}

/// The filters of one string.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Loop {
    /// Samples the delay line holds.
    delay: f32,
    /// The loss filter's gain and pole.
    keep: f32,
    pole: f32,
    /// The all-pass filters' coefficient.
    bend: f32,
}

/// How far a first-order all-pass filter delays a sine that turns `turn`
/// radians in each sample, in samples.
fn all_pass_delay(bend: f32, turn: f32) -> f32 {
    let (sin, cos) = turn.sin_cos();
    // The phase of (c + z⁻¹) / (1 + c z⁻¹).
    let above = (-sin).atan2(bend + cos);
    let below = (-bend * sin).atan2(1.0 + bend * cos);
    (below - above) / turn
}

/// How far the loss filter delays it.
fn loss_delay(pole: f32, turn: f32) -> f32 {
    let (sin, cos) = turn.sin_cos();
    (pole * sin).atan2(1.0 - pole * cos) / turn
}

impl Loop {
    /// The filters for `make` at `rate`.
    pub(super) fn new(make: Make, rate: f32) -> Self {
        Self::bent(make, rate, None)
    }

    /// The same string as `make` says now, at another pitch or with another
    /// loss, for a note that rings. The stiffness stays, as working it out
    /// costs most.
    pub(super) fn moved(&self, make: Make, rate: f32) -> Self {
        Self::bent(make, rate, Some(self.bend))
    }

    /// The filters for `make`, with the all-pass filters' coefficient when it
    /// is known.
    fn bent(make: Make, rate: f32, known: Option<f32>) -> Self {
        let hz = make.hz;
        let turn = TAU * hz / rate;
        // The high partial is a whole number of times the first, and where
        // every rate can hold it.
        let number = (make.high_hz / hz).round().clamp(2.0, (16_000.0 / hz).max(2.0));
        let high = (turn * number).min(0.8 * PI);
        // What each partial keeps in one turn round the string.
        let left = |seconds: f32| (-LN_1000 / (seconds.max(0.01) * hz)).exp();
        let (low_left, high_left) = (left(make.ring), left(make.high_ring.min(make.ring)));
        let fall = (high_left / low_left).powi(2).min(0.999_999);
        // |H|² = g² (1 - a)² / (1 - 2 a cos w + a²): `a` gives the fall from
        // the first partial to the high one.
        let (near, far) = (turn.cos(), high.cos());
        let (one, two) = (1.0 - fall, near - fall * far);
        let pole = ((two - (two * two - one * one).max(0.0).sqrt()) / one).clamp(0.0, 0.98);
        let size = |cos: f32| (1.0 - pole) / (1.0 - 2.0 * pole * cos + pole * pole).sqrt();
        let keep = (low_left / size(near)).min(0.999_99);
        let period = rate / hz;
        let bend = known.unwrap_or_else(|| {
            // The all-pass chain delays the first partial more than the high
            // one, by what the stiffness takes off the high one's round trip.
            let stretch = ((1.0 + make.stiffness * number * number) / (1.0 + make.stiffness)).sqrt();
            let high = (turn * number * stretch).min(0.9 * PI);
            let wanted = period * (1.0 - 1.0 / stretch) - (loss_delay(pole, turn) - loss_delay(pole, high));
            if wanted <= 0.0 {
                return 0.0;
            }
            // A coefficient nearer -1 bends more. Halving finds the one that
            // bends as asked, or the most there is room for.
            let (mut most, mut least) = (-0.96f32, 0.0f32);
            for _ in 0..16 {
                let bend = 0.5 * (most + least);
                let gives = all_pass_delay(bend, turn) - all_pass_delay(bend, high);
                let all = STAGES as f32 * all_pass_delay(bend, turn);
                if STAGES as f32 * gives > wanted || all > 0.5 * period {
                    most = bend;
                } else {
                    least = bend;
                }
            }
            least
        });
        let filters = loss_delay(pole, turn) + STAGES as f32 * all_pass_delay(bend, turn);
        Self {
            delay: (period - filters).max(4.0),
            keep,
            pole,
            bend,
        }
    }
}

/// One string.
pub(super) struct Wire {
    /// The wave on the string, in a ring of a power of two of samples, so that
    /// going round costs one mask.
    line: Box<[f32]>,
    write: usize,
    /// The whole samples of the delay, and the weights of the six around it
    /// for the part that is left. They stay while the delay does.
    whole: usize,
    weights: [f32; 6],
    now: Loop,
    to: Loop,
    /// The share of the way to a new setting in each sample.
    glide: f32,
    /// Samples until the new setting is reached.
    left: u32,
    lost: f32,
    /// The all-pass filters' states.
    last: [f32; STAGES],
}

impl Wire {
    /// A still string that can play down to `lowest` hertz.
    pub(super) fn new(lowest: f32, rate: f32) -> Self {
        Self {
            line: vec![0.0; ((1.05 / lowest * rate) as usize + 8).next_power_of_two()].into(),
            write: 0,
            whole: 4,
            weights: [0.0; 6],
            now: Loop::default(),
            to: Loop::default(),
            glide: super::per_sample(0.004, rate),
            left: 0,
            lost: 0.0,
            last: [0.0; STAGES],
        }
    }

    /// Makes the string like `to`. A `new` one is like it at once and lies
    /// still. One that rings gets there in a few milliseconds.
    pub(super) fn set(&mut self, to: Loop, new: bool) {
        self.to = to;
        if new {
            self.now = to;
            self.left = 0;
            self.line.fill(0.0);
            self.lost = 0.0;
            self.last = [0.0; STAGES];
            self.aim();
        } else {
            // Ten time constants, after which nothing moves.
            self.left = (10.0 / self.glide) as u32;
        }
    }

    /// Points the reading at the delay: the polynomial through six samples
    /// around it (`loom_dsp::interpolate::lagrange6`), as the weight of each.
    #[inline]
    fn aim(&mut self) {
        let delay = self.now.delay.clamp(3.0, self.line.len() as f32 - 4.0);
        self.whole = delay as usize;
        let part = delay - self.whole as f32;
        self.weights = std::array::from_fn(|i| {
            let mut one = [0.0; 6];
            one[i] = 1.0;
            lagrange6(&one, part)
        });
    }

    /// The wave that arrives at the bridge in this sample. The string keeps
    /// `keep` of it: 1, or less while a finger touches it. `push` is what the
    /// pluck adds.
    #[inline]
    pub(super) fn tick(&mut self, push: f32, keep: f32) -> f32 {
        let now = &mut self.now;
        if self.left > 0 {
            self.left -= 1;
            let to = &self.to;
            now.delay += self.glide * (to.delay - now.delay);
            now.keep += self.glide * (to.keep - now.keep);
            now.pole += self.glide * (to.pole - now.pole);
            self.aim();
        }
        let now = &self.now;
        let mask = self.line.len() - 1;
        let from = self.write.wrapping_sub(self.whole).wrapping_add(2);
        let wave: f32 = (0..6)
            .map(|i| self.weights[i] * self.line[from.wrapping_sub(i) & mask])
            .sum();
        self.lost = (1.0 - now.pole) * wave * now.keep + now.pole * self.lost;
        let mut wave = self.lost;
        for last in &mut self.last {
            // One multiplier: y = c x + s, s = x - c y.
            let y = now.bend * wave + *last;
            *last = wave - now.bend * y;
            wave = y;
        }
        let wave = loom_dsp::filter::flushed(wave * keep + push);
        self.line[self.write] = wave;
        self.write = (self.write + 1) & mask;
        wave
    }

    /// The bytes of the wave.
    pub(super) fn heap_bytes(&self) -> usize {
        size_of_val(&*self.line)
    }
}

#[cfg(test)]
mod tests;
