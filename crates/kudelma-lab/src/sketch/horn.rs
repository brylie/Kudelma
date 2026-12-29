//! Horn in F. A long flaring bore and a hand inside the bell.
//! The locked lip and the flow follow Fletcher (1999), sections 3
//! and 7. The change with the hand follows the direction and range
//! measured by A. Watts (2009), figure 14.

use super::air::Band;
use super::breath::{Breath, PHASE, SUPPLY, TECHNIQUE};
use super::{lips::Lips, per_sample, share};
use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use kudelma_dsp::{filter::flushed, noise::next_white};

/// A horn player can close the bell and slur to a higher partial.
pub const ENTRY: Entry = Entry {
    id: "horn",
    name: "Horn",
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
    lips: Lips,
    shape: Bore,
    bore: Band,
    bell: Band,
    stopped: Band,
    rise: f32,
    level: f32,
    wind: f32,
    seed: u32,
}

impl Horn {
    /// The long bore needs time to fill.
    fn new(rate: f32) -> Self {
        Self {
            breath: Breath::with_release(rate, 0.035).with_motion(2.0, 0.8),
            shape: Bore::default(),
            lips: Lips::new(rate, 950.0),
            bore: Band::new(rate, 480.0, 1.0),
            bell: Band::new(rate, 480.0, 1.0),
            stopped: Band::new(rate, 1510.0, 1.4),
            rise: per_sample(0.058, rate),
            level: 0.0,
            wind: (rate / 48000.0).sqrt(),
            seed: 319_783,
        }
    }
}

impl Instrument for Horn {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        let [breath, lip, hand, edge, technique, supply, phase, seed] = play.settings();
        if let Some(mix) = self.breath.stream(play, seed) {
            self.seed = (319_783 ^ mix).max(1);
        }
        let hand = share(hand);
        self.breath
            .tick(play, share(breath), 1.27 - 0.45 * hand, [technique, supply, phase]);
        let drift = self.breath.aim(play);
        let pressure = self.breath.pressure;
        let normal = self.breath.hz;
        let bore = self.shape.at(normal);
        let Bore { high, low, middle, .. } = bore;
        // Closing the hand lowers the current resonance. The smaller
        // spacing near the top gives a smaller shift in cents.
        let partial = bore.harmonic;
        let stop = hand * hand;
        let bend = 1.0 - stop * (0.32 / partial);
        let hz = normal * self.lips.slur(share(lip), partial, play.strike) * bend * (1.0 + 0.0013 * drift);
        let loud = ((pressure + 0.24 * play.velocity - 0.525) * 3.25).clamp(0.0, 1.0);
        let force = (loud * loud * loud * (0.78 + share(edge)) + 0.33 * stop).min(1.75);
        let width = (365.0 + 382.0 * high + 260.0 * loud + (1470.0 - 405.0 * high) * force) * bore.width;
        let round = bore.soft * (1.0 - loud);
        let pulse = self.lips.buzz(hz, pressure, width, round);
        let air = next_white(&mut self.seed) * (0.029 + 0.010 * high + 0.013 * (1.0 - loud)) * self.wind * pressure;
        let sound = self.bore.tick(pulse + air);
        let open = 0.6 * sound + 0.4 * self.bell.tick(sound);
        // The last small gap lets a short burst through. Its higher
        // harmonics stand out most when the player pushes harder.
        let closed = self.stopped.tick(pulse * (1.0 + force * pulse) + air);
        let gain = bore.level * (1.0 - 0.31 * middle * (1.0 - loud));
        let target = (pressure * 2.4).min(1.0) * self.breath.support(0.12);
        self.level = flushed(self.level + self.rise * bore.rise * (target - self.level));
        let level = gain * self.level * (0.72 + 0.79 * force) * (1.0 + (0.049 + 0.161 * low + 0.064 * middle) * drift);
        level * ((1.0 - 0.83 * hand) * open + 0.155 * stop * hand * closed)
    }

    fn bytes(&self) -> usize {
        size_of::<Self>()
    }
}
