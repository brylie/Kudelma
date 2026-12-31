//! A long, folded cone and double reed. A brief vent can keep the
//! lower octave out of the attack on a few notes around middle C.

use super::Play;
use super::breath::Breath;
use super::{Steady, per_sample};
use super::{air::Band, cone::Cone};
use crate::{filter::flushed, noise::next_white, oscillator::sine, phase::Phasor};
/// Controls of the bassoon. Fractions use 1 for 100%.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Settings {
    /// Pressure, 0 to 1.1.
    pub pressure: f32,
    /// Bocal, -15 to 15 mm.
    pub bocal: f32,
    /// Vent on the next attack of A3 through C4 or D4, from 0 to 1.
    /// A fully open vent keeps the lower octave out. Other notes ignore it.
    pub vent: f32,
    /// Lip cushion, 0 to 1.
    pub cushion: f32,
    /// Vibrato, 0 to 26 cents.
    pub vibrato: f32,
}

impl Default for Settings {
    #[inline]
    fn default() -> Self {
        Self {
            pressure: 0.54,
            bocal: 0.0,
            vent: 1.0,
            cushion: 0.5,
            vibrato: 3.4,
        }
    }
}

impl Settings {
    /// Mouth pressure that brings the blades together at this lip setting.
    #[inline]
    pub fn closing(&self) -> f32 {
        1.0 - 0.27 * (self.cushion - 0.5)
    }

    /// Check the documented ranges in debug builds.
    #[inline]
    fn check(&self) {
        debug_assert!((0.0..=1.1).contains(&self.pressure));
        debug_assert!((-15.0..=15.0).contains(&self.bocal));
        debug_assert!((0.0..=1.0).contains(&self.vent));
        debug_assert!((0.0..=1.0).contains(&self.cushion));
        debug_assert!((0.0..=26.0).contains(&self.vibrato));
    }
}

/// The folded tube emphasises the region near 500 Hz. The number
/// of the harmonic in that region changes with the key.
#[derive(Debug, Clone, Copy)]
struct Bore {
    hz: f32,
    middle: f32,
    tip: f32,
    direct: f32,
    gain: f32,
    air: f32,
}

impl Bore {
    /// The bocal takes up more of a shorter air column. On the way
    /// up, allow for the extra energy when the second harmonic and
    /// then the first come close to the strongest resonance.
    fn at(hz: f32) -> Self {
        let middle = ((hz - 70.0) * 0.022).clamp(0.0, 1.0);
        let upper = ((hz - 165.0) * 0.007).clamp(0.0, 1.0);
        let first = (1.0 - (hz - 495.0).abs() * 0.008).max(0.0);
        let second = (1.0 - (hz - 246.0).abs() * 0.017).max(0.0);
        let gain = 1.0 + 0.29 * middle + 0.53 * upper - 0.85 * first - 0.44 * second;
        Self {
            hz,
            middle,
            tip: 0.001426 - 0.00046 * upper,
            direct: 0.13 + 0.20 * ((99.0 - hz) * 0.028).clamp(0.0, 1.0),
            gain: 0.38 * gain / (0.58 + hz * 0.0040),
            air: 0.051 + 0.163 * ((118.0 - hz) * 0.019).clamp(0.0, 1.0),
        }
    }
}

/// A bassoon with a long bocal between reed and wing joint.
#[derive(Debug, Clone, Copy)]
pub struct Bassoon {
    breath: Breath,
    cone: Cone,
    radiation: Steady,
    bore: Bore,
    body: Band,
    bell: Band,
    seed: u32,
    pulse: Phasor,
    step: f64,
    wind: f32,
    rise: f32,
    focus: f32,
    breath_time: f32,
    settle: f32,
    flick: f32,
    vent: f32,
}

impl Bassoon {
    /// Let the low resonances build gradually.
    #[inline]
    pub fn new(rate: f32) -> Self {
        Self {
            breath: Breath::with_release(rate, 0.073).with_motion(2.25, 0.55),
            cone: Cone::new(rate),
            radiation: Steady::new(0.00045, rate),
            bore: Bore::at(0.0),
            body: Band::new(rate, 503.0, 4.8),
            bell: Band::new(rate, 1050.0, 2.3),
            seed: 112_773,
            pulse: Phasor::new(),
            step: Phasor::step_for(5.3, rate),
            wind: 0.017 * (rate / 48000.0).sqrt(),
            rise: per_sample(0.048, rate),
            focus: 0.0,
            breath_time: per_sample(0.94, rate),
            settle: 0.0,
            flick: 0.0,
            vent: 0.0,
        }
    }
}

