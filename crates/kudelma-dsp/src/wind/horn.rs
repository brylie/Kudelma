//! Horn in F. A long flaring bore and a hand inside the bell.
//! The locked lip and the flow follow Fletcher (1999), sections 3
//! and 7. The change with the hand follows the direction and range
//! measured by A. Watts (2009), figure 14.

use super::Play;
use super::air::{Band, MovingBand, Vibration, ease};
use super::breath::Breath;
use super::embouchure::{Embouchure, centred, settling};
use super::{
    lips::{self, Lips},
    per_sample,
};
use crate::filter::flushed;
/// Controls of the horn. Fractions use 1 for 100%.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Settings {
    /// Pressure, 0 to 1.
    pub pressure: f32,
    /// Lip slur, -1 to 1.
    pub lip_slur: f32,
    /// Hand, 0 to 1.
    pub hand: f32,
    /// Cuivré, 0 to 1.
    pub cuivre: f32,
}

impl Default for Settings {
    #[inline]
    fn default() -> Self {
        Self {
            pressure: 0.58,
            lip_slur: 0.0,
            hand: 0.0,
            cuivre: 0.22,
        }
    }
}

impl Settings {
    /// Check the documented ranges in debug builds.
    #[inline]
    fn check(&self) {
        debug_assert!((0.0..=1.0).contains(&self.pressure));
        debug_assert!((-1.0..=1.0).contains(&self.lip_slur));
        debug_assert!((0.0..=1.0).contains(&self.hand));
        debug_assert!((0.0..=1.0).contains(&self.cuivre));
    }
}

/// Pressure on a normally supported note, as a fraction.
const NORMAL: f32 = 0.58;

/// The main region coloured by the horn, in Hz.
const PEAK: f32 = 480.0;

/// How the bore responds at one fingering. The player's changes of
/// air and hand position act on this shape every sample.
#[derive(Debug, Clone, Copy, Default)]
struct Bore {
    hz: f32,
    low: f32,
    high: f32,
    middle: f32,
    top: f32,
    soft: f32,
    level: f32,
    harmonic: f32,
    rise: f32,
}

impl Bore {
    /// Shape the pulse that feeds the bell and keep a little
    /// of the first harmonic when the player blows gently.
    fn pulse(self, head: f32, loud: f32, force: f32) -> (f32, f32) {
        let Self { high, low, middle, .. } = self;
        let width = (418.0 + 335.0 * high + 207.0 * loud + (1480.0 - 344.0 * high) * force) * (1.0 - 0.47 * self.top);
        let width = width * (1.0 + 0.170 * (1.0 - loud) + (0.034 - 0.23 * low + 0.084 * high) * force);

        // In the long tube the first few cycles carry a rounder
        // sound. The high notes get to the edge of the pulse
        // sooner. Let the body fill as it comes through.
        let support = (1.0 - high) * (0.47 + 0.53 * middle);
        let weight = (1.0 - high) * (0.35 + 0.43 * low + 0.15 * middle);
        let width = width
            * (1.0 - 0.81 * weight * head * (1.0 - 0.27 * low * force)
                + 0.075 * middle * (1.0 - force)
                + 0.089 * high * head);
        let round = self.soft * (1.0 - loud) + 0.178 * support * head;
        (width, round)
    }

    /// The F side has a fundamental near F1. For a held note, keep
    /// the width of the pulse and the response at this fingering.
    #[inline]
    fn at(&mut self, hz: f32) -> Self {
        if self.hz != hz {
            let low = ((153.0 - hz) / 71.0).clamp(0.0, 1.0);
            let high = ((hz - 280.0) / 180.0).clamp(0.0, 1.0);
            let middle = (1.0 - (hz - 246.0).abs() / 120.0).max(0.0);
            let top = ((hz - 535.0) / 164.0).clamp(0.0, 1.0);
            *self = Self {
                hz,
                low,
                high,
                middle,
                top,
                soft: 0.36 * middle + 0.27 * top,
                level: (330.0 / hz.max(54.0)).sqrt() * 0.85 * (1.0 - 0.20 * low),
                harmonic: (hz / 43.66).max(2.0),
                rise: 1.18 - 0.87 * low + 0.4 * high,
            };
        }
        *self
    }
}

