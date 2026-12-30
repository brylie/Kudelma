//! Piccolo. The bore changes the balance between the second and third
//! harmonics. Rindel (2021), figure 17, compares two such instruments.

use super::Play;
use super::air::Registers;
use super::breath::Breath;
use super::embouchure::{Embouchure, centred, settling};
use super::jet::{Radiation, split};
use super::{Steady, per_sample};
use crate::noise::next_white;
/// Controls of the piccolo. Fractions use 1 for 100%.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Settings {
    /// Pressure, 0 to 1.
    pub pressure: f32,
    /// Lip focus, 0 to 1.
    pub focus: f32,
    /// Use a straight bore instead of a tapered one.
    pub straight: bool,
    /// Breath noise, 0 to 1.
    pub breath_noise: f32,
}

impl Default for Settings {
    #[inline]
    fn default() -> Self {
        Self {
            pressure: 0.58,
            focus: 0.55,
            straight: false,
            breath_noise: 0.16,
        }
    }
}

impl Settings {
    /// Check the documented ranges in debug builds.
    #[inline]
    fn check(&self) {
        debug_assert!((0.0..=1.0).contains(&self.pressure));
        debug_assert!((0.0..=1.0).contains(&self.focus));
        debug_assert!((0.0..=1.0).contains(&self.breath_noise));
    }
}

/// A narrow jet across a short pipe.
#[derive(Debug, Clone, Copy)]
pub struct Piccolo {
    breath: Breath,
    lips: Embouchure<12>,
    bore: Registers,
    mouth: Radiation,
    straight: f32,
    approach: f32,
    seed: u32,
    wind: f32,
    leak: Steady,
    roll: Steady,
}

impl Piccolo {
    /// A tapered bore with still air.
    #[inline]
    pub fn new(rate: f32) -> Self {
        Self {
            breath: Breath::with_release(rate, 0.082).with_motion(5.0, 0.6),
            lips: Embouchure::new(
                rate,
                562_133,
                [1.0, 0.0, 0.0, 0.0, 2.6, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.53],
            ),
            bore: Registers::new(rate),
            mouth: Radiation::new(rate, 0.000065, 0.000032),
            straight: 0.0,
            approach: per_sample(0.008, rate),
            seed: 8_641_903,
            wind: (rate / 48000.0).sqrt(),
            leak: Steady::new(0.000059, rate),
            roll: Steady::new(0.000045, rate),
        }
    }
}

/// The active mode can shorten the sounding pipe. Keep the
/// fingered pitch for changes tied to the open holes.
#[derive(Debug, Clone, Copy)]
struct Register {
    hz: f32,
    over: f32,
    high: f32,
    middle: f32,
    low: f32,
    short: f32,
}

impl Register {
    /// The higher mode catches once the pressure is high enough.
    #[inline]
    fn at(breath: &Breath, focus: f32) -> Self {
        let hz = breath.hz;
        let over = ((breath.held_pressure + 0.13 * focus - 0.75) * 5.5).clamp(0.0, 1.0);
        let high = ((hz * (1.0 + over) - 1500.0) / 2200.0).clamp(0.0, 1.0);
        let middle = (1.0 - (hz - 1770.0).abs() * 0.00090).max(0.0);
        let low = ((1230.0 - hz) * 0.0019).clamp(0.0, 1.0);
        let short = ((hz - 2200.0) / 850.0).clamp(0.0, 1.0);
        Self {
            hz,
            over,
            high,
            middle,
            low,
            short,
        }
    }

    /// The player corrects part of the bend without holding the
    /// colour still. The shortest pipe shifts the least in pitch.
    #[inline]
    fn pitch(&self, start: f32, sway: f32, breathe: f32, tension: f32, jaw: f32, grain: f32) -> f32 {
        let Self { high, low, short, .. } = *self;
        let bend = (0.00165 * sway + 0.00153 * breathe + (0.0027 + 0.00069 * low) * jaw
            - (0.00084 - 0.00062 * low) * tension
            - (0.0017 - 0.0022 * low) * grain
            - short * (0.00155 * sway + 0.0024 * jaw - 0.00108 * tension - 0.00107 * grain))
            * (1.0 - 0.80 * high);
        1.0 + 0.92 * centred(bend / 0.92) - 0.002 * start * low
    }

    /// Ease the bright middle register and leave headroom for
    /// the peaks at the start of the note.
    #[inline]
    fn level(&self, start: f32) -> f32 {
        let Self {
            hz,
            over,
            middle,
            high,
            low,
            ..
        } = *self;
        let top = ((hz - 700.0) / 2200.0).clamp(0.0, 1.0);
        (0.37 - 0.12 * top) * 1.22 / (1.0 + 0.7 * over)
            * (1.0 - 0.285 * middle - 0.070 * high)
            * (1.0 - (0.47 + 0.41 * low) * start)
    }
}

/// State of the air at the mouth hole. A turn of the jet, a
/// change of pressure and a change of bore each affect its width.
struct Jet<'a> {
    breath: &'a Breath,
    sway: f32,
    focus: f32,
    straight: f32,
    noise: f32,
    wind: f32,
}

