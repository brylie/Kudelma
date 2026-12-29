//! A pitch glide: slides a pitch to its new note, in a set time or at a set
//! speed. Built from first principles.
//!
//! It keeps the distance from its output to its input. A new note, a move of
//! more than [`NEW_NOTE`] in one sample, adds to that distance, and the slide
//! closes it. A smaller move, as of a vibrato or a bend, passes straight
//! through.
//!
//! ```
//! use kudelma_dsp::glide::{Glide, Pace};
//!
//! let mut glide = Glide::new(48_000.0);
//! // The first pitch passes straight through, then an octave up takes 1 s.
//! assert_eq!(glide.tick(0.0, Pace::Time(1.0)), 0.0);
//! for _ in 0..24_000 {
//!     glide.tick(0.1, Pace::Time(1.0));
//! }
//! assert!((glide.value() - 0.05).abs() < 1e-6);
//! assert!((glide.seconds_left() - 0.5).abs() < 1e-3);
//! ```

/// One octave on a pitch signal: 0.1.
pub const OCTAVE: f64 = 0.1;

/// A move of more than this from one sample to the next is a new note: 10
/// cents. Every step of 64 equal divisions of the octave is larger, and a
/// vibrato moves far less in one sample.
pub const NEW_NOTE: f64 = OCTAVE * 10.0 / 1200.0;

/// The longest way of a slide: 20 octaves, twice the range of hearing. A move
/// past it is no note but a broken signal, as from a feedback loop, and a slide
/// back from there at a set speed would never end.
pub const FARTHEST: f64 = 20.0 * OCTAVE;

/// How a slide is paced, in seconds above 0.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Pace {
    /// Each slide takes this long, however far it goes.
    Time(f32),
    /// Each octave of a slide takes this long.
    Speed(f32),
}

impl Pace {
    /// How long a slide over `distance` takes, in seconds.
    #[inline]
    pub fn seconds(self, distance: f64) -> f32 {
        match self {
            Self::Time(seconds) => seconds,
            Self::Speed(seconds) => (distance.abs() / OCTAVE * f64::from(seconds)) as f32,
        }
    }
}

/// The running state of one glide. It is kept in `f64`, so a slide of minutes
/// does not stall when its step rounds away.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Glide {
    sample_rate: f64,
    /// The last pitch that came in.
    input: f32,
    /// How far the output is above the input. 0 once it has arrived.
    gap: f64,
    /// The gap where the present slide of [`Pace::Time`] started.
    from: f64,
    /// How far that slide has gone, 0 to 1.
    progress: f64,
    /// The pace of the last sample.
    pace: Pace,
    /// True until the first sample, which is taken with no slide.
    fresh: bool,
}

impl Glide {
    /// Creates a glide whose first sample passes straight through.
    #[inline]
    pub fn new(sample_rate: f32) -> Self {
        Self {
            sample_rate: f64::from(sample_rate),
            input: 0.0,
            gap: 0.0,
            from: 0.0,
            progress: 0.0,
            pace: Pace::Time(1.0),
            fresh: true,
        }
    }

    /// Back to the state of a new glide.
    #[inline]
    pub fn reset(&mut self) {
        *self = Self::new(self.sample_rate as f32);
    }

    /// The output: exactly the input once the slide has arrived.
    #[inline]
    pub fn value(&self) -> f32 {
        if self.gap == 0.0 {
            self.input
        } else {
            (f64::from(self.input) + self.gap) as f32
        }
    }

    /// The last pitch that came in: 0 for a new glide.
    #[inline]
    pub fn input(&self) -> f32 {
        self.input
    }

    /// How far the output is above its note, in the pitch's unit: below 0
    /// during a slide up, and 0 once it has arrived.
    #[inline]
    pub fn gap(&self) -> f32 {
        self.gap as f32
    }

    /// How long the slide still takes at the present pace, in seconds.
    #[inline]
    pub fn seconds_left(&self) -> f32 {
        if self.gap == 0.0 {
            return 0.0;
        }
        match self.pace {
            Pace::Time(seconds) => ((1.0 - self.progress) * f64::from(seconds)) as f32,
            Pace::Speed(_) => self.pace.seconds(self.gap),
        }
    }

    /// Takes the next pitch and moves the slide on by one sample. `input`
    /// must be finite, and the pace's seconds must be above 0.
    #[inline]
    pub fn tick(&mut self, input: f32, pace: Pace) -> f32 {
        debug_assert!(input.is_finite(), "input {input}");
        debug_assert!(
            matches!(pace, Pace::Time(s) | Pace::Speed(s) if s > 0.0),
            "pace {pace:?}"
        );
        let moved = f64::from(input) - f64::from(self.input);
        let new_note = !self.fresh && moved.abs() > NEW_NOTE;
        self.input = input;
        self.fresh = false;
        if new_note {
            // The output stays where it is, so the gap takes the whole move.
            self.gap = (self.gap - moved).clamp(-FARTHEST, FARTHEST);
        }
        let timed = matches!(pace, Pace::Time(_));
        if timed && (new_note || !matches!(self.pace, Pace::Time(_))) {
            self.from = self.gap;
            self.progress = 0.0;
        }
        self.pace = pace;
        if self.gap != 0.0 {
            self.close();
        }
        self.value()
    }

    /// Moves the slide on by one sample.
    #[inline]
    fn close(&mut self) {
        match self.pace {
            Pace::Time(seconds) => {
                let step = 1.0 / (f64::from(seconds) * self.sample_rate);
                self.progress += step;
                // Half a step is far more than the rounding of a long sum, so
                // the slide ends on the frame that the time says.
                self.gap = if self.progress + step * 0.5 >= 1.0 {
                    0.0
                } else {
                    self.from * (1.0 - self.progress)
                };
            }
            Pace::Speed(seconds) => {
                let step = OCTAVE / (f64::from(seconds) * self.sample_rate);
                self.gap = if self.gap.abs() <= step {
                    0.0
                } else {
                    self.gap - step.copysign(self.gap)
                };
            }
        }
    }
}

#[cfg(test)]
mod tests;