/// A broad region near 480 Hz colours the notes. Stopping the
/// bell with the hand brings out a narrower, higher resonance.
#[derive(Debug, Clone, Copy)]
struct Player {
    breath: Breath,
    mouth: Embouchure<13>,
    vibration: Vibration,
    air: lips::Air,
    lips: Lips,
    shape: Bore,
    bore: MovingBand,
    bell: Band,
    stopped: Band,
    rise: f32,
    level: f32,
}

impl Player {
    /// The long bore needs time to fill.
    fn new(rate: f32) -> Self {
        let bore = MovingBand::new(rate, PEAK);
        Self {
            air: lips::Air::new(rate, 0.000096, 319_783),
            mouth: Embouchure::new(
                rate,
                625_928,
                [
                    1.0,
                    300.0,
                    0.0,
                    0.0,
                    0.0,
                    0.0,
                    0.0,
                    0.0,
                    0.0,
                    bore.warp(0.0),
                    1.0,
                    0.0,
                    0.0,
                ],
            ),
            vibration: Vibration::new(rate, 0.010, 0.073),
            breath: Breath::with_release(rate, 0.035).with_motion(2.0, 0.8),
            shape: Bore::default(),
            lips: Lips::new(rate, 950.0),
            bore,
            bell: Band::new(rate, PEAK, 1.0),
            stopped: Band::new(rate, 1860.0, 1.84),
            rise: per_sample(0.058, rate),
            level: 0.0,
        }
    }

