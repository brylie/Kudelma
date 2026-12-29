//! Amplitudes of phase-locked air modes, after N. H. Fletcher (1999),
//! section 3, equations 3.5 to 3.7. For a short pipe a step per unit
//! of tube length is expensive. Follow just its strongest modes.

#[cfg(test)]
mod tests;

use kudelma_dsp::{
    filter::{
        flushed,
        svf::{Coefficients, Svf},
    },
    oscillator::sine,
    phase::Phasor,
};

/// Amplitude of one self-sustaining resonance.
#[derive(Default)]
pub(super) struct Mode(f32);

impl Mode {
    /// Positive drive above the loss starts a mode. Let the loss grow
    /// with the energy in that mode, so the square of the amplitude
    /// settles near the excess drive. A little flow starts it from rest.
    #[inline]
    pub fn tick(&mut self, speed: f32, drive: f32) -> f32 {
        if self.0 == 0.0 && drive <= 0.0 {
            return 0.0;
        }
        let change = (drive - self.0 * self.0) * self.0 + 0.0007 * drive.max(0.0);
        self.0 = flushed(self.0 + speed * change);
        self.0
    }
}

/// Two vibrations at a common phase. The bore also lets out a
/// little of the higher harmonics driven by the jet.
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
pub(super) struct Registers {
    rate: f32,
    phase: Phasor,
    first: Mode,
    second: Mode,
    speed: f32,
}

impl Registers {
    /// Two quiet modes a factor of two apart.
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
pub(super) struct Band {
    filter: Svf,
    coefficients: Coefficients,
}

impl Band {
    /// A fixed resonance at the given frequency and quality factor.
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

    /// Blend the main resonance with the lower frequencies.
    #[inline]
    pub fn with_base(&mut self, input: f32, amount: f32) -> f32 {
        let signal = self.filter.tick(input, self.coefficients);
        self.filter.flush();
        signal.band + amount * signal.low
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
