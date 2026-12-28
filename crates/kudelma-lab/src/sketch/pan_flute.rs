//! Pan flute. Each pipe is stopped. Its next resonance is a twelfth
//! above the note, and the player can tilt the rim to flatten it.

use super::air::Mode;
use super::breath::{Breath, PHASE, SUPPLY, TECHNIQUE};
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
        TECHNIQUE,
        SUPPLY,
        PHASE,
        crate::instrument::SEED,
    ],
    make: |rate| Box::new(PanFlute::new(rate)),
};

/// A stopped pipe, its next odd mode, and the turbulence at its rim.
struct PanFlute {
    rate: f32,
    breath: Breath,
    phase: Phasor,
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
        let [breath, tilt, lips, puff, technique, supply, phase, seed] = play.settings();
        if let Some(mix) = self.breath.stream(play, seed) {
            self.seed = (754_263 ^ mix).max(1);
        }
        let lips = share(lips);
        let puff = share(puff);
        self.breath
            .tick(play, share(breath), 0.7 + 0.7 * lips, [technique, supply, phase]);
        // Partly covering the rim lowers the pitch up to a semitone.
        self.angle += self.tilt * (share(tilt) - self.angle);
        let aim = self.breath.aim(play);
        let hz = self.breath.hz * (1.0 - 0.056126 * self.angle + 0.0014 * aim);
        let pressure = self.breath.pressure;
        let high = ((hz - 385.0) / 650.0).clamp(0.0, 1.0);
        let over = ((self.breath.held_pressure - 0.66 - 0.16 * lips - 0.08 * high) * 7.0).clamp(0.0, 1.0);

        let base = sine(self.phase.tick(Phasor::step_for(hz, self.rate)));
        let third = base * (3.0 - 4.0 * base * base);
        let first = base * self.first.tick(self.speed, pressure * (1.0 - over) - 0.22);
        let upper = third * self.third.tick(self.speed, pressure * over - 0.24);
        let wave = first + upper;
        // The narrow jets on the higher pipes give the even harmonics
        // more room. An asymmetric jet makes them even on a closed pipe.
        let bias = 0.012 + 0.29 * high + 0.12 * self.angle;
        let width = 2.85 - lips;
        let caught = wave * (1.0 + aim * (0.19 + 0.04 * lips));
        let tone = (split(bias + width * caught) - split(bias)) / width;
        // In a puff the fundamental stays tonal. Spread a narrow band
        // of noise around the first two odd resonances instead of
        // keeping a full set of steady harmonics.
        let white = next_white(&mut self.seed);
        self.wind = flushed(self.wind + self.change * (white - self.wind));
        let air = self.wind * (base + third) + white * 0.014;
        let burst = (1.0 - self.breath.age() * 12.0).max(0.0);
        let sound = tone + puff * (0.65 * wave - tone) + pressure * (0.2 + puff * (1.5 + 2.0 * burst)) * air;
        self.mouth.tick(sound, 0.32) * 0.47 / (1.0 + 0.6 * over)
    }

    fn bytes(&self) -> usize {
        size_of::<Self>()
    }
}