    /// The hand can bring out the upper resonance on its own.
    /// A strong breath also lets it through once the lips settle.
    #[inline]
    fn blow(&mut self, velocity: f32, bore: Bore, stop: f32, edge: f32, drift: f32) -> [f32; 13] {
        let age = self.breath.age();
        let pressure = self.breath.pressure;
        let Bore { high, low, middle, .. } = bore;
        self.mouth.tick(|focus, tension, opening, grain| {
            let start = settling(age, 0.035, 0.190);
            let lock = (1.0 - age / 0.153).max(0.0);
            let spent = 1.0 - self.breath.support(1.0);
            let breath = 0.062 * opening + 0.027 * grain + 0.007 * tension + 0.086 * focus;
            let normal = NORMAL * Breath::strength(velocity);
            let push = pressure - normal;
            let (body, surge) = self.vibration.relative(self.lips.energy(), lips::energy_at(normal));
            // The key sets the starting effort. The air and the
            // energy in the lip can still push it past that point.
            let set = (normal + 0.24 * velocity - 0.525) * 3.25;
            let loud = ease(set + 1.92 * push, 0.926, 0.116).max(0.0);
            let lag = (1.0 - body).clamp(0.0, 1.0);
            let fresh = (1.0 - body - surge).clamp(0.0, 1.0);
            let edge_motion = 0.16 * push + 0.055 * (body - 1.0) + 0.095 * surge;
            let force = (loud * loud * loud * (0.78 + edge) + 0.33 * stop).min(1.75);
            let seat = 1.0 - 0.26 * loud + low * (0.20 + 0.21 * loud);
            let breath = seat * breath;
            let change = -0.061 * (spent - 0.25)
                + (1.05 + 0.74 * low - 0.052 * high - 0.355 * loud - (0.28 * high + 0.12 * middle) * loud) * breath;
            // A light touch leaves more room for small movements of
            // the lip to change the opening. The hand can close it.
            let gentle = settling(velocity, 0.25, 0.62);
            let quiet = gentle * (1.0 - stop);
            let centre = middle * (2.0 - middle);
            let light_air = (0.95 - 0.60 * loud) * quiet * (centre + high).min(1.0);
            let tip = bore.top * bore.top * (1.0 - stop) * settling(velocity, 0.30, 1.0);
            let held = 1.0 - 0.61 * (1.0 - loud) * (1.0 - low) + 0.17 * light_air + 0.06 * tip;
            let head = settling(age, 0.015, 0.141);
            // On a quiet start near middle C the octave comes
            // through in a few cycles. Wait for the lip to carry
            // about a quarter of its usual energy before it opens.
            let light = gentle * centre * start * (4.0 * body).min(1.0);
            let turn = light * (1.1 - 2.3 * settling(body, 0.22, 0.33));
            let (width, round) = bore.pulse(head, loud, force);
            let width = width * (1.0 + 0.13 * turn);
            let round = round - 0.14 * turn;
            let weight = (1.0 - high) * (0.037 + 0.14 * low + 0.18 * force);
            let width = width
                * (1.0 + edge_motion)
                * (1.0 - weight * lag + high * (0.234 * surge - (0.35 + 0.22 * loud) * fresh));
            let round = round + 0.046 * lag * (1.0 - high);
            let gain = bore.level * (1.0 - 0.30 * middle * (1.0 - loud));
            let gain = gain
                * (1.0 + (0.25 + 0.053 * quiet) * push + 0.035 * surge)
                * (0.7 + (0.72 + 0.19 * (1.0 - low)) * force)
                * (1.0 + (0.052 + 0.132 * low + 0.042 * middle) * drift);
            let rim = (0.067
                + 0.074 * middle * loud * (1.0 - force)
                + 0.094 * force
                + 0.088 * high * loud
                + 0.043 * loud * (1.0 - loud))
                * (1.0 - 0.57 * low)
                * (1.0 - (0.73 - 0.44 * high) * start * loud);
            let rise =
                1.0 + 0.415 * high * head + 0.51 * low * force * start - 0.21 * middle * head - 0.66 * low * head;
            // A little air crosses the lips as they settle on the note.
            let puff = 0.012 + 0.012 * (1.0 - loud) + (0.098 - 0.02 * high) * loud * loud;
            let flow = (1.0 - 0.068 * start)
                * (1.0
                    + (0.756 + 0.035 * loud + 0.52 * low - 0.13 * middle - 0.10 * high * force)
                        * breath
                        * (0.58 + 0.42 * held)
                    + (0.003 + 0.012 * low - 0.006 * high - 0.016 * middle * (1.0 - loud)) * tension
                    - 0.003 * grain
                    + (0.027 * middle + 0.014 * high) * (1.0 - force) * opening);
            // Even with the bell open some sound reaches the
            // smaller cavity at the hand. It stands out most
            // before a strong breath brings the high edge through.
            let gap = 0.026 - 0.022 * force
                + (0.055 - 0.028 * high) * (1.0 - loud).powi(4) * (1.0 + 0.29 * grain + 0.30 * tension + 0.29 * focus);
            // The broad peak at the lips moves against the fixed flare.
            // A stopped bell has less of this opening left.
            let shift = -0.078 * (1.0 - high) * lag + (0.063 * high - 0.028) * surge - (0.041 + 0.146 * high) * fresh
                + 0.24 * edge_motion
                + 0.0052 * tension
                + 0.0004 * grain
                + 0.007 * focus
                + (0.008 * high + 0.021 * middle) * (0.83 * opening + 0.52 * grain)
                + 0.004 * (1.0 - middle) * (1.0 - loud) * tension;
            let shift = shift + 0.02 * light_air * tension;
            let warp = self.bore.warp((1.0 - stop) * shift);
            // Around half the peak frequency the first two
            // harmonics already trade weight as the peak moves.
            // A strong reflection can reverse that exchange as
            // the pitch moves between resonances of the tube.
            let returning = (0.115
                + (0.016 * opening + 0.014 * grain + 0.032 * focus)
                    * seat
                    * (1.0 - 0.42 * high * force - 0.24 * middle))
                * (1.0 - 0.91 * centre * (1.0 - 0.6 * force));
            // As the lip settles the two sides of the stroke differ.
            // High up the tight lip bends the ends of the stroke too.
            let curve = light_air
                * (1.0 - settling(age, 0.095, 0.335))
                * (0.082 * centre - 0.009 * (1.0 - 0.64 * high) * (opening + 0.23 * tension));
            let tight = 0.2 * tip * (1.0 + 0.20 * tension + 0.47 * grain + 0.8 * edge_motion - 0.54 * lag);
            [
                1.0 + centred(
                    0.00219 * drift
                        + (0.00118 + 0.00110 * low - 0.00069 * high) * tension
                        + (0.00154 + 0.00068 * high) * opening
                        - 0.00125 * grain,
                ) - 0.028 * lock * lock,
                width
                    * (1.0 + (1.0 - 0.1 * loud) * change * held
                        - (0.024 + (0.255 + 0.10 * low - 0.132 * high) * force - 0.128 * high * (1.0 - force)) * start),
                gain * (flow + 0.021 * light_air * opening + 0.06 * tip * grain)
                    * (1.0 + 0.23 * turn)
                    * (0.857 - 0.135 * low)
                    * (1.0 - 0.176 * high + 0.095 * low)
                    * (1.0 - (0.469 - 0.211 * high) * loud * loud * start)
                    * rise,
                returning,
                (0.026 + 0.005 * high - 0.013 * loud + 0.020 * force + puff * lock) * pressure,
                rim + 0.025 * light_air * grain
                    + 0.16 * edge_motion
                    + 0.024 * middle * tension * (1.0 - force)
                    + 0.092 * high * surge
                    + (0.023 * opening + 0.018 * grain + 0.014 * focus) * loud * seat,
                force,
                round * (1.0 + 0.038 * tension),
                gap,
                warp,
                // Near the broad peak the return can reinforce one
                // harmonic and weaken the next as the lip tightens.
                1.0 + 0.0048 * tension * (1.0 - stop) * middle * (1.0 - 0.70 * force),
                curve,
                tight,
            ]
        })
    }
}

