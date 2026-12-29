//! Horn in F. A long flaring bore and a hand inside the bell.
//! The locked lip and the flow follow Fletcher (1999), sections 3
//! and 7. The change with the hand follows the direction and range
//! measured by A. Watts (2009), figure 14.

use super::air::Band;
use super::breath::{Breath, PHASE, SUPPLY, TECHNIQUE};
use super::embouchure::{Embouchure, centred, settling};
use super::{
    lips::{self, Lips},
    per_sample, share,
};
use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use kudelma_dsp::filter::flushed;

/// A horn player can close the bell and slur to a higher partial.
pub const ENTRY: Entry = Entry {
    id: "horn",
    name: "French horn in F",
    sketch: true,
    source: "Lip flow, N. H. Fletcher (1999), section 7. Hand position compared with A. Watts (2009), figure 14",
    struck: false,
    pitches: &[58.27, 65.41, 98.0, 130.81, 196.0, 261.63, 329.63, 440.0, 523.25, 698.46],
    tuned: Tuned::Repeats,
    controls: &[
        Control::new("breath", "Pressure", "%", [0.0, 100.0], 58.0),
        Control::new("lip", "Lip slur", "%", [-100.0, 100.0], 0.0),
        Control::new("hand", "Close the hand", "%", [0.0, 100.0], 0.0),
        Control::new("edge", "Cuivré", "%", [0.0, 100.0], 22.0),
        TECHNIQUE,
        SUPPLY,
        PHASE,
        crate::instrument::SEED,
    ],
    make: |rate| Box::new(Horn::new(rate)),
};

