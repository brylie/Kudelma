//! Armenian duduk in A. A wide double reed drives a cylindrical bore.
//! Use the locked amplitudes in Fletcher (1999), section 3, with
//! a closing valve as in section 6. The modes and their weights
//! follow observations in the conical and cylindrical reed study.

use super::Play;
use super::air::{Band, Mode, Motion};
use super::breath::Breath;
use super::{Kept, per_sample};
use crate::{exact, filter::flushed, noise::next_white, oscillator::sine, phase::Phasor};
/// Controls of the duduk. Fractions use 1 for 100%.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Settings {
    /// Pressure, 0 to 1.1.
    pub pressure: f32,
    /// Bridle, 0.1 to 0.9.
    pub bridle: f32,
    /// Lip bend, -120 to 200 cents.
    pub lip_bend: f32,
    /// Hole cover, 0 to 1.
    pub hole_cover: f32,
    /// Lip vibrato, 0 to 38 cents.
    pub lip_vibrato: f32,
}

impl Default for Settings {
    #[inline]
    fn default() -> Self {
        Self {
            pressure: 0.54,
            bridle: 0.5,
            lip_bend: 0.0,
            hole_cover: 0.0,
            lip_vibrato: 1.6,
        }
    }
}

impl Settings {
    /// Mouth pressure that brings the blades together under this lip and bridle.
    #[inline]
    pub fn closing(&self) -> f32 {
        1.0 + 0.35 * (self.bridle - 0.5) - 0.00052 * self.lip_bend
    }

    /// The bend before vibrato, in cents. A wider tip plays flatter.
    /// The finger travels through a whole tone. The lips can tune a smaller interval.
    #[inline]
    pub fn bend_cents(&self) -> f32 {
        self.lip_bend - 120.0 * (self.bridle - 0.5) - 200.0 * self.hole_cover
    }

    /// Check the documented ranges in debug builds.
    #[inline]
    fn check(&self) {
        debug_assert!((0.0..=1.1).contains(&self.pressure));
        debug_assert!((0.1..=0.9).contains(&self.bridle));
        debug_assert!((-120.0..=200.0).contains(&self.lip_bend));
        debug_assert!((0.0..=1.0).contains(&self.hole_cover));
        debug_assert!((0.0..=38.0).contains(&self.lip_vibrato));
    }
}

/// A large reed and a short tube with a strong first resonance.
#[derive(Debug, Clone, Copy)]
pub struct Duduk {
    breath: Breath,
    phase: Phasor,
    first: Mode,
    bend: Kept,
    rate: f32,
    speed: f32,
    rise: f32,
    level: f32,
    lip: Phasor,
    step: f64,
    gap: Band,
    wind: f32,
    seed: u32,
}

impl Duduk {
    /// Start with the bore at rest. The wider reed takes time to speak.
    #[inline]
    pub fn new(rate: f32) -> Self {
        Self {
            breath: Breath::with_release(rate, 0.077),
            phase: Phasor::new(),
            first: Mode::default(),
            bend: Kept::new(),
            rate,
            speed: (1080.0 / rate).min(0.06),
            rise: per_sample(0.078, rate),
            level: 0.0,
            lip: Phasor::new(),
            step: Phasor::step_for(5.1, rate),
            gap: Band::new(rate, 1540.0, 1.3),
            wind: (rate / 48000.0).sqrt(),
            seed: 82_387,
        }
    }
}

impl Duduk {
    pipe_state!();

    /// One sample of the instrument. Keep the controls in their documented ranges.
    #[inline]
    pub fn tick(&mut self, settings: &Settings, play: &Play) -> f32 {
        settings.check();
        let Settings {
            pressure: breath,
            bridle,
            lip_bend: lip,
            hole_cover: hole,
            lip_vibrato: vibrato,
        } = *settings;
        if let Some(mix) = self.breath.stream(play) {
            self.seed = (82_387 ^ mix).max(1);
        }
        let opening = bridle - 0.50;
        let cover = hole;
        let half = 4.0 * cover * (1.0 - cover);
        self.breath.tick(play, breath, 1.27 + 0.97 * opening - 0.0015 * lip);
        let drift = self.breath.aim(play);
        let closing = settings.closing();
        let pressure = self.breath.pressure / closing;
        let headroom = 1.0 - self.breath.held_pressure / closing;
        let drive = (pressure - 0.28).min(headroom * 1.6).min(0.32);
        let speed = if drive < 0.0 { 0.08 * self.speed } else { self.speed };
        let strength = self.first.tick(speed, drive);
        let cents = settings.bend_cents();
        let ratio = self.bend.of(cents, |c| exact::exp2_wide(f64::from(c) / 1200.0));
        let vibrato = vibrato * sine(self.lip.tick(self.step)) * (self.breath.age() * 3.0 - 0.42).clamp(0.0, 1.0);
        let hz = self.breath.hz * ratio;
        let pitch = hz * (1.0 + 0.0005776 * vibrato + 0.0013 * drift);
        let base = sine(self.phase.tick(Phasor::step_for(pitch, self.rate)));
        // A cylinder supports the third mode. On the high fingerings
        // the second harmonic radiated by the reed comes forward.
        let high = ((hz - 247.0) / 166.0).clamp(0.0, 1.0);
        let loud = ((pressure - 0.454) * 11.0).clamp(0.0, 1.0);
        let second = (2.0 * base * base - 1.0) * (0.018 + 0.073 * loud + (0.137 + 0.39 * loud) * high);
        let note = Motion::fundamental(base, strength);
        let third = note.third() * (0.052 + 0.475 * loud) * (1.0 - 0.93 * high);
        // As the blades begin to meet, the lower fingerings gain
        // more upper partials. Keep them out of the soft attack. Products
        // of the lower modes give the next few weak harmonics without
        // extra oscillators. Twice the squared sine gives 1 - cos(2x).
        let contact = loud * loud * (1.0 - 0.87 * high) * self.level;
        let edge = note.fourth() * 0.119 + note.fifth() * 0.197;
        let sixth = strength * strength - 2.0 * note.third() * note.third();
        let top = note.fifth() * (note.fourth() - 0.32 * note.fifth()) + 0.16 * strength * strength;
        let bite = (0.041 * sixth + 0.064 * top) * (1.0 - 0.34 * drift);
        let tone = note.wave + strength * second + third + contact * (edge + contact * bite);
        let hiss = next_white(&mut self.seed) * self.wind * pressure * (headroom * 8.0).clamp(0.0, 1.0);
        let wind = self.gap.tick(hiss) * (0.038 + 0.11 * half);
        self.level = flushed(self.level + self.rise * ((pressure * 3.0).min(1.0) - self.level));
        // Pinching near the upper limit can give a thin, weak note.
        let pinched = (0.007 * (lip - 72.0)).max(0.0);
        (tone + wind) * (0.55 - 0.06 * high) * self.level * (1.0 + 0.133 * drift) * (1.0 - 0.82 * pinched)
    }
}
