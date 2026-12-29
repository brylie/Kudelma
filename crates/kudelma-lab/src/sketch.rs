//! Sketches: instruments under trial that no algorithm crate holds yet.
//!
//! Each is our own code from a published method, named in its
//! [`Entry::source`](crate::Entry::source). When an instrument gets its
//! specification and its place in an algorithm crate, its sketch is deleted
//! here and the lab runs the real one (`docs/design/instrument-lab.md`,
//! rule 2).
//!
//! What is not from a source is said where it stands: the bodies and some
//! shares are round numbers of our own. They were chosen at 48 kHz, and
//! `at_rate` turns them into the same filter at another rate.

mod air;
pub mod bassoon;
mod breath;
mod cone;
pub mod duduk;
mod embouchure;
pub mod flute;
pub mod horn;
mod jet;
mod lips;
pub mod oboe;
pub mod ocarina;
pub mod pan_flute;
pub mod piccolo;
pub mod recorder;
pub mod reed;
pub mod saxophone;
pub mod trombone;
pub mod trumpet;
pub mod tuba;
mod tube;

/// The lowest pitch a sketch plays, in hertz.
pub const LOWEST_HZ: f32 = 30.0;

/// The share of the way to its target a one-pole filter moves at each sample,
/// for a time constant of `seconds`.
fn per_sample(seconds: f32, rate: f32) -> f32 {
    1.0 - (-1.0 / (seconds * rate)).exp()
}

/// The share of a one-pole filter that does at `rate` what `share` does at
/// 48 kHz.
fn at_rate(share: f32, rate: f32) -> f32 {
    if rate == 48_000.0 {
        return share;
    }
    1.0 - (1.0 - share).powf(48_000.0 / rate)
}

/// A value worked out from a setting, kept until the setting changes.
#[derive(Clone, Copy)]
struct Kept {
    from: f32,
    value: f32,
}

impl Kept {
    /// Nothing worked out yet.
    fn new() -> Self {
        Self {
            from: f32::NAN,
            value: 0.0,
        }
    }

    /// What `work` makes of `from`.
    #[inline]
    fn of(&mut self, from: f32, work: impl FnOnce(f32) -> f32) -> f32 {
        if self.from != from {
            *self = Self {
                from,
                value: work(from),
            };
        }
        self.value
    }
}

/// Takes a constant offset out of a signal.
struct Steady {
    mean: f32,
    share: f32,
}

impl Steady {
    /// A filter that follows the mean over `seconds`.
    fn new(seconds: f32, rate: f32) -> Self {
        Self {
            mean: 0.0,
            share: per_sample(seconds, rate),
        }
    }

    /// `x` without its slow mean.
    #[inline]
    fn tick(&mut self, x: f32) -> f32 {
        let y = x - self.mean;
        self.mean += self.share * y;
        y
    }
}

/// A percentage as a share of 1.
#[inline]
fn share(percent: f32) -> f32 {
    percent / 100.0
}

#[cfg(test)]
mod tests;
