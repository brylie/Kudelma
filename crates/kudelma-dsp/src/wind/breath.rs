//! One player's breath. The timing and lung capacity are Kudelma's choices. Pressure sets air speed by Bernoulli's law (Fletcher,
//! 1999, section 6). The same stream that plays the note spends the breath.

use super::{LOWEST_HZ, per_sample};
use super::{Play, Supply, Technique};
use crate::{noise::next_white, phase::Phasor};

#[cfg(test)]
mod tests;

/// Number of audio samples between updates of a slow gesture.
const STRIDE: u8 = 32;

/// Rate of the player's movements in updates per second.
#[inline]
pub fn gesture_rate(sample_rate: f32) -> f32 {
    sample_rate / f32::from(STRIDE)
}

/// Straight lines between slow movements. Keep the count on each
/// player so that the buffer size never changes the timing.
#[derive(Debug, Clone, Copy)]
pub struct Ramp<const N: usize> {
    left: u8,
    now: [f32; N],
    slope: [f32; N],
}

impl<const N: usize> Ramp<N> {
    /// Start at rest and ask for the first target on the first sample.
    #[inline]
    pub fn new(rest: [f32; N]) -> Self {
        Self {
            left: 0,
            now: rest,
            slope: [0.0; N],
        }
    }

    /// Keep the calculation for the next gesture off the path
    /// taken by the other 31 samples.
    #[inline(never)]
    fn turn(&mut self, target: impl FnOnce() -> [f32; N]) {
        let next = target();
        self.slope = std::array::from_fn(|i| (next[i] - self.now[i]) / f32::from(STRIDE));
        self.left = STRIDE;
    }

    /// Advance one sample. Ask for the next target only when it is due.
    #[inline]
    pub fn tick(&mut self, target: impl FnOnce() -> [f32; N]) -> [f32; N] {
        if self.left == 0 {
            self.turn(target);
        }
        self.left -= 1;
        for (now, change) in self.now.iter_mut().zip(self.slope) {
            *now += change;
        }
        self.now
    }
}

/// How long it takes to take a breath, in seconds.
const INHALE: f64 = 0.18;

/// A player can tongue several notes in one breath, or take several breaths
/// during one note. The age of the attack and the air left are separate.
#[derive(Debug, Clone, Copy)]
pub struct Breath {
    rate: f32,
    inhaling: bool,
    opening: f32,
    step: f64,
    elapsed: f64,
    pause: f64,
    used: Phasor,
    // An external leader leaves the player's own breath where it was.
    following: Option<f32>,
    flutter: Phasor,
    drift: Phasor,
    drift_step: f64,
    depth: f32,
    // Air spent on the last sounding sample of an automatic breath.
    spent: f32,
    seed: u32,
    stream: u32,
    from: f32,
    to: f32,
    technique: Technique,
    repeat: bool,
    blowing: bool,
    rise: f32,
    soft: f32,
    fall: f32,
    release: f32,
    glide: f32,
    /// The pitch of the air column, in Hz.
    pub hz: f32,
    /// Pressure at the mouth, in the instrument's own units.
    pub pressure: f32,
    /// Pressure before the player lets go. A closing reed must
    /// stay closed as the last air leaves. An overblown pipe can
    /// fade in its own register without starting the lower one.
    pub held_pressure: f32,
    /// True for one frame when the player starts to inhale on a held key.
    pub turn: bool,
}

impl Breath {
    /// Full lungs, at rest.
    #[inline]
    pub fn new(rate: f32) -> Self {
        Self::with_release(rate, 0.012)
    }

    /// The player can take longer to ease off at the end of a phrase.
    /// Keep a tongue stroke or an inhale short enough to allow repeats.
    #[inline]
    pub fn with_release(rate: f32, seconds: f32) -> Self {
        debug_assert!(rate.is_finite() && rate > 0.0 && seconds.is_finite() && seconds > 0.0);
        let step = 1.0 / f64::from(rate);
        Self {
            rate,
            inhaling: false,
            opening: 0.0,
            step,
            elapsed: 0.0,
            pause: 0.0,
            used: Phasor::new(),
            following: None,
            flutter: Phasor::new(),
            drift: Phasor::new(),
            drift_step: 6.5 * step,
            depth: 1.0,
            spent: 0.0,
            seed: 126_773,
            stream: 0,
            from: 0.0,
            to: 0.0,
            technique: Technique::Tongued,
            repeat: false,
            blowing: false,
            rise: per_sample(0.003, rate),
            soft: per_sample(0.014, rate),
            fall: per_sample(0.012, rate),
            release: per_sample(seconds, rate),
            glide: per_sample(0.004, rate),
            hz: 0.0,
            pressure: 0.0,
            held_pressure: 0.0,
            turn: false,
        }
    }

