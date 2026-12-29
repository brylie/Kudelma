//! Armenian duduk in A. A wide double reed drives a cylindrical bore.
//! Use the locked amplitudes in Fletcher (1999), section 3, with
//! a closing valve as in section 6. The modes and their weights
//! follow observations in the conical and cylindrical reed study.

use super::air::{Band, Mode, Motion};
use super::breath::{Breath, PHASE, SUPPLY, TECHNIQUE};
use super::{Kept, per_sample, share};
use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use kudelma_dsp::{filter::flushed, noise::next_white, oscillator::sine, phase::Phasor};

/// Sounding F sharp 3 to A4, with continuous control of the intervals.
pub const ENTRY: Entry = Entry {
    id: "duduk",
    name: "Duduk in A",
    sketch: true,
    source: "Closing reed and phase-locked modes, N. H. Fletcher (1999), sections 3 and 6. Harmonic measurements, S. Maugeais and J. P. Dalmont (2024), figures 4, 15 and 16",
    struck: false,
    pitches: &[
        185.0,
        196.0,
        207.65,
        220.0,
        246.94,
        277.18,
        293.66,
        329.63,
        369.99,
        392.0,
        440.0,
    ],
    tuned: Tuned::Repeats,
    controls: &[
        Control::new("breath", "Pressure", "%", [0.0, 110.0], 54.0),
        Control::new("bridle", "Reed opening at the bridle", "%", [10.0, 90.0], 50.0),
        Control::new("lip", "Lip bend", "cent", [-120.0, 200.0], 0.0),
        Control::new("hole", "Cover a tone hole", "%", [0.0, 100.0], 0.0),
        Control::new("vibrato", "Lip vibrato", "cent", [0.0, 38.0], 1.6),
        TECHNIQUE,
        SUPPLY,
        PHASE,
        crate::instrument::SEED,
    ],
    make: |rate| Box::new(Duduk::new(rate)),
};

/// A large reed and a short tube with a strong first resonance.
struct Duduk {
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
    fn new(rate: f32) -> Self {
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

impl Instrument for Duduk {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        let [breath, bridle, lip, hole, vibrato, technique, supply, phase, seed] = play.settings();
        if let Some(mix) = self.breath.stream(play, seed) {
            self.seed = (82_387 ^ mix).max(1);
        }
        let opening = share(bridle) - 0.50;
        let cover = share(hole);
        let half = 4.0 * cover * (1.0 - cover);
        self.breath.tick(
            play,
            share(breath),
            1.27 + 0.97 * opening - 0.0015 * lip,
            [technique, supply, phase],
        );
        let drift = self.breath.aim(play);
        let closing = 1.0 + 0.35 * opening - 0.00052 * lip;
        let pressure = self.breath.pressure / closing;
        let headroom = 1.0 - self.breath.held_pressure / closing;
        let drive = (pressure - 0.28).min(headroom * 1.6).min(0.32);
        let speed = if drive < 0.0 { 0.08 * self.speed } else { self.speed };
        let strength = self.first.tick(speed, drive);
        // A wider tip plays flatter. For this sketch the finger travels
        // through a whole tone. The lips can tune a smaller interval.
        let cents = lip - 120.0 * opening - 200.0 * cover;
        let ratio = self.bend.of(cents, |c| (c / 1200.0).exp2());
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

    fn bytes(&self) -> usize {
        size_of::<Self>()
    }
}
