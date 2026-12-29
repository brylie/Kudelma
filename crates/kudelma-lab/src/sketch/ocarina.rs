//! Ocarina. Air in the holes moves against a single cushion of air.
//! Helmholtz (1863) gives the frequency. Increasing flow can pull it
//! sharp, but there is no second pipe mode waiting an octave above.

use super::air::Mode;
use super::breath::{Breath, PHASE, SUPPLY, TECHNIQUE};
use super::jet::Radiation;
use super::{per_sample, share};
use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use kudelma_dsp::{filter::flushed, noise::next_white, oscillator::sine, phase::Phasor};

#[cfg(test)]
mod tests;

/// A vessel flute. A finger closes part of the effective open area.
pub const ENTRY: Entry = Entry {
    id: "ocarina",
    name: "Ocarina",
    sketch: true,
    source: "Cavity resonance, H. von Helmholtz (1863). Mode amplitude, N. H. Fletcher (1999), section 3",
    struck: false,
    pitches: &[
        440.0,
        493.88,
        587.33,
        659.26,
        830.61,
        880.0,
        932.33,
        1046.5,
        1108.73,
        1567.98,
        1975.53,
    ],
    tuned: Tuned::Repeats,
    controls: &[
        Control::new("breath", "Pressure", "%", [0.0, 100.0], 50.0),
        Control::new("cover", "Area covered", "%", [0.0, 25.0], 0.0),
        Control::new("rock", "Finger vibrato", "%", [0.0, 6.0], 0.0),
        Control::choice("vessel", "Vessel", &["Standard", "Small"]),
        Control::new("noise", "Wind noise", "%", [0.0, 100.0], 18.0),
        Control::new("movement", "Breath movement", "%", [0.0, 100.0], 50.0),
        TECHNIQUE,
        SUPPLY,
        PHASE,
        crate::instrument::SEED,
    ],
    make: |rate| Box::new(Ocarina::new(rate)),
};

/// Small changes in how much air catches the edge. A slow fluctuation
/// changes the level. Faster ones move the phase a little. Both follow
/// a clock in seconds so the same player moves at every sample rate.
struct Stream {
    clock: Phasor,
    step: f64,
    seed: u32,
    flow: f32,
    flutter: f32,
    current: f32,
    lag: f32,
    hiss: f32,
    colour: f32,
    gain: f32,
}

impl Stream {
    /// Slow flow, a quicker flutter, and noise spread about the note.
    fn new(rate: f32) -> Self {
        Self {
            clock: Phasor::new(),
            step: Phasor::step_for(240.0, rate),
            seed: 853_942,
            flow: 0.0,
            flutter: 0.0,
            current: 0.0,
            lag: per_sample(0.004, rate),
            hiss: 0.0,
            colour: per_sample(0.0011, rate),
            gain: (rate / 48_000.0).sqrt(),
        }
    }

    /// The jet can wander off the edge with almost no change in pitch.
    /// The faster quiver pulls on the timing of the oscillation.
    #[inline]
    fn move_air(&mut self, amount: f32) -> (f32, f32) {
        let old = self.clock.phase();
        self.clock.advance(self.step);
        if self.clock.phase() < old {
            self.flow += 0.12 * (next_white(&mut self.seed) - self.flow);
            self.flutter += 0.23 * (next_white(&mut self.seed) - self.flutter);
        }
        self.current += self.lag * (self.flutter - self.current);
        (amount * self.flow, amount * self.current)
    }

    /// Add a band of wind near the resonance over the smaller direct hiss.
    #[inline]
    fn noise(&mut self, white: f32, base: f32, top: f32) -> f32 {
        self.hiss = flushed(self.hiss + self.colour * (white - self.hiss));
        (2.1 * self.hiss * base + (0.135 - 0.104 * top) * white) * self.gain
    }
}

/// A single mode with the slight distortion of the air at the edge.
struct Ocarina {
    rate: f32,
    breath: Breath,
    phase: Phasor,
    finger: Phasor,
    stream: Stream,
    cavity: Mode,
    speed: f32,
    mouth: Radiation,
    approach: f32,
    covered: f32,
    small: f32,
    seed: u32,
}