    /// Sample rate in Hz.
    #[inline]
    pub fn rate(&self) -> f32 {
        self.rate
    }

    /// Share of the current breath already used. Endless holds at zero.
    #[inline]
    pub fn used(&self) -> f32 {
        self.following
            .unwrap_or_else(|| (self.used.phase() as f32).min(crate::phase::LAST))
    }

    /// Whether the player is taking a breath.
    #[inline]
    pub fn inhaling(&self) -> bool {
        self.inhaling
    }

    /// Seconds left in a finite breath at this flow. A stopped player
    /// spends no air. An endless breath has no end and a phase cable
    /// gives no information about how soon the next inhale will come.
    #[inline]
    pub fn remaining(&self) -> Option<f32> {
        let flow = self.pressure.sqrt() * self.opening;
        (self.blowing && flow > 0.0).then(|| (1.0 - self.used()) * 6.0 / flow)
    }

    /// Choose how often this player adjusts the pressure and how far.
    /// Let the first glide start 150 ms into the first breath.
    /// The rate and depth come from the held notes study.
    #[inline]
    pub fn with_motion(mut self, changes_per_second: f64, depth: f32) -> Self {
        self.drift_step = changes_per_second * self.step;
        self.drift.set((1.0 - 0.15 * changes_per_second).max(0.0));
        self.depth = depth;
        self
    }

    /// Ease off over roughly the first third of a breath. Hold this
    /// value through release so that an inhale cannot lift the tail.
    /// Endless and Follow leave the level to the player.
    #[inline]
    pub fn support(&self, drop: f32) -> f32 {
        1.0 - drop * (3.2 * self.spent).min(1.0)
    }

    /// Pick one stream per seed and voice, even for notes in unison.
    /// Stream zero keeps the original player used in the measurements.
    /// On a repeat keep drawing from where the last note left off.
    #[inline]
    pub fn stream(&mut self, play: &Play) -> Option<u32> {
        if !play.strike {
            return None;
        }
        let key = play.seed;
        if key == self.stream {
            return None;
        }
        self.stream = key;
        let mix = key.wrapping_mul(2_654_435_761);
        self.seed = (126_773 ^ mix).max(1);
        Some(mix)
    }

    /// Whether this note began with a soft attack. An instrument can
    /// take longer to focus the sound even when the air is moving.
    #[inline]
    pub fn easing_in(&self) -> bool {
        self.technique == Technique::Soft
    }

    /// Whether a staccato stroke has stopped the air while a key stays down.
    #[inline]
    pub fn short_note_ended(&self) -> bool {
        self.technique == Technique::Staccato && self.elapsed >= 0.15
    }

    /// Time since this attack in seconds, up to one second.
    #[inline]
    pub fn age(&self) -> f32 {
        self.elapsed as f32
    }

    /// Whether air flows this frame. Flow is speed times the mean open
    /// area. One supply lasts six seconds at unit pressure and opening.
    /// A sufficiently long rest refills it before the next note.
    #[inline]
    fn supply(&mut self, held: bool, opening: f32, supply: Supply) -> bool {
        self.turn = false;
        if let Supply::Follow(phase) = supply {
            // A cable carries f32. Its 0.9 is just below 0.9 in f64.
            let inhale = f64::from(0.9_f32);
            // The phase keeps moving between notes. Only a held key can
            // send a trigger, and a key struck mid-inhale gets no late one.
            self.turn = held && phase >= inhale && (self.following.is_none() || !self.inhaling);
            self.inhaling = phase >= inhale;
            self.following = Some((phase as f32).min(crate::phase::LAST));
            return held && !self.inhaling;
        }
        self.following = None;
        self.inhaling = false;
        if supply == Supply::Endless {
            self.used.set(0.0);
            self.pause = 0.0;
            return held;
        }
        if !held || self.pause < 0.0 {
            self.inhaling = self.pause < 0.0;
            self.pause = (self.pause + self.step).min(INHALE);
            if self.pause >= INHALE {
                self.used.set(0.0);
            }
            return false;
        }
        self.pause = 0.0;
        let before = self.used.phase();
        self.used
            .advance(f64::from(self.pressure.sqrt() * opening) * self.step / 6.0);
        self.turn = self.used.phase() < before;
        if self.turn {
            self.inhaling = true;
            self.pause = -INHALE;
        }
        !self.turn
    }

