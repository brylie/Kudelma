//! The modeled strings use an ordinary audio rate even if a test host
//! requests telephony rates. The normal 32 kHz and up route is transparent.
use crate::keyboard::{Keyboard, N};

/// One section of a Butterworth low pass, with double precision state.
#[derive(Clone, Copy, Default)]
struct PolePair {
    b: f64,
    a1: f64,
    a2: f64,
    z1: f64,
    z2: f64,
}
impl PolePair {
    /// Bilinear transform of the left half-plane pole pair of angle theta.
    fn new(index: usize, factor: usize) -> Self {
        use std::f64::consts::PI;
        let w = (PI * 0.36 / (factor as f64)).tan();
        let damp = 2. * (PI * (2 * index + 1) as f64 / 24.).sin();
        let norm = 1. / (1. + damp * w + w * w);
        Self {
            b: w * w * norm,
            a1: 2. * (w * w - 1.) * norm,
            a2: (1. - damp * w + w * w) * norm,
            z1: 0.,
            z2: 0.,
        }
    }
    /// Transposed direct form II. Remove inaudible residuals.
    fn tick(&mut self, x: f64) -> f64 {
        let d = x * self.b;
        let y = d + self.z1;
        self.z1 = 2. * d - self.a1 * y + self.z2;
        self.z2 = d - self.a2 * y;
        if self.z1.abs() + self.z2.abs() < 1e-22 {
            self.z1 = 0.;
            self.z2 = 0.;
        }
        y
    }
}

/// A short, fixed downsampler only needed below normal playback rates.
pub(crate) struct Output {
    pub(crate) factor: usize,
    channels: [[PolePair; 6]; 2],
    planar: [[f32; N]; 2],
}
impl Output {
    /// Choose an integer number of string samples per host sample.
    pub(crate) fn new(rate: f32) -> Self {
        let factor = (32000. / rate).ceil().clamp(1., 32.) as usize;
        let channel = std::array::from_fn(|i| PolePair::new(i, factor));
        Self {
            factor,
            channels: [channel; 2],
            planar: [[0.; N]; 2],
        }
    }
    /// Erase the previous piano's filter tails.
    pub(crate) fn clear(&mut self) {
        for section in self.channels.as_flattened_mut() {
            section.z1 = 0.;
            section.z2 = 0.;
        }
    }
    /// Reject out-of-band energy before taking the last sample of each group.
    pub(crate) fn run<'a>(&'a mut self, board: &'a mut Keyboard, count: usize) -> &'a [f32] {
        if self.factor == 1 {
            return board.run(count);
        }
        let mut at = 0;
        let end = count.min(N);
        while at < end {
            let frames = (end - at).min(N / self.factor);
            let samples = board.run(frames * self.factor);
            for (ch, filter) in self.channels.iter_mut().enumerate() {
                for i in 0..frames * self.factor {
                    let mut y = f64::from(samples[ch * N + i]);
                    for p in &mut *filter {
                        y = p.tick(y)
                    }
                    if (i + 1).is_multiple_of(self.factor) {
                        self.planar[ch][at + i / self.factor] = y.clamp(-0.96, 0.96) as f32;
                    }
                }
            }
            at += frames;
        }
        self.planar.as_flattened()
    }
}