impl Jet<'_> {
    /// Follow the two registers and the moving lip at gesture rate.
    /// The bore and the turbulent air run at audio rate.
    #[inline]
    fn shape(self, breathe: f32, tension: f32, jaw: f32, grain: f32) -> [f32; 12] {
        let Self {
            breath, sway, focus, ..
        } = self;
        let hz = breath.hz;
        let pressure = breath.pressure;
        let register = Register::at(breath, focus);
        let Register {
            over,
            high,
            middle,
            low,
            short,
            ..
        } = register;
        let age = breath.age();
        let start = settling(age, 0.008, 0.091);
        let spent = 1.0 - breath.support(1.0);
        let settled = 1.0 - settling(age, 0.038, 0.180);

        // The distance from the centre of the edge matters most
        // in the middle register. A narrower stream gives a
        // steeper response to that same excursion.
        // At the top the edge catches more of a rising jet.
        // On the longer pipe the fundamental gains ground
        // instead. The effect on pitch also grows smaller.
        let drift = settled
            * (0.11 * breathe - 0.017 * grain - 0.25 * jaw + 0.086 * tension - 0.154 * sway
                + 0.062 * (spent - 0.41)
                + short * (0.361 * jaw - 0.054 * tension + 0.206 * sway - 0.045 * breathe + 0.143 * grain));
        let stream = middle + 0.265 * low + 0.327 * high;
        let flow = settled * (0.156 * jaw - 0.042 * tension + 0.081 * breathe + 0.054 * grain);
        let drive = pressure * (1.0 + (0.52 + 0.25 * middle - 0.26 * high) * flow * 0.51);
        let bias = (0.138 + middle * 0.358 + 0.248 * high + (0.83 + 0.154 * middle - 0.23 * low) * stream * drift)
            * (1.0 - 0.76 * self.straight)
            * (1.0 - 0.51 * high);
        // The slope is also the small-signal gain. Keep it
        // positive through a rapid change of focus.
        let width = ((1.58 + 1.85 * focus + 0.88 * self.straight + sway * middle * 0.065 * settled)
            * (1.0 - 0.62 * high)
            * (1.0 + stream * 0.75 * drift + 0.090 * breathe - 0.048 * tension))
            .max(0.25);
        let air = self.noise
            * pressure
            * self.wind
            * (0.78 + 1.52 * middle)
            * (1.0 + 0.114 * grain - 0.067 * jaw + 0.82 * start);
        let reach =
            1.0 + settled * sway * (0.15 - 0.031 * focus + 0.30 * middle) + (0.41 + 0.38 * middle - 0.23 * high) * flow
                - 0.267 * middle * drift;

        // Keep the third prominent on the straight bore. Let
        // the returning wave change between the two colours
        // even when the air supply is steady.
        let third =
            low * (0.054 + 0.009 * drift - 0.018 * jaw + 0.002 * tension + 0.009 * grain) * (1.0 - self.straight)
                + middle * (0.008 + 0.179 * drift - 0.038 * breathe + 0.019 * grain + 0.006 * tension)
                + short * (-0.00050 * jaw + 0.0013 * tension + 0.0030 * sway - 0.0045 * grain)
                + self.straight * (0.125 - 0.105 * high);
        let fourth =
            0.068 * (1.0 - (hz - 585.0).abs() * 0.0032).max(0.0) * (1.0 + 0.09 * jaw + 0.08 * tension - 0.12 * breathe);

        [
            register.pitch(start, sway, breathe, tension, jaw, grain),
            drive,
            over,
            bias,
            width,
            split(bias),
            air,
            reach,
            third,
            fourth,
            register.level(start),
            0.35 + focus * 0.32,
        ]
    }
}

impl Piccolo {
    pipe_state!();

    /// One sample of the instrument. Keep the controls in their documented ranges.
    #[inline]
    pub fn tick(&mut self, settings: &Settings, play: &Play) -> f32 {
        settings.check();
        let Settings {
            pressure: breath,
            focus,
            straight,
            breath_noise: noise,
        } = *settings;
        let mix = self.breath.stream(play);
        if play.strike {
            self.lips.strike(play.hz, mix);
        }
        if let Some(mix) = mix {
            self.seed = (8_641_903 ^ mix).max(1);
        }
        self.breath.tick(play, breath, 1.0 - 0.45 * focus);
        let hz = self.breath.hz;
        let sway = self.breath.aim(play);
        self.straight += self.approach * (f32::from(straight) - self.straight);
        let [
            pitch,
            drive,
            over,
            bias,
            width,
            rest,
            air,
            reach,
            third,
            fourth,
            level,
            lift,
        ] = self.lips.tick(|breathe, tension, jaw, grain| {
            let jet = Jet {
                breath: &self.breath,
                sway,
                focus,
                straight: self.straight,
                noise,
                wind: self.wind,
            };
            jet.shape(breathe, tension, jaw, grain)
        });
        let motion = self.bore.tick(hz * pitch, drive, over);
        let wind = self.leak.tick(next_white(&mut self.seed));
        let hiss = (wind - self.roll.tick(wind)) * air;
        let jet = (split(bias + width * motion.wave + hiss) - rest) / width;
        let sound = (jet + motion.third() * third + motion.fourth() * fourth) * reach + 0.16 * hiss;
        self.mouth.tick(sound, lift) * level
    }
}
