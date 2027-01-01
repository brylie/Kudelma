//! The parts of a drum that have no single pitch. The snare wires follow
//! the skin. The upper bands of a bass drum follow the mallet. Each takes
//! its noise from the voice that owns it.
//!
//! The two-stage return, the filter settings and the way tension limits
//! the throw are our own fit to VCSL Snare Drum, Modern 1, HitSN v3, v6
//! and v9, rr1 (CC0, 2026). See the tables in the parent module.
//! The state variable filter is the existing one from A. Simper (2013).

use super::{Instrument, Wires};
use crate::filter::{flushed, svf};
use crate::noise::next_white;
use crate::ring::{LN_1000, wakes};
use crate::share::{at_rate, per_sample};
use core::f32::consts::SQRT_2;

/// Snares that rattle on a skin: noise that follows how far the skin throws
/// them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Rattle {
    /// The throw, followed twice, so the wires land late.
    thrown: f32,
    falling: f32,
    pub(super) landing: f32,
    rises: f32,
    lands: f32,
    sinks: f32,
    /// Two filters on each side keep the noise between 1 and 5 kHz or so: the
    /// wires are too light to make much sound below that.
    low: [f32; 2],
    high: [f32; 2],
    low_share: f32,
    high_share: f32,
    /// The steep descent above the rattle in VCSL Modern 1.
    top: svf::Coefficients,
    cut: svf::Svf,
    /// White noise has its strength spread up to half the sample rate, so it
    /// gets taller with the rate to be as strong in each octave.
    size: f32,
}

impl Rattle {
    /// How quickly the number of moving wires approaches its limit.
    const SATURATION: f32 = 7.0;

    /// Wires at rest.
    pub(super) fn new(rate: f32) -> Self {
        Self {
            thrown: 0.0,
            falling: 0.0,
            landing: 0.0,
            rises: per_sample(0.002, rate),
            lands: per_sample(0.005, rate),
            sinks: per_sample(0.041, rate),
            low: [0.0; 2],
            high: [0.0; 2],
            low_share: at_rate(0.11, rate),
            high_share: at_rate(0.5, rate),
            top: svf::Coefficients::new(9_000.0_f32.min(0.4 * rate), SQRT_2, rate),
            cut: svf::Svf::new(),
            size: (rate / 48_000.0).sqrt(),
        }
    }

    /// Keep the noise filters running and lower the motion that drives them.
    pub(super) fn attenuate(&mut self, gain: f32) {
        // The audible drive is x / (1 + k x). Invert that curve after
        // applying the fade so opening the envelope cannot lift the rattle.
        let fade = |x: f32| gain * x / (1.0 + Self::SATURATION * (1.0 - gain) * x);
        self.thrown = fade(self.thrown);
        self.falling = fade(self.falling);
        self.landing = fade(self.landing);
    }

    /// Stills the wires. Their noise goes on from where it is.
    pub(super) fn rest(&mut self) {
        self.thrown = 0.0;
        self.falling = 0.0;
        self.landing = 0.0;
        self.cut.reset();
        self.low = [0.0; 2];
        self.high = [0.0; 2];
    }

    /// What the wires add while the skin is at `skin`.
    #[inline]
    pub(super) fn tick(&mut self, skin: f32, wires: &Wires, [snares, tension, damp]: [f32; 3], seed: &mut u32) -> f32 {
        // Tighter wires need more to leave the skin, and come back sooner. A
        // hand that holds the drum stops them too.
        let from = wires.from * (0.25 + 1.55 * tension * tension);
        let over = (skin.abs() - from).max(0.0);
        let share = if over > self.thrown {
            self.rises
        } else {
            self.sinks * (0.6 + 2.5 * tension * tension) * (1.0 + 4.0 * damp)
        };
        self.thrown = flushed(self.thrown + share * (over - self.thrown));
        self.falling = flushed(self.falling + self.lands * (self.thrown - self.falling));
        self.landing = flushed(self.landing + self.lands * (self.falling - self.landing));
        if self.landing < 1e-6 {
            // Too little to hear, and never so small that it slows the processor.
            return 0.0;
        }
        let hiss = next_white(seed) * self.size;
        self.high[0] += self.high_share * (hiss - self.high[0]);
        self.high[1] += self.high_share * (self.high[0] - self.high[1]);
        self.low[0] += self.low_share * (self.high[1] - self.low[0]);
        let cut = self.high[1] - self.low[0];
        self.low[1] += self.low_share * (cut - self.low[1]);
        let noise = self.cut.tick(cut - self.low[1], self.top).low;
        // Once the whole set is moving, a stronger blow throws the wires
        // farther but brings fewer new wires into play.
        noise * self.landing * wires.level * snares / (1.0 + Self::SATURATION * self.landing)
    }
}

/// A band of many close modes. Its width grows with its middle frequency.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Band {
    hz: f32,
    filter: svf::Coefficients,
    stages: [svf::Svf; 3],
    /// Compensation for the width of the band at this sample rate.
    gain: f32,
    /// The push this band takes, how much is left and how much it keeps per sample.
    takes: f32,
    level: f32,
    keeps: f32,
}

impl Band {
    /// An untuned band at rest.
    fn new() -> Self {
        Self {
            hz: 0.0,
            filter: svf::Coefficients::from_gain(0.0, 1.0),
            stages: [svf::Svf::new(); 3],
            gain: 0.0,
            takes: 0.0,
            level: 0.0,
            keeps: 0.0,
        }
    }

