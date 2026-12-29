//! Soprano recorder. The windway fixes the path of the jet. A thumb
//! leak favours the octave, and the tongue leaves a brief hiss.

use super::air::Registers;
use super::breath::{Breath, PHASE, SUPPLY, TECHNIQUE};
use super::embouchure::{Embouchure, centred, settling};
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
    lips: Embouchure<11>,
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
            lips: Embouchure::new(rate, 208_057, [1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
            bore: Registers::new(rate),
            mouth: Radiation::new(rate, 0.000091, 0.000058),
            seed: 138_259,
            gust: 0.0,
            change: per_sample(0.0014, rate),
        }
    }

    /// A short hiss at the tongue and a gust around the pitch of
    /// the pipe. Both die with the pressure.
    #[inline]
    fn turbulence(&mut self, wave: f32, air: f32, chiff: f32) -> f32 {
        let hiss = (1.0 - self.breath.age() * 25.0).max(0.0) * share(chiff);
        let white = next_white(&mut self.seed);
        self.gust += self.change * (white - self.gust);
        self.breath.pressure * (white * (air + 0.33 * hiss) + 0.57 * self.gust * wave)
    }
}

/// Air reaches the fixed edge through the windway. The thumb
/// opens a vent that helps the upper mode speak.
struct Windway<'a> {
    breath: &'a Breath,
    thumb: f32,
    height: f32,
    aim: f32,
}

impl Windway<'_> {
    /// Set the jet and the return together at the rate of the lips.
    #[inline]
    fn shape(self, focus: f32, tension: f32, jaw: f32, grain: f32) -> [f32; 11] {
        let Self {
            breath,
            thumb,
            height,
            aim,
        } = self;
        let hz = breath.hz;
        let over = ((breath.held_pressure + 0.40 * share(thumb) - 0.71) * 7.0).clamp(0.0, 1.0);
        let low = ((1000.0 - hz) / 420.0).clamp(0.0, 1.0);
        let high = ((hz - 1350.0) * 0.0014).clamp(0.0, 1.0);
        // Two fingerings near D5 and E6 give a stronger
        // second harmonic. Ease into them on a pitch slide.
        let near = |centre: f32, width: f32| (1.0_f32 - ((hz - centre) / width).abs()).max(0.0);
        let colour = near(600.0_f32, 90.0) + near(1320.0, 125.0);

        // The windway fixes the direction of the jet. As its
        // speed changes, the returning wave deflects it by a
        // different amount at the edge.
        let settled = 1.0 - settling(breath.age(), 0.05, 0.17);
        let shift = (0.304 * jaw + 0.163 * tension - 0.29 * focus + 0.125 * grain) * settled;
        let bent = 1.0
            + centred(
                0.0013 * focus + 0.00006 * tension + (0.0014 + 0.0018 * low) * jaw - 0.00062 * grain
                    + (0.00037 - 0.0012 * high) * aim,
            );
        let bias = (0.023 + 0.085 * colour + (0.79 + 0.05 * low) * colour * colour + 0.105 * high)
            * (1.0 + shift * (1.0 + 0.28 * colour));
        let slope = (0.97 + 0.84 * low + (2.65 - 0.85 * low) * colour) / height * (1.0 - 0.32 * shift);
        let reach = 1.0 + 0.163 * aim + 0.027 * focus - 0.026 * jaw;

        // The fixed edge leaves a little odd resonance even
        // on a very soft note. On the brighter fingerings
        // the reflected fourth opposes the one from the jet.
        let third = (0.016 + 0.044 * colour - 0.026 * low + 0.043 * high) * (1.0 - 0.64 * shift + 0.245 * tension)
            + (0.012 * jaw + 0.013 * focus + 0.008 * tension - 0.006 * grain) * settled;
        let fourth = colour * (0.024 + 0.01 * low) * (1.0 + 0.56 * shift - 0.14 * focus + 0.13 * jaw);
        let fifth =
            (0.015 + 0.016 * low + 0.031 * colour) * (1.0 + 0.16 * focus - 0.24 * jaw - 0.103 * tension + 0.25 * aim);
        let wind = 0.015 * (1.0 + 0.085 * grain + 0.08 * tension);
        // The jet can miss the edge as it opens. The overall
        // level then falls while the second harmonic gains
        // ground, especially near the top of the pipe.
        let leak = ((0.22 + 0.034 * high - 0.085 * low * colour) * aim
            + 0.019 * grain
            + (0.018 + 0.044 * high + 0.06 * colour * (1.0 - low)) * tension
            + 0.028 * jaw
            - 0.065 * focus)
            * settled;
        let level = (1.0 - leak) * (0.31 + 0.14 * low + 0.22 * colour) / (1.0 + 0.6 * over)
            * (1.0 - (0.22 * low + 0.68 * high) * settling(breath.age(), 0.015, 0.11));
        [
            bent,
            over,
            bias,
            slope,
            split(bias),
            reach,
            third,
            fourth,
            fifth,
            wind,
            level,
        ]
    }
}

impl Instrument for Recorder {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        let [breath, thumb, windway, chiff, technique, supply, phase, seed] = play.settings();
        let mix = self.breath.stream(play, seed);
        if play.strike {
            self.lips.strike(play.hz, mix);
        }
        if let Some(mix) = mix {
            self.seed = (138_259 ^ mix).max(1);
        }
        let height = 0.55 + 0.6 * share(windway);
        self.breath
            .tick(play, share(breath), height, [technique, supply, phase]);
        let hz = self.breath.hz;
        let aim = self.breath.aim(play);
        let [
            pitch,
            over,
            bias,
            slope,
            centre,
            reach,
            third,
            fourth,
            fifth,
            air,
            level,
        ] = self.lips.tick(|focus, tension, jaw, grain| {
            let edge = Windway {
                breath: &self.breath,
                thumb,
                height,
                aim,
            };
            edge.shape(focus, tension, jaw, grain)
        });
        let motion = self.bore.tick(hz * pitch, self.breath.pressure, over);
        let wave = motion.wave * reach;
        let wind = self.turbulence(wave, air, chiff);
        let jet = (split(bias + slope * wave) - centre) / slope;
        let sound = jet + third * motion.third() - fourth * motion.fourth() - fifth * motion.fifth() + wind;
        self.mouth.tick(sound, 0.61) * level
    }

    fn bytes(&self) -> usize {
        size_of::<Self>()
    }
}
