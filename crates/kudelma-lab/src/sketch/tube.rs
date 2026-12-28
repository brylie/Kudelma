//! A tube in equal steps of travel, after McIntyre, Schumacher and Woodhouse
//! (1983), sections I and II A. They sample a symmetric reflection at a
//! fraction of the round trip. We move that clock with the pitch. Only the
//! sound leaving the tube needs interpolation, never the feedback.

use kudelma_dsp::{interpolate::catmull_rom, phase::Phasor};

#[cfg(test)]
mod tests;

/// Steps in one period of the closed cylinder, the largest grid.
/// Sound returns in half a period on that bore.
pub(super) const PERIOD: usize = 64;

/// Pressure travelling away from the mouth, in order of age.
pub(super) struct Wave {
    samples: [f32; 2 * PERIOD],
    next: usize,
}

impl Wave {
    /// Still air.
    pub fn new() -> Self {
        Self {
            samples: [0.0; 2 * PERIOD],
            next: 0,
        }
    }

    /// The sample sent `age` steps ago.
    #[inline]
    pub fn at(&self, age: usize) -> f32 {
        self.samples[self.next.wrapping_sub(age) & (self.samples.len() - 1)]
    }

    /// One more step of the outgoing wave.
    #[inline]
    pub fn push(&mut self, value: f32) {
        self.samples[self.next] = value;
        self.next = (self.next + 1) & (self.samples.len() - 1);
    }

    /// The open end spreads a pulse about its return time. The weights on
    /// the two sides are equal, so even a change in loss keeps the tuning.
    #[inline]
    pub fn reflected(&self, age: usize) -> f32 {
        let pair = |i| self.at(age - i) + self.at(age + i);
        (self.at(age) * 70.0 + pair(1) * 56.0 + pair(2) * 28.0 + pair(3) * 8.0 + pair(4)) / 256.0
    }

    /// A narrower reflection passes more of the higher harmonics. Both
    /// shapes use rows of Pascal's triangle, divided by the row sum.
    #[inline]
    pub fn narrow(&self, age: usize) -> f32 {
        let pair = |i| self.at(age - i) + self.at(age + i);
        (self.at(age) * 6.0 + pair(1) * 4.0 + pair(2)) / 16.0
    }
}

/// The tube and the last four samples sent to the listener.
pub(super) struct Tube<const CELLS: usize = PERIOD> {
    rate: f32,
    phase: Phasor,
    hz: f32,
    step: f64,
    cell: u32,
    wave: Wave,
    sound: [f32; 4],
}

impl<const CELLS: usize> Tube<CELLS> {
    /// An empty tube, heard at `rate` samples per second.
    pub fn new(rate: f32) -> Self {
        const { assert!(CELLS > 0 && CELLS <= PERIOD) }
        Self {
            rate,
            phase: Phasor::new(),
            hz: 0.0,
            step: 0.0,
            cell: 0,
            wave: Wave::new(),
            sound: [0.0; 4],
        }
    }

    /// The mouth returns the outgoing wave and the sound radiated in one
    /// step. The phasor caps the rate below half a cycle per audio sample.
    #[inline]
    pub fn tick(&mut self, hz: f32, mut mouth: impl FnMut(&Wave) -> (f32, f32)) -> f32 {
        // A held note can keep the same step for many thousands of samples.
        // Remember the previous cell so we only split the new phase once.
        if hz != self.hz {
            self.hz = hz;
            self.step = Phasor::step_for(hz, self.rate);
        }
        self.phase.advance(self.step);
        let now = self.phase.phase() * CELLS as f64;
        let cell = now as u32;
        let count = (cell + CELLS as u32 - self.cell) % CELLS as u32;
        self.cell = cell;
        for _ in 0..count {
            let (out, sound) = mouth(&self.wave);
            self.wave.push(kudelma_dsp::filter::flushed(out));
            let [_, b, c, d] = self.sound;
            self.sound = [b, c, d, sound];
        }
        let [a, b, c, d] = self.sound;
        catmull_rom(a, b, c, d, (now - f64::from(cell)) as f32)
    }
}