/// How the bore responds at one fingering. The player's changes of
/// air and hand position act on this shape every sample.
#[derive(Default, Clone, Copy)]
struct Bore {
    hz: f32,
    low: f32,
    high: f32,
    middle: f32,
    width: f32,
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
        let width = (418.0 + 335.0 * high + 207.0 * loud + (1480.0 - 344.0 * high) * force) * self.width;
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
                width: 1.0 - 0.47 * top,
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
struct Horn {
    breath: Breath,
    mouth: Embouchure<9>,
    reflections: lips::Return,
    air: lips::Air,
    lips: Lips,
    shape: Bore,
    bore: Band,
    bell: Band,
    stopped: Band,
    rise: f32,
    level: f32,
}

impl Horn {
    /// The long bore needs time to fill.
    fn new(rate: f32) -> Self {
        Self {
            reflections: lips::Return::new(rate, 43.66, 1040.0),
            air: lips::Air::new(rate, 0.000096, 319_783),
            mouth: Embouchure::new(rate, 625_928, [1.0, 300.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
            breath: Breath::with_release(rate, 0.035).with_motion(2.0, 0.8),
            shape: Bore::default(),
            lips: Lips::new(rate, 950.0),
            bore: Band::new(rate, 480.0, 1.0),
            bell: Band::new(rate, 480.0, 1.0),
            stopped: Band::new(rate, 1860.0, 1.84),
            rise: per_sample(0.058, rate),
            level: 0.0,
        }
    }

    /// The hand can bring out the upper resonance on its own.
    /// A strong breath also lets it through once the lips settle.
    #[inline]
    fn blow(&mut self, velocity: f32, bore: Bore, stop: f32, edge: f32, drift: f32) -> [f32; 9] {
        let age = self.breath.age();
        let pressure = self.breath.pressure;
        let Bore { high, low, middle, .. } = bore;
        self.mouth.tick(|focus, tension, opening, grain| {
            let start = settling(age, 0.035, 0.190);
            let lock = (1.0 - age / 0.153).max(0.0);
            let spent = 1.0 - self.breath.support(1.0);
            let breath = 0.069 * opening + 0.027 * grain + 0.007 * tension + 0.091 * focus;
            let loud = ((pressure + 0.24 * velocity - 0.525) * 3.25).clamp(0.0, 1.0);
            let force = (loud * loud * loud * (0.78 + share(edge)) + 0.33 * stop).min(1.75);
            let change = -0.061 * (spent - 0.25)
                + (1.05 + 0.74 * low - 0.052 * high - 0.355 * loud - (0.28 * high + 0.12 * middle) * loud) * breath;
            let head = settling(age, 0.015, 0.141);
            let (width, round) = bore.pulse(head, loud, force);
            let gain = bore.level * (1.0 - 0.30 * middle * (1.0 - loud));
            let gain = gain
                * (0.7 + (0.72 + 0.19 * (1.0 - low)) * force)
                * (1.0 + (0.028 + 0.118 * low + 0.044 * middle) * drift);
            let rim = (0.067
                + 0.074 * middle * loud * (1.0 - force)
                + 0.094 * force
                + 0.088 * high * loud
                + 0.043 * loud * (1.0 - loud))
                * (1.0 - 0.57 * low)
                * (1.0 - (0.73 - 0.15 * high) * start * loud);
            let rise =
                1.0 + 0.415 * high * head + 0.51 * low * force * start - 0.21 * middle * head - 0.66 * low * head;
            // A little air crosses the lips as they settle on the note.
            let puff = 0.016 + 0.014 * (1.0 - loud) + (0.1 * high + 0.13) * loud * loud;
            let flow = (1.0 - 0.068 * start)
                * (1.0
                    + (0.73 + 0.033 * loud + 0.46 * low - 0.15 * middle - 0.13 * high * force) * breath
                    + (0.003 + 0.012 * low - 0.006 * high - 0.016 * middle * (1.0 - loud)) * tension
                    - 0.003 * grain);
            // Even with the bell open some sound reaches the
            // smaller cavity at the hand. It stands out most
            // before a strong breath brings the high edge through.
            let gap = 0.026 - 0.022 * force
                + (0.055 - 0.028 * high) * (1.0 - loud).powi(4) * (1.0 + 0.29 * grain + 0.29 * tension + 0.21 * focus);
            [
                1.0 + centred(
                    0.00219 * drift
                        + (0.00118 + 0.00110 * low - 0.00069 * high) * tension
                        + (0.00154 + 0.00068 * high) * opening
                        - 0.00125 * grain,
                ) - 0.028 * lock * lock,
                width
                    * (1.0 + (1.0 - 0.1 * loud) * change
                        - (0.024 + (0.276 + 0.10 * low - 0.132 * high) * force - 0.128 * high * (1.0 - force)) * start),
                gain * flow
                    * (1.0 - 0.176 * high + 0.095 * low)
                    * (1.0 - (0.469 - 0.211 * high) * loud * loud * start)
                    * rise,
                0.115 + (0.030 * opening + 0.026 * grain + 0.060 * focus) * (1.0 - 0.42 * high * force - 0.24 * middle),
                (0.026 + 0.005 * high - 0.013 * loud + 0.020 * force + puff * lock) * pressure,
                rim + (0.027 * opening + 0.022 * grain + 0.020 * focus) * loud,
                force,
                round * (1.0 + 0.038 * tension),
                gap,
            ]
        })
    }
}

impl Instrument for Horn {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        let [breath, lip, hand, edge, technique, supply, phase, seed] = play.settings();
        let mix = self.breath.stream(play, seed);
        if play.strike {
            self.mouth.strike(play.hz, mix);
        }
        if let Some(mix) = mix {
            self.air.choose(mix);
        }
        let hand = share(hand);
        self.breath
            .tick(play, share(breath), 1.27 - 0.45 * hand, [technique, supply, phase]);
        let drift = self.breath.aim(play);
        let pressure = self.breath.pressure;
        let normal = self.breath.hz;
        let bore = self.shape.at(normal);
        // Closing the hand lowers the current resonance. The smaller
        // spacing near the top gives a smaller shift in cents.
        let partial = bore.harmonic;
        let stop = hand * hand;
        let bend = 1.0 - stop * (0.32 / partial);
        let [pitch, width, gain, reflect, hiss, rim, force, round, gap] =
            self.blow(play.velocity, bore, stop, edge, drift);
        let hz = normal * pitch * self.lips.slur(share(lip), partial, play.strike) * bend;
        let pulse = self.lips.buzz(hz, pressure, width, round);
        // The effective length follows the hand and part of
        // the change at the lips. The return and the harmonics
        // can still move a little way past one another.
        let pulse = self
            .reflections
            .ring(pulse, (1.0 - 0.43 * (pitch - 1.0)) / bend, reflect);
        let air = self.air.tick() * hiss;
        let sound = self.bore.with_edge(pulse + air, rim);
        let open = 0.6 * sound + 0.4 * self.bell.tick(sound);
        // The last small gap lets a short burst through. Its higher
        // harmonics stand out most when the player pushes harder.
        let closed = self.stopped.tick(pulse * (1.0 + (0.47 + force) * pulse) + air);
        let target = (pressure * 2.4).min(1.0) * self.breath.support(0.12);
        self.level = flushed(self.level + self.rise * bore.rise * (target - self.level));
        gain * self.level * ((1.0 - 0.83 * hand) * open + (gap + 0.151 * stop * hand) * closed)
    }

    fn bytes(&self) -> usize {
        size_of::<Self>() + self.reflections.bytes()
    }
}