    /// The two band passes reject low tones. A low pass above them keeps
    /// the slower bands from filling in the faster decay at the top.
    #[inline]
    fn tick(&mut self, push: f32, keep: f32, seed: &mut u32) -> f32 {
        self.level = flushed((self.level * self.keeps + self.takes * push) * keep);
        if self.level < 1e-7 || self.gain == 0.0 {
            self.level = 0.0;
            return 0.0;
        }
        let one = self.stages[0].tick(next_white(seed) * self.gain, self.filter).band;
        let two = self.stages[1].tick(one, self.filter).band;
        self.stages[2].tick(two, self.filter).low * self.level
    }
}

/// Centre in Hz, relative level and seconds to fall by 60 dB. Our own fit
/// to the octave bands of VCSL Bass Drum 2, ff, mf1 and mp1 (CC0, 2026).
const BANDS: [[f32; 3]; 4] = [
    [350.0, 0.39, 1.65],
    [700.0, 0.17, 0.80],
    [1400.0, 0.063, 0.51],
    [2800.0, 0.025, 0.25],
];

/// The part of a bass drum above the low modes that keeps ringing after the blow.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Wash {
    bands: [Band; BANDS.len()],
}

impl Wash {
    /// A wash at rest.
    pub(super) fn new() -> Self {
        Self {
            bands: [Band::new(); BANDS.len()],
        }
    }

    /// The filters colour unit noise. Only their output levels store the hit.
    pub(super) fn attenuate(&mut self, gain: f32) {
        for band in &mut self.bands {
            band.level *= gain;
        }
    }

    /// Small disordered vibrations under the hand, stick or mallet.
    /// The lower band gives a little spread to the clear tones. Higher
    /// bands lose energy faster. Times and weights are estimates from
    /// isolated strokes, see the kit measurements in the drum spec.
    pub(super) fn contact(&mut self, drum: Instrument, rate: f32, hardness: f32, bright: f32) {
        let (base, seconds, levels) = match drum {
            Instrument::Tom => (260.0, 0.63, [0.26, 0.17, 0.067, 0.028]),
            Instrument::Timpani => (370.0, 1.15, [0.44, 0.32, 0.21, 0.084]),
            Instrument::FrameDrum => (270.0, 0.78, [0.45, 0.29, 0.16, 0.095]),
            Instrument::HandDrum => (360.0, 0.58, [0.38, 0.21, 0.086, 0.068]),
            Instrument::Macho | Instrument::Hembra => (430.0, 0.43, [0.47, 0.24, 0.13, 0.086]),
            Instrument::Dayan => (630.0, 0.31, [0.32, 0.26, 0.19, 0.105]),
            Instrument::Bayan => (220.0, 0.46, [0.28, 0.15, 0.085, 0.045]),
            _ => return,
        };
        let reach = 0.3 + hardness * bright;
        for ((band, level), (hz, time)) in self.bands.iter_mut().zip(levels).zip([
            (base, seconds),
            (850.0, 0.46 * seconds),
            (2450.0, 0.25 * seconds),
            (6400.0, 0.12 * seconds),
        ]) {
            if hz >= rate * 0.45 {
                *band = Band::new();
                continue;
            }
            // The hand drum's level drives the cello in A drum draws the bow.
            // Prewarp with the same tangent on every target.
            let (sin, cos) = crate::exact::sin_cos(f64::from(core::f32::consts::PI * hz / rate));
            band.filter = svf::Coefficients::from_gain((sin / cos) as f32, 1.0);
            band.gain = (rate / hz).sqrt();
            band.keeps = crate::exact::exp(-LN_1000 / (time * rate));
            band.takes = level * bright * if hz > 1000.0 { reach * reach } else { reach };
        }
    }

    /// The bass drum and the instruments with contact noise use this bank.
    #[inline]
    pub(super) fn active(&self) -> bool {
        self.bands[0].gain != 0.0
    }

    /// The skin's pitch and ring time relative to the measured drum.
    pub(super) fn tune(&mut self, rate: f32, higher: f32, longer: f32) {
        for (band, [centre, _, seconds]) in self.bands.iter_mut().zip(BANDS) {
            let hz = centre * higher;
            if hz >= 0.45 * rate {
                *band = Band::new();
                continue;
            }
            band.hz = hz;
            band.filter = svf::Coefficients::new(hz, 1.0, rate);
            // The share of white noise power in an octave grows as Hz / rate.
            band.gain = (rate / hz).sqrt();
            band.keeps = (-LN_1000 / (seconds * longer * rate)).exp();
        }
    }

    /// As for the drawn modes, the mallet's width and place set the push.
    pub(super) fn strike(&mut self, touch: f32, r: f32, bright: f32, muffled: f32) {
        for (band, [centre, level, _]) in self.bands.iter_mut().zip(BANDS) {
            let contact = touch * (1.0 - 0.66 * muffled);
            let harder = 1.0 + muffled * (1.0 + centre / 300.0);
            band.takes = 0.3 * (1.0 + r) * level * wakes(band.hz, contact) * bright * harder;
        }
    }

    /// A roll takes energy from what rings with the same touch as the low modes.
    #[inline]
    pub(super) fn tick(&mut self, push: f32, keep: f32, seed: &mut u32) -> f32 {
        self.bands.iter_mut().map(|band| band.tick(push, keep, seed)).sum()
    }
}
