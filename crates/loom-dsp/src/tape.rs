//! A tape's sound: its saturation, the treble and the lowest lows it loses,
//! and the slow drift of its speed. The Delay's Tape mode uses these parts,
//! and its Analog mode takes the drift.
//!
//! Spec: `docs/design/tape.md`, The shared algorithm, and
//! `docs/design/delay-effect.md`, rules 19 to 21. Explainer:
//! `docs/learn/echoes-and-reverberation.md`.
//!
//! Sources:
//!
//! - J. Chowdhury, "Real-Time Physical Modelling for Analog Tape Machines",
//!   DAFx-19, 2019, section 4.4: wow and flutter as a delay line moved in time.
//! - J. Parker, V. Zavalishin, and E. Le Bivic, "Reducing the Aliasing of
//!   Nonlinear Waveshaping Using Continuous-Time Convolution", DAFx-16, 2016,
//!   section 4: the first-order antiderivative method averages two samples at
//!   low levels, which the loss makes up for.
//!
//! ```
//! use loom_dsp::tape::{LossCoefficients, Stage};
//!
//! let loss = LossCoefficients::new(6_000.0, 40.0, 48_000.0);
//! let mut stage = Stage::new();
//! // The curve holds any input, however loud.
//! assert!(stage.tick(100.0, loss).abs() <= 1.0);
//! ```

use crate::filter::{one_pole, svf};
use crate::random::Drift;
use crate::shaper::{Curve, Waveshaper};
use core::f64::consts::TAU;

/// The wow's sine: 0.4 Hz.
const WOW_HZ: f64 = 0.4;
/// The wow's sine and its random part each reach this far: 1.5 ms.
const WOW_SECONDS: f64 = 0.0015;
/// The flutter: 6 Hz.
const FLUTTER_HZ: f64 = 6.0;
/// The flutter's reach: 0.05 ms.
const FLUTTER_SECONDS: f64 = 0.000_05;

/// The most a [`Wobble`] offset can be, in seconds: 3.05 ms.
pub const WOBBLE_MOST: f64 = 2.0 * WOW_SECONDS + FLUTTER_SECONDS;

/// A tape's slow pitch wobble, as an offset of the read head in seconds
/// (delay-effect.md, rule 20). Wow is a 0.4 Hz sine plus a [`Drift`] with a
/// new value once a second. Flutter is a 6 Hz sine. The offset is a bounded
/// value, never a drifting speed, so it never wanders off.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wobble {
    /// The wow sine's phase, in cycles from 0 to 1.
    wow: f64,
    /// The flutter's phase, in cycles from 0 to 1.
    flutter: f64,
    /// The wow's random part.
    drift: Drift,
    /// The starting phase, kept for a reset.
    start: f64,
    step: f64,
}

impl Wobble {
    /// A wobble from `seed`, its sines starting at `start` cycles (0.25 starts
    /// them a quarter period later), at `sample_rate`.
    #[inline]
    pub fn new(seed: u32, start: f64, sample_rate: f32) -> Self {
        let mut wobble = Self {
            wow: 0.0,
            flutter: 0.0,
            drift: Drift::new(seed, 1.0, sample_rate),
            start,
            step: 1.0 / f64::from(sample_rate),
        };
        wobble.reset();
        wobble
    }

    /// Starts again from the seed.
    #[inline]
    pub fn reset(&mut self) {
        self.drift.reset();
        // A later start is a phase behind.
        self.wow = (1.0 - self.start).rem_euclid(1.0);
        self.flutter = self.wow;
    }

    /// The offset now, in seconds, then one frame on. It is at most
    /// [`WOBBLE_MOST`] in size.
    #[inline]
    pub fn tick(&mut self) -> f64 {
        let (wow, flutter) = self.tick_parts();
        wow + flutter
    }

    /// The wow and the flutter now, in seconds, apart, then one frame on.
    /// The wow is at most 3 ms in size and the flutter 0.05 ms. A clocked
    /// chain's slow drift is the wow alone (delay-effect.md, rule 21).
    #[inline]
    pub fn tick_parts(&mut self) -> (f64, f64) {
        let joined = self.drift.tick();
        let wow = WOW_SECONDS * (TAU * self.wow).sin() + WOW_SECONDS * joined;
        let flutter = FLUTTER_SECONDS * (TAU * self.flutter).sin();
        self.wow = wrap(self.wow + WOW_HZ * self.step);
        self.flutter = wrap(self.flutter + FLUTTER_HZ * self.step);
        (wow, flutter)
    }
}

/// A phase in cycles, wrapped to 0 up to 1.
#[inline]
fn wrap(cycles: f64) -> f64 {
    if cycles >= 1.0 { cycles - 1.0 } else { cycles }
}

/// A tape's saturation: `tanh` by the antiderivative method, started from 0,
/// as a tape starts silent (delay-effect.md, rule 19). At low levels it is
/// the average of two samples, half a sample late, which [`LossCoefficients`]
/// makes up for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Saturation {
    shaper: Waveshaper,
}

