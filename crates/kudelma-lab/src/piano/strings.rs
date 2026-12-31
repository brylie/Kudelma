//! Stiff strings. See B. Bank, Physics-Based Sound Synthesis of the
//! Piano (2000), sections 2.2 and 3. Each normal mode obeys the free
//! oscillator equation between hammer blows. As in the DSP modal bank,
//! use two old positions. At A0 the angle is small enough to need f64.

use super::hammer::between;
use kudelma_dsp::exact;
use std::f64::consts::TAU;

/// Fade before Nyquist. Keep the hidden oscillator just below half
/// the rate, where the two stored positions still determine its phase.
const PASS: f64 = 0.46;
const EDGE: f64 = 0.49;

/// Neighbouring modes advance independently. A row is small enough for
/// the compiler to keep both positions in registers.
#[derive(Clone, Copy, Default)]
struct Row {
    now: [f64; 8],
    last: [f64; 8],
    a: [f64; 8],
    b: [f64; 8],
}

/// The two planes of motion of the bass wire, or a pair or trio of
/// strings in the middle and upper registers. Higher modes die first.
pub(super) struct Strings {
    rows: [Row; 16],
    modes: usize,
    steps: [f64; 128],
    felt: [[f64; 8]; 16],
    bend: f64,
    filtered: bool,
}

impl Strings {
    /// All the wires at rest.
    pub(super) fn new() -> Self {
        Self {
            rows: [Row::default(); 16],
            modes: 0,
            steps: [0.0; 128],
            felt: [[0.0; 8]; 16],
            bend: 1.0,
            filtered: false,
        }
    }

    /// The new hammer blow gives each mode its own initial motion.
    pub(super) fn clear(&mut self) {
        self.modes = 0;
        self.bend = 1.0;
        self.filtered = false;
    }

    /// Add a damped sine. A fall of one decibel is a factor 10^(-1/20).
    /// The first partial is tuned to the key before adding its neighbours.
    pub(super) fn excite(&mut self, step: f64, loss: f64, level: f64, phase: f64, felt: f64) {
        let i = self.modes % 8;
        let row = &mut self.rows[self.modes / 8];
        if i == 0 {
            row.now = [0.0; 8];
            row.last = [0.0; 8];
        }
        self.steps[self.modes] = step;
        let angle = TAU * step;
        let r = 1.0 + f64::from(exact::exp_m1((-loss * std::f64::consts::LN_10 / 20.0) as f32));
        row.a[i] = 2.0 * r * exact::cos(angle);
        row.b[i] = r * r;
        self.felt[self.modes / 8][i] = felt;
        row.now[i] = level * exact::sin(phase);
        row.last[i] = level / r * exact::sin(phase - angle);
        self.modes += 1;
    }

    /// A pitch wheel changes the angle between the two stored samples.
    /// Recover the quadrature component first, so that a bend keeps the
    /// displacement and the phase of each ringing mode.
    pub(super) fn bend(&mut self, ratio: f64) {
        if ratio == self.bend || ratio <= 0.0 || !ratio.is_finite() {
            return;
        }
        self.filtered = false;
        for k in 0..self.modes {
            let i = k % 8;
            let row = &mut self.rows[k / 8];
            let angle = TAU * self.steps[k];
            let r = row.b[i].sqrt();
            let (old_sin, old_cos) = exact::sin_cos((angle * self.bend).min(TAU * EDGE));
            let (sin, cos) = exact::sin_cos((angle * ratio).min(TAU * EDGE));
            // Mute the output only. The wire must keep decaying while
            // out of band so it can return on a downward bend.
            self.filtered |= self.steps[k] * ratio > PASS;
            let y = row.now[i];
            let other = (y * old_cos - r * row.last[i]) / old_sin;
            row.last[i] = (y * cos - other * sin) / r;
            row.a[i] = 2.0 * r * cos;
        }
        self.bend = ratio;
    }

    /// Felt takes energy from a mode in proportion to its motion
    /// under the damper. Scale both positions to leave its phase alone.
    #[inline]
    pub(super) fn damp(&mut self, loss: f32) {
        for (row, dampers) in self.rows[..self.modes.div_ceil(8)].iter_mut().zip(&self.felt) {
            for (i, &depth) in dampers.iter().enumerate() {
                let keep = 1.0 - depth * f64::from(loss);
                row.now[i] *= keep;
                row.last[i] *= keep;
            }
        }
    }

    /// Pack the surviving modes together as the high ones die. A slow
    /// string can be near zero in two successive samples. Scale the
    /// threshold by cycles per sample to protect it at a zero crossing.
    pub(super) fn rest(&mut self, level: f32) {
        // At low pitch the sum of two displacements at a crossing
        // is about 2 pi times the step times the amplitude. Retire
        // the mode only when its contribution is well below -140 dB.
        let threshold = 4.0e-8 / f64::from(level.max(1.0e-9));
        let mut next = 0;
        for k in 0..self.modes {
            let from = k / 8;
            let i = k % 8;
            let row = &self.rows[from];
            if row.now[i].abs() + row.last[i].abs() < threshold * (self.steps[k] * self.bend).min(EDGE) {
                continue;
            }
            if next != k {
                let to = next / 8;
                let j = next % 8;
                self.rows[to].now[j] = self.rows[from].now[i];
                self.rows[to].last[j] = self.rows[from].last[i];
                self.rows[to].a[j] = self.rows[from].a[i];
                self.rows[to].b[j] = self.rows[from].b[i];
                self.felt[to][j] = self.felt[from][i];
                self.steps[next] = self.steps[k];
            }
            next += 1;
        }
        self.modes = next;
        if !next.is_multiple_of(8) {
            let row = &mut self.rows[next / 8];
            row.now[next % 8..].fill(0.0);
            row.last[next % 8..].fill(0.0);
        }
    }

    /// How far the strings move the bridge in this sample. Sum in the
    /// same order at every block size, including a one-sample feedback path.
    #[inline]
    pub(super) fn tick(&mut self) -> f32 {
        if self.filtered {
            self.advance::<true>()
        } else {
            self.advance::<false>()
        }
    }

    /// Keep the extra gains out of the usual path. Only wide bends can
    /// bring the highest modes close to half the sample rate.
    #[inline]
    fn advance<const FILTERED: bool>(&mut self) -> f32 {
        let mut sum = [0.0; 8];
        for (index, row) in self.rows[..self.modes.div_ceil(8)].iter_mut().enumerate() {
            for (i, total) in sum.iter_mut().enumerate() {
                let x = row.now[i];
                row.now[i] = row.a[i] * x - row.b[i] * row.last[i];
                row.last[i] = x;
                *total += if FILTERED {
                    x * (1.0 - between(self.steps[8 * index + i] * self.bend, PASS, EDGE))
                } else {
                    x
                };
            }
        }
        sum.iter().sum::<f64>() as f32
    }
}
