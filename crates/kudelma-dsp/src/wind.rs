//! Wind instruments, one voice at a time. See the [instrument
//! specifications](https://github.com/brylie/Kudelma/blob/main/docs/design/wind-instruments.md)
//! for the equations, papers and measurements behind each family.
//!
//! The player gives the note and the stroke. The instrument sets how much air
//! goes through and what it does on the way. Only the brass allocates storage,
//! once on construction. A reset or a handover reuses the same storage.
//!
//! ```
//! use kudelma_dsp::wind::{Play, flute::{Flute, Settings}};
//! let mut flute = Flute::new(48_000.0);
//! let settings = Settings::default();
//! let mut play = Play { hz: 523.25, gate: true, strike: true, ..Play::default() };
//! for _ in 0..4_800 {
//!     let sound = flute.tick(&settings, &play);
//!     assert!(sound.is_finite());
//!     play.strike = false;
//! }
//! assert!(flute.breath().used() > 0.0);
//! ```

/// These voices have no separate delay storage. The brass instead
/// keeps a preallocated line and copies the wave into it at a handover.
macro_rules! pipe_state {
    ($($part:ident)?) => {
        /// The player's pressure and breath cycle after the last sample.
        #[inline]
        pub fn breath(&self) -> &Breath {
            &self.$($part.)?breath
        }

        /// Go back to rest at the same sample rate.
        #[inline]
        pub fn reset(&mut self) {
            *self = Self::new(self.breath().rate());
        }

        /// Continue a note on a new copy. A different rate needs a fresh start.
        #[inline]
        pub fn copy_from(&mut self, other: &Self) -> bool {
            if self.breath().rate() != other.breath().rate() {
                return false;
            }
            *self = *other;
            true
        }
    };
}

/// A brass player owns the motion of the lips and a separate return
/// line. Copy the samples into the new line, never replace its allocation.
macro_rules! brass_state {
    () => {
        /// The player's pressure and breath cycle after the last sample.
        #[inline]
        pub fn breath(&self) -> &Breath {
            &self.player.breath
        }

        /// Go back to rest without replacing the delay line.
        #[inline]
        pub fn reset(&mut self) {
            self.player = Player::new(self.breath().rate());
            self.reflections.reset();
        }

        /// Continue the note and its echoes if both players use the same rate.
        #[inline]
        pub fn copy_from(&mut self, other: &Self) -> bool {
            if self.breath().rate() != other.breath().rate() {
                return false;
            }
            self.player = other.player;
            self.reflections.copy_from(&other.reflections);
            true
        }

        /// Storage besides the player.
        #[inline]
        pub fn heap_bytes(&self) -> usize {
            self.reflections.bytes()
        }

        /// One sample of the instrument. Keep the controls in their documented ranges.
        #[inline]
        pub fn tick(&mut self, settings: &Settings, play: &Play) -> f32 {
            self.player.tick(settings, play, &mut self.reflections)
        }
    };
}

pub mod air;
pub mod bassoon;
pub mod breath;
pub mod cone;
pub mod duduk;
pub mod embouchure;
pub mod flute;
pub mod horn;
mod jet;
pub mod lips;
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

#[cfg(test)]
mod tests;

/// The lowest keyed frequency, in Hz.
pub const LOWEST_HZ: f32 = 30.0;
/// Upper bound for a keyed note, in Hz, before register changes or bends.
pub const HIGHEST_HZ: f32 = 5_000.0;

/// The tongue stroke chosen at the start of a note.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Technique {
    /// A clear onset.
    #[default]
    Tongued,
    /// Build pressure more slowly.
    Soft,
    /// Extra pressure for the first 100 ms.
    Accent,
    /// Roll the tongue at 22 Hz.
    Flutter,
    /// Cut the air after 150 ms.
    Staccato,
}

impl Technique {
    /// In playing order, with the usual stroke first.
    pub const ALL: [Self; 5] = [Self::Tongued, Self::Soft, Self::Accent, Self::Flutter, Self::Staccato];
}

/// Who leads the cycle of air use and inhalation.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Supply {
    /// Air runs out according to the pressure and the opening.
    #[default]
    Turns,
    /// Continuous air, with no automatic rests.
    Endless,
    /// External phase in 0 to 1. Inhale during the last tenth.
    Follow(f64),
}

/// One sample of the player's movements. A new stroke can use the rest of a
/// previous breath. A change of pitch alone continues the current stroke.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Play {
    /// Sounding frequency in Hz, from 30 to 5000.
    pub hz: f32,
    /// Whether a key is held.
    pub gate: bool,
    /// True on the first frame of a stroke.
    pub strike: bool,
    /// Key strength, from 0 to 1.
    pub velocity: f32,
    /// Attack to use on the next stroke.
    pub technique: Technique,
    /// Automatic, continuous or externally timed air.
    pub supply: Supply,
    /// Distinct stream per voice. A changed value takes effect on a stroke.
    pub seed: u32,
}

impl Default for Play {
    #[inline]
    fn default() -> Self {
        Self {
            hz: 440.0,
            gate: false,
            strike: false,
            velocity: 1.0,
            technique: Technique::Tongued,
            supply: Supply::Turns,
            seed: 0,
        }
    }
}

impl Play {
    /// Debug check of the caller's bounds.
    #[inline]
    fn check(&self) {
        debug_assert!((LOWEST_HZ..=HIGHEST_HZ).contains(&self.hz));
        debug_assert!((0.0..=1.0).contains(&self.velocity));
        if let Supply::Follow(phase) = self.supply {
            debug_assert!((0.0..=1.0).contains(&phase));
        }
    }
}

/// The share of the way to its target a one-pole filter moves at each sample,
/// for a positive time constant in seconds and a positive rate in Hz.
// Keep the measured filter coefficients. A constant sample rate in new
// can fold exp differently from a rate read from the voice on reset.
// Always evaluate it at run time, once per filter, never per sample.
#[inline(never)]
pub fn per_sample(seconds: f32, rate: f32) -> f32 {
    debug_assert!(seconds.is_finite() && seconds > 0.0 && rate.is_finite() && rate > 0.0);
    1.0 - (-1.0 / (seconds * rate)).exp()
}

/// The share of a one-pole filter that does at `rate` what `share` does at
/// 48 kHz. Keep powf at run time for the same reason as per_sample.
#[inline(never)]
fn at_rate(share: f32, rate: f32) -> f32 {
    if rate == 48_000.0 {
        return share;
    }
    1.0 - (1.0 - share).powf(48_000.0 / rate)
}

/// A value worked out from a setting, kept until the setting changes.
#[derive(Debug, Clone, Copy)]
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
#[derive(Debug, Clone, Copy)]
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
