//! Soprano recorder. The windway fixes the path of the jet. A thumb
//! leak favours the octave, and the tongue leaves a brief hiss.

use super::air::Registers;
use super::breath::{Breath, PHASE, SUPPLY, TECHNIQUE};
use super::jet::{Radiation, split};
use super::{per_sample, share};
use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use kudelma_dsp::noise::next_white;

/// A recorder with a nearly centred edge and a fixed windway.
pub const ENTRY: Entry = Entry {
    id: "recorder",
    name: "Recorder",
    sketch: true,
    source: "Windway and harmonics, N. H. Fletcher and L. M. Douglas (1980), figure 5. Air modes, Fletcher (1999), section 3",
    struck: false,
    pitches: &[
        523.25,
        587.33,
        659.26,
        830.61,
        932.33,
        1046.5,
        1318.51,
        1479.98,
        1567.98,
        2093.0,
        2349.32,
    ],
    tuned: Tuned::Repeats,
    controls: &[
        Control::new("breath", "Pressure", "%", [0.0, 100.0], 51.0),
        Control::new("thumb", "Thumb leak", "%", [0.0, 100.0], 0.0),
        Control::new("windway", "Windway height", "%", [0.0, 100.0], 48.0),
        Control::new("chiff", "Tongue hiss", "%", [0.0, 100.0], 28.0),
        TECHNIQUE,
        SUPPLY,
        PHASE,
        crate::instrument::SEED,
    ],
    make: |rate| Box::new(Recorder::new(rate)),
};

/// A soprano recorder with a small wind supply.
struct Recorder {
    breath: Breath,
    bore: Registers,
    mouth: Radiation,
    seed: u32,
    gust: f32,
    change: f32,
}

impl Recorder {
    /// An empty pipe with a narrow windway.
    fn new(rate: f32) -> Self {
        Self {
            breath: Breath::new(rate),
            bore: Registers::new(rate),
            mouth: Radiation::new(rate, 0.000091, 0.000058),
            seed: 138_259,
            gust: 0.0,
            change: per_sample(0.0014, rate),
        }
    }
}

impl Instrument for Recorder {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        let [breath, thumb, windway, chiff, technique, supply, phase, seed] = play.settings();
        if let Some(mix) = self.breath.stream(play, seed) {
            self.seed = (138_259 ^ mix).max(1);
        }
        let height = 0.55 + 0.6 * share(windway);
        self.breath
            .tick(play, share(breath), height, [technique, supply, phase]);
        let hz = self.breath.hz;
        let pressure = self.breath.pressure;
        let over = ((self.breath.held_pressure + 0.40 * share(thumb) - 0.71) * 7.0).clamp(0.0, 1.0);
        let aim = self.breath.aim(play);
        let motion = self.bore.tick(hz * (1.0 + 0.0013 * aim), pressure, over);
        // As the player eases off, less of the thin jet meets the edge.
        let wave = motion.wave * (1.0 + 0.225 * aim);

        // A fixed windway on its own gives a weak second throughout.
        // On the VCSL soprano, the second is much stronger near D5 and
        // E6. Give the open tone holes two broad areas of reinforcement.
        let low = ((1000.0 - hz) / 420.0).clamp(0.0, 1.0);
        let near = |centre: f32, width: f32| (1.0_f32 - ((hz - centre) / width).abs()).max(0.0);
        let colour = near(600.0_f32, 90.0) + near(1320.0, 125.0);
        let bias = 0.023 + 0.085 * colour + 0.90 * colour * colour;
        let slope = (0.97 + 0.84 * low + (2.65 - 0.85 * low) * colour) / height;
        let hiss = (1.0 - self.breath.age() * 25.0).max(0.0) * share(chiff);
        let white = next_white(&mut self.seed);
        self.gust += self.change * (white - self.gust);
        let wind = pressure * (white * (0.017 + 0.33 * hiss) + 0.57 * self.gust * wave);
        let jet = (split(bias + slope * wave) - split(bias)) / slope;
        // The same notes also let the fifth through. The high
        // resonance fades as the upper register takes over.
        let fifth = (0.046 + 0.035 * low) * colour * motion.fifth();
        let sound = jet - fifth + wind;
        self.mouth.tick(sound, 0.61) * (0.31 + 0.14 * low + 0.22 * colour) / (1.0 + 0.6 * over)
    }

    fn bytes(&self) -> usize {
        size_of::<Self>()
    }
}
