//! Amplitudes of phase-locked air modes, after N. H. Fletcher (1999),
//! section 3, equations 3.5 to 3.7. For a short pipe a step per unit
//! of tube length is expensive. Follow just its strongest modes.

#[cfg(test)]
mod tests;

use super::{breath::gesture_rate, per_sample};
use crate::{
    filter::{
        flushed, prewarp,
        svf::{Coefficients, Svf},
    },
    oscillator::sine,
    phase::Phasor,
};

/// Amplitude of one self-sustaining resonance.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Mode(f32);

impl Mode {
    /// Energy in the vibrating mode, before shaping the radiated sound.
    #[inline]
    pub fn energy(&self) -> f32 {
        self.0 * self.0
    }

    /// Positive drive above the loss starts a mode. Let the loss grow
    /// with the energy in that mode, so the square of the amplitude
    /// settles near the excess drive. A little flow starts it from rest.
    #[inline]
    pub fn tick(&mut self, speed: f32, drive: f32) -> f32 {
        if self.0 == 0.0 && drive <= 0.0 {
            return 0.0;
        }
        let change = (drive - self.energy()) * self.0 + 0.0007 * drive.max(0.0);
        self.0 = flushed(self.0 + speed * change);
        self.0
    }
}

/// Ease into a limit without losing the response to a further push.
/// The slope is one at the knee. The limit is `knee + room`.
#[inline]
pub fn ease(x: f32, knee: f32, room: f32) -> f32 {
    let extra = (x - knee).max(0.0);
    x - extra * extra / (room + extra)
}

/// Two memories of the energy in the vibrating mode. The difference
/// picks up a push or retreat, including a second push on the same
/// key. A change of note does not empty the instrument.
#[derive(Debug, Clone, Copy)]
pub struct Vibration {
    fast: f32,
    slow: f32,
    front: f32,
    body: f32,
}

impl Vibration {
    /// Time constants in seconds. Read at the player's gesture rate.
    #[inline]
    pub fn new(rate: f32, fast: f32, slow: f32) -> Self {
        let rate = gesture_rate(rate);
        Self {
            fast: per_sample(fast, rate),
            slow: per_sample(slow, rate),
            front: 0.0,
            body: 0.0,
        }
    }

    /// Fast and slow readings in the input's units.
    #[inline]
    pub fn tick(&mut self, energy: f32) -> (f32, f32) {
        self.front = flushed(self.front + self.fast * (energy - self.front));
        self.body = flushed(self.body + self.slow * (energy - self.body));
        (self.front, self.body)
    }

    /// Normalise the slow reading and the change since then by
    /// the energy on a normally blown note above threshold.
    #[inline]
    pub fn relative(&mut self, energy: f32, reference: f32) -> (f32, f32) {
        let (front, body) = self.tick(energy);
        let scale = reference.recip();
        (body * scale, (front - body) * scale)
    }
}

/// Two vibrations at a common phase. The bore also lets out a
/// little of the higher harmonics driven by the jet.
#[derive(Debug, Clone, Copy)]
pub(super) struct Motion {
    pub wave: f32,
    base: f32,
    strength: f32,
}

impl Motion {
    /// A single resonance with a known phase and amplitude.
    #[inline]
    pub fn fundamental(base: f32, strength: f32) -> Self {
        Self {
            wave: base * strength,
            base,
            strength,
        }
    }

    /// A straight piccolo lets more of the third through.
    #[inline]
    pub fn third(&self) -> f32 {
        self.strength * self.base * (3.0 - 4.0 * self.base * self.base)
    }

    /// A fourth harmonic, in cosine phase. Cosine of twice the
    /// angle is one minus twice the squared sine of the angle.
    #[inline]
    pub fn fourth(&self) -> f32 {
        let square = self.base * self.base;
        self.strength * (1.0 - 8.0 * square * (1.0 - square))
    }

    /// The fifth locked to the first register, by the sine addition law.
    #[inline]
    pub fn fifth(&self) -> f32 {
        let square = self.base * self.base;
        self.strength * self.base * (5.0 + square * (16.0 * square - 20.0))
    }
}