impl Bassoon {
    pipe_state!();

    /// How far the vent is open now, from 0 to 1. Only the attack on a
    /// vented note lifts the key. Moving the control waits for the next stroke.
    #[inline]
    pub fn vent(&self) -> f32 {
        self.vent * self.flick_time()
    }

    /// Hold the vent for 90 ms and close it over the next 100 ms.
    #[inline]
    fn flick_time(&self) -> f32 {
        (1.9 - 10.0 * self.breath.age()).clamp(0.0, 1.0)
    }

    /// One sample of the instrument. Keep the controls in their documented ranges.
    #[inline]
    pub fn tick(&mut self, settings: &Settings, play: &Play) -> f32 {
        settings.check();
        let Settings {
            pressure: breath,
            bocal,
            vent: flick,
            cushion,
            vibrato,
        } = *settings;
        if let Some(mix) = self.breath.stream(play) {
            self.seed = (112_773 ^ mix).max(1);
        }
        let cushion = cushion - 0.5;
        self.breath.tick(play, breath, 1.08 - 0.42 * cushion);
        let drift = self.breath.aim(play);
        let closing = settings.closing();
        let pressure = self.breath.pressure / closing;
        let headroom = 1.0 - self.breath.held_pressure / closing;
        let loud = ((pressure - 0.42) * 8.0).clamp(0.0, 1.0);
        let drive = (pressure - 0.30).min(headroom * 1.5).min(0.30);
        let hz = self.breath.hz;
        // Flick for A3 to C4 and D4. With the vent shut, the octave
        // below speaks briefly. The player chooses on each attack.
        if play.strike {
            self.flick = if (214.0..270.0).contains(&play.hz) || (285.0..302.0).contains(&play.hz) {
                self.vent = flick;
                1.0 - flick
            } else {
                self.vent = 0.0;
                0.0
            };
        }
        let crack = self.flick * self.flick_time();
        let tremor = sine(self.pulse.tick(self.step)) * (self.breath.age() * 3.5 - 0.5).clamp(0.0, 1.0) * vibrato;
        // For an effective length c / (2 f), adding length d multiplies
        // pitch by 1 / (1 + 2 d f / c). Use 345 m/s for warm air.
        let pitch = hz / (1.0 + 2.0 * bocal * hz.min(1800.0) / 345000.0) * (1.0 - 0.0013 * drift + 0.0005776 * tremor);
        let edge = 0.00057 - 0.00030 * loud + 0.00027 * cushion;
        if self.bore.hz != hz {
            self.bore = Bore::at(hz);
        }
        let bore = self.bore;
        let tip = bore.tip + 0.00013 * cushion;
        let sound = self.cone.tick_alternating(pitch, drive, tip, edge, crack);
        let wind = next_white(&mut self.seed) * self.wind * pressure * (headroom * 8.0).clamp(0.0, 1.0);
        self.focus = flushed(self.focus + self.rise * ((pressure * 3.0).min(1.0) - self.focus));
        // The player eases off after the initial push. The low
        // notes in the Iowa takes settle further than the high ones.
        self.settle = flushed(self.settle + self.breath_time * (self.focus - self.settle));
        let ease = 1.0 - self.settle * (0.28 + 0.50 * bore.air);
        let body = self.body.tick(sound + wind);
        let bright = self.bell.tick(sound + wind);
        let out = body * (0.78 + 0.27 * loud)
            + bright * (0.21 + 0.30 * loud - 0.16 * cushion)
            + sound * (bore.direct - 0.095 * loud);
        // The small tone holes favour higher frequencies. Keep more of
        // the low end when the full tube radiates through the bell.
        let out = out + bore.middle * (self.radiation.tick(out) - out);
        out * (1.0 + bore.air * drift + 0.005 * tremor) * self.focus * bore.gain * ease
    }
}
