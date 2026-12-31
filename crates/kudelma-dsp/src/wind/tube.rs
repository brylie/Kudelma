//! A tube in equal steps of travel, after McIntyre, Schumacher and Woodhouse
//! (1983), sections I and II A. They sample a symmetric reflection at a
//! fraction of the round trip. We move that clock with the pitch. The round
//! trip always takes a whole number of steps. For upper notes, linear
//! interpolation fills in the shorter distances between taps.

use crate::{interpolate::catmull_rom, phase::Phasor};

#[cfg(test)]
mod tests;

/// Steps in one period of the closed cylinder, the largest grid.
/// Sound returns in half a period on that bore.
pub(super) const PERIOD: usize = 64;

/// Pressure travelling away from the mouth, in order of age.
#[derive(Debug, Clone, Copy)]
pub(super) struct Wave {
    samples: [f32; 2 * PERIOD],
    next: usize,
}

impl Wave {
    /// Still air.
    #[inline]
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

/// The tube and a short history of the sound at the outlet.
#[derive(Debug, Clone, Copy)]
pub(super) struct Tube<const CELLS: usize = PERIOD, const HISTORY: usize = 8> {
    rate: f32,
    phase: Phasor,
    hz: f32,
    step: f64,
    cell: u32,
    wave: Wave,
    // Four samples for interpolation and up to three more from
    // finishing a group of four. A spread jet needs another three.
    // Round up to a power of two for the ring index.
    sound: [f32; HISTORY],
    ahead: u32,
    stride: usize,
}

impl<const CELLS: usize, const HISTORY: usize> Tube<CELLS, HISTORY> {
    /// An empty tube, heard at `rate` samples per second.
    #[inline]
    pub fn new(rate: f32) -> Self {
        const { assert!((HISTORY == 8 || HISTORY == 16) && CELLS.is_multiple_of(HISTORY) && CELLS > 0 && CELLS <= PERIOD) }
        Self {
            rate,
            phase: Phasor::new(),
            hz: 0.0,
            step: 0.0,
            cell: 0,
            wave: Wave::new(),
            sound: [0.0; HISTORY],
            ahead: 0,
            stride: 1,
        }
    }

    /// Keep a full grid on the lowest notes. At higher pitches
    /// adjacent cells span less than a sample at 22 kHz. A pair
    /// or group of four can share the expensive mouth calculation.
    /// Hysteresis keeps a small pitch drift from changing the grid.
    #[inline(always)]
    pub fn sing(&mut self, hz: f32, mouth: impl FnMut(&Wave) -> (f32, f32)) -> f32 {
        self.through(hz, None, mouth)
    }

    /// Change the spacing between mouth calculations. Keep all
    /// the cells of the outgoing wave, also when the jet spreads.
    #[inline(always)]
    fn through(&mut self, hz: f32, radius: Option<f32>, mouth: impl FnMut(&Wave) -> (f32, f32)) -> f32 {
        if hz != self.hz {
            let steps = hz * CELLS as f32;
            self.stride = if steps >= 41_000.0 || (self.stride == 4 && steps > 39_000.0) {
                4
            } else if steps >= 22_800.0 || (self.stride >= 2 && steps > 21_400.0) {
                2
            } else {
                1
            };
        }
        self.sample(hz, self.stride, mouth, radius)
    }

    /// Count every step for the full grid test.
    #[cfg(test)]
    fn tick(&mut self, hz: f32, mouth: impl FnMut(&Wave) -> (f32, f32)) -> f32 {
        self.sample(hz, 1, mouth, None)
    }

    /// The mouth returns the outgoing wave and the sound radiated in one
    /// step. The phasor caps the rate below half a cycle per audio sample.
    /// Keep the stride as data. A separate copy of the mouth calculation
    /// for each stride costs more when many players share an audio block.
    #[inline(always)]
    fn sample(
        &mut self,
        hz: f32,
        stride: usize,
        mut mouth: impl FnMut(&Wave) -> (f32, f32),
        radius: Option<f32>,
    ) -> f32 {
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
        let mut write = self.cell + self.ahead;
        let end = self.cell + count;
        self.cell = cell;
        while write < end {
            // The nearest tap is further back than the skipped cells.
            // Read the wave as of the end of the group, then fill it in.
            let start = self.wave.next;
            self.wave.next = (start + stride - 1) & (self.wave.samples.len() - 1);
            let (out, sound) = mouth(&self.wave);
            let out = crate::filter::flushed(out);
            self.wave.next = start;
            let previous = self.wave.at(1);
            let heard = self.sound[write as usize & (HISTORY - 1)];
            for i in 1..stride {
                let part = i as f32 / stride as f32;
                self.wave
                    .push(crate::filter::flushed(previous + (out - previous) * part));
                self.sound[(write as usize + i) & (HISTORY - 1)] = heard + (sound - heard) * part;
            }
            write += stride as u32;
            self.wave.push(out);
            self.sound[write as usize & (HISTORY - 1)] = sound;
        }
        self.ahead = write - end;
        // Keep the delay to the ear the same through a change in stride.
        let at = |age: usize| self.sound[(cell as usize).wrapping_sub(age) & (HISTORY - 1)];
        let read = |i| {
            if let Some(r) = radius {
                (at(i + 1) + at(i + 2)) * (0.5 - r) + (at(i) + at(i + 3)) * r
            } else {
                at(i)
            }
        };
        catmull_rom(read(3), read(2), read(1), read(0), (now - f64::from(cell)) as f32)
    }
}

impl<const CELLS: usize> Tube<CELLS, 16> {
    /// Spread the sound across four successive arrivals at the edge.
    /// Each outer cell carries `outer` of the total. The weights sum
    /// to one and stay symmetric. Changing the width moves the upper
    /// harmonics without moving the centre in time or the reflection.
    #[inline(always)]
    pub fn sing_spread(&mut self, hz: f32, outer: f32, mouth: impl FnMut(&Wave) -> (f32, f32)) -> f32 {
        self.through(hz, Some(outer), mouth)
    }
}
