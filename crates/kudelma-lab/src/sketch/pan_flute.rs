//! Pan flute. Each pipe is stopped. Its next resonance is a twelfth
//! above the note, and the player can tilt the rim to flatten it.

use super::air::{Band, Mode};
use super::breath::{Breath, PHASE, SUPPLY, TECHNIQUE, gesture_rate};
use super::embouchure::Embouchure;
use super::jet::{Radiation, split};
use super::{per_sample, share};
use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use kudelma_dsp::{filter::flushed, noise::next_white, oscillator::sine, phase::Phasor};

/// A row of stopped pipes, with a choice of sustained or percussive air.
pub const ENTRY: Entry = Entry {
    id: "pan-flute",
    name: "Pan Flute",
    sketch: true,
    source: "Stopped pipes and air jets, N. H. Fletcher (2005), figures 5 and 6. Air modes, Fletcher (1999), section 3",
    struck: false,
    pitches: &[
        349.23,
        392.0,
        440.0,
        523.25,
        659.26,
        783.99,
        1046.5,
        1318.51,
        1567.98,
        2093.0,
    ],
    tuned: Tuned::Repeats,
    controls: &[
        Control::new("breath", "Pressure", "%", [0.0, 100.0], 54.0),
        Control::new("tilt", "Tilt away", "%", [0.0, 100.0], 0.0),
        Control::new("lips", "Lip opening", "%", [0.0, 100.0], 50.0),
        Control::new("puff", "Percussive air", "%", [0.0, 100.0], 12.0),
        Control::new("vibrato", "Breath vibrato", "%", [0.0, 100.0], 0.0),
        TECHNIQUE,
        SUPPLY,
        PHASE,
        crate::instrument::SEED,
    ],
    make: |rate| Box::new(PanFlute::new(rate)),
};

/// The slant of the jet depends on the rim the player has chosen
/// and how far the pipe is tipped away. Reuse it on a held note.
#[derive(Default)]
struct Rim {
    pipe: f32,
    tilt: f32,
    bias: f32,
    centre: f32,
    high: f32,
    width: f32,
    scale: f32,
    motion: f32,
    lips: f32,
    loss: f32,
}

impl Rim {
    /// Short pipes leave more room for the even harmonics.
    #[inline]
    fn set(&mut self, pipe: f32, tilt: f32, lips: f32) {
        if self.pipe != pipe || self.tilt != tilt || self.lips != lips {
            self.lips = lips;
            self.width = 2.85 - lips;
            self.scale = 1.0 / self.width;
            self.motion = 0.19 + 0.04 * lips;
            self.pipe = pipe;
            self.tilt = tilt;
            self.high = ((pipe - 385.0) / 650.0).clamp(0.0, 1.0);
            self.bias = 0.012 + 0.29 * self.high + 0.12 * tilt;
            self.centre = split(self.bias);
            self.loss = 0.66 + 0.16 * lips + 0.08 * self.high;
        }
    }
}

/// On a short pipe a given change in pressure has more effect on pitch.
struct Breathing {
    beat: Phasor,
    step: f64,
    lag: f32,
    wander: f32,
    lips: Embouchure<7>,
}

impl Breathing {
    /// Start with the steady tone.
    fn new(rate: f32) -> Self {
        Self {
            beat: Phasor::new(),
            step: Phasor::step_for(4.7, gesture_rate(rate)),
            lag: per_sample(0.15, gesture_rate(rate)),
            wander: 0.0,
            lips: Embouchure::new(rate, 783_479, [0.0, 1.0, 0.10, 0.021, 1.0, 1.0, 0.0]),
        }
    }

    /// The pitch correction follows the pressure. The third harmonic
    /// grows when a regular breath pulse gets stronger, but can also
    /// take energy from the first as the jet moves off centre.
    #[inline]
    fn tick(&mut self, aim: f32, high: f32, age: f32, vibrato: f32, pressure: f32) -> [f32; 7] {
        self.lips.tick(|focus, tension, jaw, grain| {
            self.wander = flushed(self.wander + self.lag * (aim - self.wander));
            let rock = sine(self.beat.tick(self.step)) * share(vibrato) * (age * 4.0).min(1.0);

            // Pressure brings up the fifth and seventh well before
            // the jump to the next register. Air missing the rim
            // and air caught by the edge change on different paths.
            let firm = ((pressure - 0.547) * 4.0).clamp(0.0, 1.0);
            let low = (1.0 - high * 2.9).clamp(0.0, 1.0);
            let spill = 0.093 * jaw + 0.12 * focus + 0.084 * grain - 0.06 * tension;
            let drift = (0.012 * focus - 0.014 * jaw - 0.006 * grain + 0.006 * tension) * (1.0 - 0.48 * share(vibrato));
            let feed = 0.108 + 0.055 * high - 0.095 * aim - 0.044 * self.wander + 0.107 * rock;
            let short = ((high - 0.58) * 2.8).clamp(0.0, 1.0);
            let fifth =
                (0.027 + 0.020 * high + (0.265 * low + 0.103 * short) * firm) * (1.0 + 1.28 * spill + 0.30 * rock);
            let seventh = (0.019 + 0.215 * low * firm + 0.026 * firm)
                * (1.0 + 0.154 * jaw - 0.147 * focus + 0.083 * tension + 0.35 * rock)
                * (1.0 - 0.73 * high);
            [
                0.0021 * aim - 0.0038 * self.wander + (0.008 + 0.009 * high * high) * rock,
                1.0 + 0.158 * aim + 0.278 * rock,
                feed + drift,
                fifth,
                1.0 + spill + 0.76 * (1.0 - age * 10.0).max(0.0),
                1.0 + (0.045 * focus + 0.05 * jaw + 0.018 * tension - 0.017 * grain) * (0.74 + 0.55 * firm),
                seventh,
            ]
        })
    }
}

