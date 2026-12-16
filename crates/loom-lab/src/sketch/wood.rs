//! The wooden body of a bowed string, as a tone filter.
//!
//! The wave on the string is taken from its loop and goes through one filter
//! after another: peaks, a dip, and a cut at each end. A formant filter after
//! the loop of a bowed string is in US patent 5,157,218 (Yamaha, filed in 1990
//! and expired), whose text says it stands for the instrument's body. The
//! sections are the peaking and cut filters of R. Bristow-Johnson's "Audio EQ
//! Cookbook", from the bilinear transform of second-order analogue filters.
//!
//! A body worked out as vibration modes that the string's force drives is left
//! out on purpose (ADR-0087): `docs/research/2026-12-15-plucked-strings.md`
//! says which patent that is about.

use loom_dsp::filter::flushed;
use std::f32::consts::{FRAC_1_SQRT_2, TAU};

/// How many sections the body has.
const PARTS: usize = 8;

/// One section.
#[derive(Clone, Copy)]
enum Part {
    /// A peak, or a dip if its level is below 0: hertz, decibels, and Q.
    Peak(f32, f32, f32),
    /// Nothing below this, in hertz.
    LowCut(f32),
    /// Nothing above this, in hertz.
    HighCut(f32),
}

/// A viola's body. The frequencies are read by eye from a plot of one viola's
/// bridge (E. Maestre, G. P. Scavone, and J. O. Smith, 2013). The levels, the
/// widths, and the cuts are our own round numbers.
const VIOLA: [Part; PARTS] = [
    Part::LowCut(130.0),
    Part::Peak(245.0, 8.0, 4.0),
    Part::Peak(360.0, 6.0, 6.0),
    Part::Peak(450.0, 8.0, 6.0),
    Part::Peak(585.0, -8.0, 4.0),
    Part::Peak(780.0, 5.0, 5.0),
    Part::Peak(2100.0, 6.0, 1.0),
    Part::HighCut(5000.0),
];

impl Part {
    /// The section's filter at `rate`: three numbers for what comes in, and two
    /// for what went out.
    fn at(self, rate: f32) -> [f32; 5] {
        let (hz, q) = match self {
            Self::Peak(hz, _, q) => (hz, q),
            Self::LowCut(hz) | Self::HighCut(hz) => (hz, FRAC_1_SQRT_2),
        };
        let (sin, cos) = (TAU * hz / rate).sin_cos();
        let alpha = sin / (2.0 * q);
        let (forward, a0, a2) = match self {
            Self::Peak(_, db, _) => {
                let a = 10.0f32.powf(db / 40.0);
                (
                    [1.0 + alpha * a, -2.0 * cos, 1.0 - alpha * a],
                    1.0 + alpha / a,
                    1.0 - alpha / a,
                )
            }
            Self::LowCut(_) => {
                let b = 0.5 * (1.0 + cos);
                ([b, -2.0 * b, b], 1.0 + alpha, 1.0 - alpha)
            }
            Self::HighCut(_) => {
                let b = 0.5 * (1.0 - cos);
                ([b, 2.0 * b, b], 1.0 + alpha, 1.0 - alpha)
            }
        };
        let [b0, b1, b2] = forward;
        [b0, b1, b2, -2.0 * cos, a2].map(|x| x / a0)
    }
}

/// How much louder a wave at `hz` comes out of [`Wood::mixed`] at `share`, worked
/// out well below half of any sample rate.
pub(super) fn answer(hz: f32, share: f32) -> f32 {
    let (mut re, mut im) = (1.0f32, 0.0f32);
    for part in VIOLA {
        let [b0, b1, b2, a1, a2] = part.at(96_000.0);
        let (sin, cos) = (TAU * hz / 96_000.0).sin_cos();
        let (sin2, cos2) = (2.0 * TAU * hz / 96_000.0).sin_cos();
        let (nr, ni) = (b0 + b1 * cos + b2 * cos2, -b1 * sin - b2 * sin2);
        let (dr, di) = (1.0 + a1 * cos + a2 * cos2, -a1 * sin - a2 * sin2);
        let d = dr * dr + di * di;
        let (hr, hi) = ((nr * dr + ni * di) / d, (ni * dr - nr * di) / d);
        (re, im) = (re * hr - im * hi, re * hi + im * hr);
    }
    (1.0 - share + share * re).hypot(share * im)
}

/// A wooden body.
///
/// Each section hands its sound to the next one sample later, so no section
/// waits for another and the processor works them all out at once. The wave
/// comes out seven samples late for it, and the wave without the body is kept
/// as long, so that the two can be mixed.
pub(super) struct Wood {
    /// The five numbers of every section, by number.
    set: [[f32; PARTS]; 5],
    /// What each section holds, in the transposed direct form II.
    held: [[f32; PARTS]; 2],
    /// What each section gave last.
    out: [f32; PARTS],
    /// The last samples of the wave without the body.
    plain: [f32; PARTS],
}

impl Wood {
    /// A silent body.
    pub(super) fn new(rate: f32) -> Self {
        let parts = VIOLA.map(|part| part.at(rate));
        Self {
            set: std::array::from_fn(|n| parts.map(|part| part[n])),
            held: [[0.0; PARTS]; 2],
            out: [0.0; PARTS],
            plain: [0.0; PARTS],
        }
    }

    /// The next sample of `wave`, with `share` of it through the body.
    #[inline]
    pub(super) fn mixed(&mut self, wave: f32, share: f32) -> f32 {
        let (plain, body) = self.tick(wave);
        plain + share * (body - plain)
    }

    /// The next sample of `wave`: as it is, and as the body colours it.
    #[inline]
    pub(super) fn tick(&mut self, wave: f32) -> (f32, f32) {
        let after = |first: f32, all: [f32; PARTS]| -> [f32; PARTS] {
            let mut next = [first; PARTS];
            next[1..].copy_from_slice(&all[..PARTS - 1]);
            next
        };
        let wave = flushed(wave);
        let input = after(wave, self.out);
        self.plain = after(wave, self.plain);
        let [b0, b1, b2, a1, a2] = &self.set;
        let [first, second] = &mut self.held;
        for k in 0..PARTS {
            let out = b0[k] * input[k] + first[k];
            first[k] = flushed(b1[k] * input[k] - a1[k] * out + second[k]);
            second[k] = flushed(b2[k] * input[k] - a2[k] * out);
            self.out[k] = out;
        }
        (self.plain[PARTS - 1], self.out[PARTS - 1])
    }
}

#[cfg(test)]
mod tests;