impl Player {
    #[inline]
    fn tick(&mut self, settings: &Settings, play: &Play, reflections: &mut lips::Return) -> f32 {
        settings.check();
        let Settings {
            pressure: breath,
            lip_slur: lip,
            hand,
            cuivre: edge,
        } = *settings;
        let mix = self.breath.stream(play);
        if play.strike {
            self.mouth.strike(play.hz, mix);
        }
        if let Some(mix) = mix {
            self.air.choose(mix);
        }
        self.breath.tick(play, breath, 1.27 - 0.45 * hand);
        let drift = self.breath.aim(play);
        let pressure = self.breath.pressure;
        let normal = self.breath.hz;
        let bore = self.shape.at(normal);
        // Closing the hand lowers the current resonance. The smaller
        // spacing near the top gives a smaller shift in cents.
        let partial = bore.harmonic;
        let stop = hand * hand;
        let bend = 1.0 - stop * (0.32 / partial);
        let [
            pitch,
            width,
            gain,
            reflect,
            hiss,
            rim,
            force,
            round,
            gap,
            warp,
            reach,
            curve,
            tight,
        ] = self.blow(play.velocity, bore, stop, edge, drift);
        let hz = normal * pitch * self.lips.slur(lip, partial, play.strike) * bend;
        let position = self.lips.position();
        let (strength, missing) = self.lips.pulse(position, hz, lips::drive(pressure), width);
        // Keep the two bends independent. The square loses its mean
        // and the cube loses its share of the fundamental. See the
        // quiet horn in docs/research/2026-12-29-breath-and-harmonics.md.
        let square = position * position;
        let displaced = (round + tight * (square - 0.75)) * position - curve * (2.0 * square - 1.0);
        let pulse = strength * (missing + displaced);
        // The effective length follows the hand and part of
        // the change at the lips. The return and the harmonics
        // can still move a little way past one another.
        let pulse = reflections.ring(pulse, (reach - 0.43 * (pitch - 1.0)) / bend, reflect);
        let air = self.air.tick() * hiss;
        let sound = self.bore.tick(pulse + air, warp, 1.0, rim);
        let open = 0.6 * sound + 0.4 * self.bell.tick(sound);
        // The last small gap lets a short burst through. Its higher
        // harmonics stand out most when the player pushes harder.
        let closed = self.stopped.tick(pulse * (1.0 + (0.47 + force) * pulse) + air);
        let target = (pressure * 2.4).min(1.0) * self.breath.support(0.12);
        self.level = flushed(self.level + self.rise * bore.rise * (target - self.level));
        gain * self.level * ((1.0 - 0.83 * hand) * open + (gap + 0.151 * stop * hand) * closed)
    }
}

/// A single French horn in F with a wave returning from its flare.
#[derive(Debug)]
pub struct Horn {
    player: Player,
    reflections: lips::Return,
}

impl Horn {
    /// Prepare a quiet bore for the sample rate in Hz. Allocates the return line.
    #[inline]
    pub fn new(rate: f32) -> Self {
        Self {
            player: Player::new(rate),
            reflections: lips::Return::new(rate, 43.66, 1040.0),
        }
    }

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
}