    /// Fraction of the pressure used at this key velocity. The player
    /// allows for this when tuning a pressure-sensitive instrument.
    #[inline]
    pub fn strength(velocity: f32) -> f32 {
        0.76 + 0.24 * velocity
    }

    /// How far the player's pressure has wandered, from -1 to 1.
    #[inline]
    fn sway(&self) -> f32 {
        self.from + (self.to - self.from) * self.drift.phase() as f32
    }

    /// Let the mouth respond to the same movement as the pressure.
    /// Different notes also vary the path taken by the same player.
    #[inline]
    pub fn aim(&mut self, play: &Play) -> f32 {
        if play.strike {
            self.seed = (self.seed ^ (play.hz * 10.0).round() as u32).max(1);
        }
        self.sway()
    }

    /// The player holds a loud note more steadily. Pick a new pressure a
    /// few times a second and glide to it, independently of sample rate.
    #[inline]
    fn movement(&mut self, velocity: f32) -> f32 {
        let before = self.drift.phase();
        self.drift.advance(self.drift_step);
        if self.drift.phase() < before {
            self.from = self.to;
            self.to = self.depth * next_white(&mut self.seed);
        }
        let change = self.sway();
        1.0 + change * (0.034 - 0.022 * velocity)
    }

    /// Shape pressure and pitch once per audio sample. A key played softly
    /// must still cross the threshold of the valve.
    // Let each pipe combine the breath with its own drive. This saves
    // about one percentage point of real time for 64 pan flutes.
    #[inline(always)]
    pub fn tick(&mut self, play: &Play, pressure: f32, opening: f32) {
        play.check();
        debug_assert!(pressure.is_finite() && pressure >= 0.0 && opening.is_finite() && opening >= 0.0);
        // A new key can cut short an automatic inhale. A held key
        // still needs the full rest. Follow always obeys its leader.
        if play.strike && self.pause < 0.0 && play.supply == Supply::Turns {
            self.pause = 0.0;
            self.used.reset();
        }
        // The player narrows the effective opening for a gentle note.
        // Air speed alone makes very little difference to the length.
        let opening = opening * (0.62 + 0.38 * play.velocity);
        let blowing = self.supply(play.gate, opening, play.supply);
        self.opening = if play.supply == Supply::Turns { opening } else { 0.0 };
        let hz = play.hz.max(LOWEST_HZ);
        if self.hz == 0.0 || (play.strike && self.pressure < 0.0001) {
            self.hz = hz;
        }
        self.hz += self.glide * (hz - self.hz);
        if play.strike {
            self.technique = play.technique;
        }
        if play.strike || (blowing && !self.blowing) {
            self.repeat = self.blowing;
            self.elapsed = 0.0;
            self.flutter.set(0.0);
        }
        self.blowing = blowing;
        let tongue = match self.technique {
            _ if self.repeat && self.elapsed < 0.009 => 0.0,
            Technique::Accent => 1.0 + 0.18 * (1.0 - self.elapsed as f32 * 10.0).max(0.0),
            Technique::Flutter => {
                self.flutter.advance(22.0 * self.step);
                1.0 - 0.28 * (2.0 * self.flutter.phase() as f32 - 1.0).abs()
            }
            Technique::Staccato if self.short_note_ended() => 0.0,
            _ => 1.0,
        };
        self.elapsed = (self.elapsed + self.step).min(1.0);
        let target = if blowing {
            pressure * tongue * Self::strength(play.velocity) * self.movement(play.velocity)
        } else {
            0.0
        };
        let speed = if !play.gate && self.technique != Technique::Staccato {
            self.release
        } else if target < self.pressure {
            self.fall
        } else if self.technique == Technique::Soft {
            self.soft
        } else {
            self.rise + 0.30 * (1.0 - play.velocity) * (self.soft - self.rise)
        };
        self.pressure += speed * (target - self.pressure);
        if self.pressure < 1e-12 {
            self.pressure = 0.0;
        }
        if blowing && tongue > 0.0 {
            self.held_pressure = self.pressure;
            self.spent = if play.supply == Supply::Turns {
                self.used.phase() as f32
            } else {
                0.0
            };
        }
    }
}