/// A short pipe with two registers. The jet can feed either resonance.
#[derive(Debug, Clone, Copy)]
pub(super) struct Registers {
    rate: f32,
    phase: Phasor,
    first: Mode,
    second: Mode,
    speed: f32,
}

impl Registers {
    /// Two quiet modes a factor of two apart.
    #[inline]
    pub fn new(rate: f32) -> Self {
        Self {
            rate,
            phase: Phasor::new(),
            first: Mode::default(),
            second: Mode::default(),
            speed: (800.0 / rate).min(0.06),
        }
    }

    /// The two modes share the air, and lose a little more while
    /// the other mode is strong. The shared phase locks their pitches.
    #[inline]
    pub fn tick(&mut self, hz: f32, pressure: f32, over: f32) -> Motion {
        let step = Phasor::step_for(hz, self.rate);
        let base = sine(self.phase.tick(step));
        let octave = 2.0 * base * base - 1.0;
        let low = pressure * (1.0 - over) - 0.19 - 0.22 * self.second.0.powi(2);
        let high = pressure * over - 0.22 - 0.22 * self.first.0.powi(2);
        let strength = self.first.tick(self.speed, low);
        let wave = strength * base + self.second.tick(self.speed, high) * octave;
        Motion { wave, base, strength }
    }
}

/// A region that the bore or bell brings out in the radiated sound.
#[derive(Debug, Clone, Copy)]
pub struct Band {
    filter: Svf,
    coefficients: Coefficients,
}

impl Band {
    /// A fixed resonance at the given frequency and quality factor.
    #[inline]
    pub fn new(rate: f32, hz: f32, q: f32) -> Self {
        Self {
            filter: Svf::new(),
            coefficients: Coefficients::new(hz.min(0.45 * rate), 1.0 / q, rate),
        }
    }

    /// Empty the resonance when another path takes over completely.
    #[inline]
    pub fn reset(&mut self) {
        self.filter.reset();
    }

    /// Keep a share of the sound above the resonance for the
    /// edge of a brass note or the hiss at the rim of a pipe.
    #[inline]
    pub fn with_edge(&mut self, input: f32, amount: f32) -> f32 {
        let signal = self.filter.tick(input, self.coefficients);
        self.filter.flush();
        signal.band + amount * signal.high
    }

    /// Keep a peak and the air below it. The low pass response
    /// steepens the fall beyond the peak.
    #[inline]
    pub fn below(&mut self, input: f32) -> f32 {
        let signal = self.filter.tick(input, self.coefficients);
        self.filter.flush();
        signal.low
    }

    /// Let the filter come to rest when the reed has stopped moving.
    #[inline]
    pub fn tick(&mut self, input: f32) -> f32 {
        let signal = self.filter.tick(input, self.coefficients).band;
        self.filter.flush();
        signal
    }
}

/// A broad resonance whose centre follows the player. Keep the two
/// filter states while the embouchure interpolates the integrator gain.
#[derive(Debug, Clone, Copy)]
pub struct MovingBand {
    filter: Svf,
    rate: f32,
    centre: f32,
}

impl MovingBand {
    /// Set the resting frequency in Hz.
    #[inline]
    pub fn new(rate: f32, centre: f32) -> Self {
        Self {
            filter: Svf::new(),
            rate,
            centre,
        }
    }

    /// Convert a fractional change of centre frequency at gesture rate.
    #[inline]
    pub fn warp(&self, shift: f32) -> f32 {
        let hz = self.centre * (1.0 + shift);
        prewarp(hz.clamp(1.0, 0.44 * self.rate), self.rate)
    }

    /// Read the peak and a share of the sound above it at audio rate.
    #[inline]
    pub fn tick(&mut self, input: f32, warp: f32, damping: f32, edge: f32) -> f32 {
        let signal = self.filter.tick(input, Coefficients::from_gain(warp, damping));
        self.filter.flush();
        signal.band + edge * signal.high
    }
}