/// A stopped pipe, its next odd mode, and the turbulence at its rim.
struct PanFlute {
    rate: f32,
    breath: Breath,
    phase: Phasor,
    movement: Breathing,
    air: f32,
    hiss: Band,
    rim: Rim,
    first: Mode,
    third: Mode,
    speed: f32,
    angle: f32,
    tilt: f32,
    mouth: Radiation,
    seed: u32,
    wind: f32,
    change: f32,
}

impl PanFlute {
    /// Start with the pipe vertical.
    fn new(rate: f32) -> Self {
        Self {
            rate,
            breath: Breath::new(rate),
            phase: Phasor::new(),
            movement: Breathing::new(rate),
            air: (rate / 48_000.0).sqrt(),
            hiss: Band::new(rate, 3800.0, 1.33),
            rim: Rim::default(),
            first: Mode::default(),
            third: Mode::default(),
            speed: (820.0 / rate).min(0.06),
            angle: 0.0,
            tilt: per_sample(0.009, rate),
            mouth: Radiation::new(rate, 0.00006, 0.000065),
            seed: 754_263,
            wind: 0.0,
            change: per_sample(0.003, rate),
        }
    }
}

impl Instrument for PanFlute {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        let [breath, tilt, lips, puff, vibrato, technique, supply, phase, seed] = play.settings();
        let mix = self.breath.stream(play, seed);
        if play.strike {
            self.movement.lips.strike(play.hz, mix);
        }
        if let Some(mix) = mix {
            self.seed = (754_263 ^ mix).max(1);
        }
        let lips = share(lips);
        let puff = share(puff);
        self.breath
            .tick(play, share(breath), 0.7 + 0.7 * lips, [technique, supply, phase]);
        // Partly covering the rim lowers the pitch up to a semitone.
        self.angle = flushed(self.angle + self.tilt * (share(tilt) - self.angle));
        let aim = self.breath.aim(play);
        self.rim.set(self.breath.hz, self.angle, lips);
        let high = self.rim.high;
        let [bend, level, third_gain, fifth_gain, spill, reach, seventh_gain] =
            self.movement
                .tick(aim, high, self.breath.age(), vibrato, self.breath.pressure);
        let hz = self.breath.hz * (1.0 - 0.056126 * self.angle + bend);
        let pressure = self.breath.pressure;
        let over = ((self.breath.held_pressure - self.rim.loss) * 7.0).clamp(0.0, 1.0);

        let base = sine(self.phase.tick(Phasor::step_for(hz, self.rate)));
        let third = base * (3.0 - 4.0 * base * base);
        let strength = self.first.tick(self.speed, pressure * (1.0 - over) - 0.22);
        let first = base * strength;
        let upper = third * self.third.tick(self.speed, pressure * over - 0.24);
        let wave = first + upper;
        let caught = wave * (1.0 + aim * self.rim.motion) * reach;
        let rim = (split(self.rim.bias + self.rim.width * caught) - self.rim.centre) * self.rim.scale;
        // The jet feeds the next three odd harmonics in the lower
        // register. Each step uses the identity
        // sin((n+2)x) = 2 cos(2x) sin(nx) - sin((n-2)x).
        let fifth = (2.0 - 4.0 * base * base) * third - base;
        let seventh = (2.0 - 4.0 * base * base) * fifth - third;
        let tone = rim + strength * (third_gain * third + fifth_gain * fifth + seventh_gain * seventh);
        // In a puff the fundamental stays tonal. Spread a narrow band
        // of noise around the first two odd resonances instead of
        // keeping a full set of steady harmonics.
        let white = next_white(&mut self.seed);
        self.wind = flushed(self.wind + self.change * (white - self.wind));
        let air = self.wind * (base + third);
        let hiss = self.hiss.with_edge(white, 0.28) * self.air * (0.164 + 0.122 * puff) * spill;
        let burst = (1.0 - self.breath.age() * 9.0).max(0.0);
        let rise = 1.0 - burst * (1.0 - puff);
        let sound = (tone + puff * (0.65 * wave - tone)) * rise * level
            + pressure * ((0.166 + puff * (1.5 + 2.0 * burst)) * air + hiss);
        // The much stronger upper mode needs less gain.
        self.mouth.tick(sound, 0.32) * (0.47 - 0.17625 * over)
    }

    fn bytes(&self) -> usize {
        size_of::<Self>()
    }
}