impl Ocarina {
    /// An empty vessel with the holes for the played note uncovered.
    fn new(rate: f32) -> Self {
        Self {
            rate,
            breath: Breath::new(rate),
            phase: Phasor::new(),
            finger: Phasor::new(),
            stream: Stream::new(rate),
            cavity: Mode::default(),
            speed: (680.0 / rate).min(0.06),
            mouth: Radiation::new(rate, 0.00009, 0.00005),
            approach: per_sample(0.007, rate),
            covered: 0.0,
            small: 0.0,
            seed: 738_261,
        }
    }

    /// The key already sets the pitch at normal pressure for this
    /// velocity. Reduce the remaining hole area with the finger.
    /// With a fixed neck length and volume, frequency follows the
    /// square root of that area. The pressure slope is our choice.
    #[inline]
    fn frequency(&self, velocity: f32) -> f32 {
        let extra = self.breath.pressure - 0.50 * Breath::strength(velocity);
        self.breath.hz * (1.0 - self.covered).sqrt() * (1.0 + 0.09 * extra)
    }
}

impl Instrument for Ocarina {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        let [
            breath,
            cover,
            rock,
            vessel,
            noise,
            movement,
            technique,
            supply,
            phase,
            seed,
        ] = play.settings();
        if let Some(mix) = self.breath.stream(play, seed) {
            self.seed = (738_261 ^ mix).max(1);
            self.stream.seed = (853_942 ^ mix).max(1);
        }
        self.small += self.approach * (vessel - self.small);
        self.breath.tick(
            play,
            share(breath),
            0.76 - 0.15 * self.small,
            [technique, supply, phase],
        );

        // Rock a finger towards the hole after the start of the note.
        // It can take away open area, never add more than was uncovered.
        if play.strike {
            // Different keys in a chord must not all waver together.
            self.stream.seed = (self.stream.seed ^ (play.hz * 10.0).round() as u32).max(1);
            self.finger.reset();
        }
        let dip = if rock > 0.0 {
            let turn = self.finger.tick(Phasor::step_for(5.3, self.rate));
            let reach = ((self.breath.age() - 0.1) / 0.24).clamp(0.0, 1.0);
            share(rock) * reach * (0.5 - 0.5 * sine(turn + 0.25))
        } else {
            0.0
        };
        self.covered += self.approach * (share(cover) + dip - self.covered);
        let hz = self.frequency(play.velocity);
        let amount = share(movement) * 2.0;
        let (flow, flutter) = self.stream.move_air(amount);
        let moving = hz * (1.0 + 0.0025 * flow);
        let phase = self.phase.tick(Phasor::step_for(moving, self.rate));
        let base = sine(phase + (0.000162 * hz).min(0.204) * flutter);
        let pressure = self.breath.pressure;
        // Above half travel the jet can miss more of the edge.
        // Allow deeper dips without increasing the peak or the pitch
        // swing. At full travel and normal pressure the lowest drive
        // is 0.50 * (1 - 0.74 * 0.80), still above the loss of 0.17.
        let extra = (amount - 1.0).max(0.0).powi(2);
        let caught = (flow * (1.0 + extra)).clamp(-0.55 - 0.25 * extra, 0.55);
        let drive = pressure * (1.0 + 0.74 * caught);
        let amplitude = self.cavity.tick(self.speed, drive - 0.17);
        let wave = amplitude * base;

        // A little edge sound remains, chiefly on the lower notes of
        // each vessel. The small one has a clearer fourth on low B flat.
        let relative = hz / (1.0 + self.small);
        let low = ((940.0 - relative) / 370.0).clamp(0.0, 1.0);
        let square = wave * wave;
        let middle = (1.0 - ((relative - 585.0) / 140.0).abs()).max(0.0);
        let even = 0.016 + 0.046 * low + (0.13 + 0.17 * low) * self.small;
        let odd = 0.013 + 0.19 * low + 0.24 * middle + 0.12 * self.small;
        let tone = wave + square * (even + wave * odd);
        let rim = ((1070.0 - hz) / 140.0).clamp(0.0, 1.0);
        let edge = self.small * rim * 7.0 * square * (square - amplitude * amplitude);
        let wind = self
            .stream
            .noise(next_white(&mut self.seed), base, low * (1.0 - self.small))
            * pressure
            * share(noise)
            * (0.88 - 0.065 * self.small);
        // Strong air pushes more of the jet past the opening.
        let gain = 0.35 / (1.0 + 1.15 * (drive - 0.60).max(0.0));
        self.mouth.tick(tone + edge + wind, 0.09) * gain
    }

    fn bytes(&self) -> usize {
        size_of::<Self>()
    }
}