impl Saturation {
    /// A saturation whose last input was 0.
    #[inline]
    pub fn new() -> Self {
        let mut shaper = Waveshaper::new(Curve::Saturate);
        shaper.reset_to(0.0);
        Self { shaper }
    }

    /// Starts again from 0. [`Waveshaper::reset`] would take the next input
    /// as its memory instead.
    #[inline]
    pub fn reset(&mut self) {
        *self = Self::new();
    }

    /// Shapes one sample. `x` must be finite. The output is within -1 to 1.
    #[inline]
    pub fn tick(&mut self, x: f32) -> f32 {
        self.shaper.tick(x) as f32
    }
}

impl Default for Saturation {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

/// The low-pass's damping with nothing else in the path: Q 0.5, so 6 dB down
/// at its cutoff.
const LOSS_DAMPING: f32 = 2.0;

/// A tape's loss at one setting: a 12 dB/octave low-pass and a 6 dB/octave
/// high-pass. Computing them costs two tangents and a cosine, so a caller
/// with a fixed setting computes them once.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LossCoefficients {
    low_pass: svf::Coefficients,
    high_pass: one_pole::Coefficients,
}

impl LossCoefficients {
    /// The loss with its low-pass at `low_pass_hz`, held at 0.45 of
    /// `sample_rate`, and its high-pass at `high_pass_hz`. Both must be above
    /// 0, and `high_pass_hz` below half of `sample_rate`.
    ///
    /// The low-pass makes up for the [`Saturation`]'s two-sample average, so
    /// the two together are 6 dB down at `low_pass_hz`, up to a quarter of
    /// `sample_rate`. Above it, the average's own loss shows.
    #[inline]
    pub fn new(low_pass_hz: f32, high_pass_hz: f32, sample_rate: f32) -> Self {
        debug_assert!(low_pass_hz > 0.0, "low-pass {low_pass_hz} Hz");
        debug_assert!(
            high_pass_hz > 0.0 && high_pass_hz < 0.5 * sample_rate,
            "high-pass {high_pass_hz} Hz at {sample_rate} Hz"
        );
        // Held before the damping, which follows the cutoff it runs at.
        let cutoff = low_pass_hz.min(0.45 * sample_rate);
        Self {
            low_pass: svf::Coefficients::new(cutoff, loss_damping(cutoff, sample_rate), sample_rate),
            high_pass: one_pole::Coefficients::new(high_pass_hz, sample_rate),
        }
    }
}

/// The loss low-pass's damping at `sample_rate`, for a cutoff of `hz`.
/// The saturation's two-sample average is part of the loss: at low levels
/// it passes `cos(π f / f_s)` at f (Parker et al. 2016, section 4), so the
/// filter's Q is raised by its inverse, and the two together are 6 dB down
/// at the cutoff, as a Q of 0.5 alone is (delay-effect.md, rule 20). The
/// low-pass of a Svf passes `1 / damping` at its cutoff.
///
/// The damping is never below `sqrt(2)`, Q 0.707, the most a 12 dB/octave
/// low-pass takes with no peak. Above a quarter of the rate the full make-up
/// would need more, and at 0.45 f_s, where the cutoff is held, it would raise
/// the Q to 3.2 and lift the saturation's harmonics near the cutoff by about
/// 7 dB.
fn loss_damping(hz: f32, sample_rate: f32) -> f32 {
    (LOSS_DAMPING * (core::f32::consts::PI * hz / sample_rate).cos()).max(core::f32::consts::SQRT_2)
}

/// The state of a tape's loss: the treble a head cannot read, and the lowest
/// lows it cannot play.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Loss {
    low_pass: svf::Svf,
    high_pass: one_pole::OnePole,
}

impl Loss {
    /// A loss at rest.
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Clears both filters.
    #[inline]
    pub fn reset(&mut self) {
        self.low_pass.reset();
        self.high_pass.reset();
    }

    /// Filters one sample: the low-pass, then the high-pass.
    #[inline]
    pub fn tick(&mut self, x: f32, coefficients: LossCoefficients) -> f32 {
        let low = self.low_pass.tick(x, coefficients.low_pass).low;
        self.high_pass.tick(low, coefficients.high_pass).high
    }
}

/// One pass through a tape: the [`Saturation`], then the [`Loss`]. It is the
/// Delay's Tape colour stage (delay-effect.md, rules 19 and 20).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Stage {
    saturation: Saturation,
    loss: Loss,
}

impl Stage {
    /// A stage at rest.
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// Clears the saturation and the loss.
    #[inline]
    pub fn reset(&mut self) {
        self.saturation.reset();
        self.loss.reset();
    }

    /// Passes one sample. `x` must be finite.
    #[inline]
    pub fn tick(&mut self, x: f32, loss: LossCoefficients) -> f32 {
        self.loss.tick(self.saturation.tick(x), loss)
    }
}

#[cfg(test)]
mod tests;
