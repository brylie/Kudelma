//! Short wooden and metal percussion. Each blow drives a bank of damped
//! modes with a finite contact pulse. See OpenStax, University Physics I,
//! §15.5 (2016), and the force model in [`crate::ring::Mallet`].
//!
//! See [how a high tone emerges as the bell fades](https://github.com/brylie/Kudelma/blob/main/docs/learn/how-struck-things-ring.md#a-rising-tone-in-a-fading-note).
//! The recorded strikes, individual fits and limits of the model are in
//! docs/research/2027-01-02-wood-and-metal.md.

use crate::filter::svf::{Coefficients, Svf};
use crate::noise::next_white;
use crate::ring::{Mallet, Ring};

/// Each agogô bell has a separate body. The two pairs of claves are
/// alternatives for the same player.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Voice {
    /// Larger bell of a joined pair.
    Low,
    /// Smaller bell of the same pair.
    High,
    /// Metal bell struck with a stick.
    Cowbell,
    /// Wooden pair with two strong neighbouring tones.
    Claves,
    /// The higher pair, with a single dominant tone.
    ClavesII,
    /// Hollow block with a slit.
    Woodblock,
}

/// Mode frequency in Hz at the usual tuning, signed response to the
/// blow and seconds to lose 60 dB. Opposite signs on nearby frequencies
/// let the body build up while the short impact dies away.
type Mode = (f32, f32, f32);
const MODES: usize = 8;

impl Voice {
    /// The tuning knob's reference. A pair moves together.
    #[inline]
    #[must_use]
    pub const fn tune(self) -> f32 {
        match self {
            Self::Low | Self::High => 1047.0,
            Self::Cowbell => 460.0,
            Self::Claves | Self::ClavesII => 2000.0,
            Self::Woodblock => 1390.0,
        }
    }

    /// The first mode carries the pitch. The remaining peaks follow
    /// individual VCSL takes, with shorter contacts at the top.
    fn modes(self) -> &'static [Mode; MODES] {
        match self {
            Self::Low => &[
                (1047.0, 0.23, 1.28),
                (2300.0, -0.11, 0.34),
                (2975.0, 0.17, 0.42),
                (3939.0, 0.09, 0.27),
                (4870.0, -0.14, 0.26),
                (5440.0, 0.21, 0.19),
                (6811.0, 0.35, 0.18),
                (10803.0, -0.58, 0.16),
            ],
            Self::High => &[
                (1486.0, 0.234, 0.85),
                (1512.0, -0.06, 0.15),
                (710.0, 0.068, 0.38),
                (4792.0, -0.27, 0.40),
                (5966.0, 0.19, 0.36),
                (6844.0, -0.31, 0.34),
                (7778.0, 0.30, 0.21),
                (11066.0, 0.65, 0.22),
            ],
            Self::Cowbell => &[
                (460.0, 0.38, 0.34),
                (481.0, -0.24, 0.27),
                (1285.0, 0.09, 0.26),
                (1435.0, 0.07, 0.24),
                (2324.0, -0.08, 0.18),
                (2872.0, 0.11, 0.21),
                (4880.0, -0.10, 0.09),
                (5860.0, 0.14, 0.15),
            ],
            Self::Claves => &[
                (2000.0, 0.24, 0.405),
                (1845.0, 0.27, 0.308),
                (2100.0, -0.15, 0.24),
                (2165.0, 0.12, 0.16),
                (2230.0, -0.10, 0.12),
                (3455.0, 0.12, 0.26),
                (4500.0, 0.25, 0.27),
                (5630.0, -0.14, 0.07),
            ],
            Self::ClavesII => &[
                (2352.0, 0.34, 0.35),
                (2240.0, -0.065, 0.24),
                (2508.0, 0.056, 0.23),
                (2012.0, -0.09, 0.11),
                (3710.0, -0.069, 0.25),
                (5660.0, 0.154, 0.18),
                (5850.0, 0.12, 0.09),
                (7330.0, -0.08, 0.08),
            ],
            Self::Woodblock => &[
                (1390.0, 0.32, 0.33),
                (1431.0, -0.29, 0.20),
                (1258.0, -0.12, 0.11),
                (1532.0, 0.12, 0.10),
                (2169.0, 0.08, 0.10),
                (3132.0, -0.16, 0.09),
                (3632.0, 0.10, 0.08),
                (1109.0, -0.09, 0.088),
            ],
        }
    }
}

/// Controls sampled at contact. All shares run from zero to one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Strike {
    /// The ringing body.
    pub voice: Voice,
    /// Control frequency in Hz, relative to [`Voice::tune`].
    pub hz: f32,
    /// Strength of the blow.
    pub velocity: f32,
    /// A harder beater stays in contact for less time.
    pub hardness: f32,
    /// Distance from the edge to the middle of the block.
    pub position: f32,
}

/// Broad resonances under the stick. A seeded burst
/// excites both bands. See Serra and Smith, Computer Music Journal
/// 14(4), 1990, on modelling the residual beside the tonal part.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Contact {
    seed: u32,
    samples: [f32; 2],
    step: f32,
    fraction: f32,
    filters: [Svf; 2],
    bands: [Coefficients; 2],
    gains: [f32; 2],
    attack: f32,
    fall: f32,
    keep: f32,
}

/// Stronger hits on the first pair and all hits on the second
/// favour a short woody knock over the sharp upper modes.
fn wood_touch(hit: Strike) -> f32 {
    match hit.voice {
        Voice::Claves => (3.0 * hit.velocity - 1.0).clamp(0.0, 1.0),
        Voice::ClavesII => 1.0,
        _ => 0.0,
    }
}

impl Contact {
    /// Silence without rewinding the random stream.
    fn new(seed: u32) -> Self {
        Self {
            seed,
            samples: [0.0; 2],
            step: 0.0,
            fraction: 0.0,
            filters: [Svf::new(); 2],
            bands: [Coefficients::from_gain(0.0, 1.0); 2],
            gains: [0.0; 2],
            attack: 0.0,
            fall: 0.0,
            keep: 0.0,
        }
    }

    /// The lower band gives the hollow knock. Harder contact adds
    /// more of the upper band. Keep the energy per hertz across rates.
    fn strike(&mut self, hit: Strike, bright: f32, mute: f32, rate: f32) {
        let wood = wood_touch(hit);
        let (low, high, weight, snap, time, attack) = match hit.voice {
            Voice::High => (0.71, 8.6, 0.012, 0.009, 0.28, 0.048),
            Voice::Cowbell if mute > 0.0 => (6.6, 15.0, 0.014 * mute, 0.018 * mute, 0.32, 0.064 * mute),
            Voice::Claves => (
                0.97,
                1.89 - 0.62 * wood,
                0.038,
                0.044 - 0.021 * wood,
                0.39,
                0.158 - 0.061 * wood,
            ),
            Voice::ClavesII => (0.925, 1.23, 0.035, 0.021, 0.36, 0.10),
            Voice::Woodblock => (0.78, 1.67, 0.051, 0.021 * (1.5 - hit.position), 0.108, 0.0),
            _ => {
                self.gains = [0.0; 2];
                return;
            }
        };
        // The lab can transpose far beyond the panel. Keep the stick
        // in its physical range even when the body plays a bass note.
        let tune = hit.voice.tune();
        let hz = hit.hz.clamp(0.5 * tune, 2.0 * tune);
        let band = |ratio: f32, damping| Coefficients::new((hz * ratio).min(0.4 * rate), damping, rate);
        self.bands = [band(low, 0.33 + 0.18 * wood), band(high, 0.75 + 0.3 * wood)];
        self.keep = crate::share::power(0.001, 1.0 / (time * rate));
        self.fall = crate::share::power(0.001, 1.0 / (0.034 * rate));
        // The same noise drives the stick at each host rate. Interpolate
        // between samples and advance at most twice per output frame.
        let source = 48000.0_f32.min(2.0 * rate);
        self.step = source / rate;
        self.fraction = 0.0;
        self.samples = [next_white(&mut self.seed), next_white(&mut self.seed)];
        let level = hit.velocity * (source / hz).sqrt();
        self.gains = [level * weight, level * snap * (0.2 + bright)];
        self.attack = level * attack * (0.6 + bright);
    }

    /// Run only while the contact is audible.
    #[inline]
    fn tick(&mut self) -> f32 {
        if self.gains[0] == 0.0 {
            return 0.0;
        }
        let [a, b] = self.samples;
        let noise = a + self.fraction * (b - a);
        self.fraction += self.step;
        for _ in 0..2 {
            if self.fraction < 1.0 {
                break;
            }
            self.samples = [self.samples[1], next_white(&mut self.seed)];
            self.fraction -= 1.0;
        }
        let stick = self.filters[1].tick(noise, self.bands[1]);
        let body = self.filters[0].tick(stick.low, self.bands[0]).band;
        let tap = stick.band;
        let sample = self.gains[0] * body + (self.gains[1] + self.attack) * tap;
        self.attack = if self.attack < 1e-8 {
            0.0
        } else {
            self.attack * self.fall
        };
        self.gains = self.gains.map(|gain| gain * self.keep);
        if self.gains[0] < 1e-8 {
            *self = Self::new(self.seed);
        }
        // Contact force saturates on a hard impact. Keep the ringing
        // modes entirely linear and leave headroom for their peaks.
        crate::echo::bend(sample, 0.26, 0.37)
    }
}

/// One body. Use a second one for a bell which can ring independently.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    ring: Ring<{ MODES + 4 }>,
    beater: Mallet,
    contact: Contact,
    rate: f32,
    damping: f32,
    rest: u8,
}

impl Body {
    /// An instrument at rest. The sample rate in Hz must be finite and positive.
    #[inline]
    #[must_use]
    pub fn new(rate: f32) -> Self {
        debug_assert!(rate.is_finite() && rate > 0.0);
        Self {
            ring: Ring::new(rate),
            beater: Mallet::new(),
            contact: Contact::new(1),
            rate,
            damping: crate::ring::LN_1000 / (0.66 * rate),
            rest: 0,
        }
    }

    /// Choose a nonzero seed for the stick contact without cutting the note.
    #[inline]
    pub fn reseed(&mut self, seed: u32) {
        debug_assert_ne!(seed, 0);
        self.contact.seed = seed;
    }

    /// Return to the initial state, including the default noise seed.
    #[inline]
    pub fn reset(&mut self) {
        *self = Self::new(self.rate);
    }

    /// End a stroke without restarting the stick noise on the next hit.
    #[inline]
    pub fn silence(&mut self) {
        let seed = self.contact.seed;
        self.reset();
        self.reseed(seed);
    }

    /// Carry the audible fraction of a stroke into a fresh envelope.
    /// The gain ranges from zero to one inclusive.
    #[inline]
    pub fn attenuate(&mut self, gain: f32) {
        debug_assert!((0.0..=1.0).contains(&gain));
        self.ring.attenuate(gain);
    }

    /// The frequency in Hz must be finite and positive. Velocity, hardness,
    /// position and mute each range from zero to one inclusive.
    /// Changes to the strike point and touch affect the incoming force
    /// alone. A new gain on the ringing motion would click.
    #[inline]
    pub fn strike(&mut self, hit: Strike, mute: f32) {
        debug_assert!(hit.hz.is_finite() && hit.hz > 0.0);
        debug_assert!(
            [hit.velocity, hit.hardness, hit.position, mute]
                .iter()
                .all(|v| (0.0..=1.0).contains(v))
        );
        let ratio = hit.hz / hit.voice.tune();
        let bright = 0.7 * hit.hardness + 0.3 * hit.velocity;
        let touch = (0.0001 + 0.00032 * (1.0 - bright).powi(2)) / ratio.sqrt();
        let contact = match hit.voice {
            Voice::Low => 0.0001 + 0.00017 * (1.0 - bright).powi(2),
            Voice::High => 0.0001 + 0.00007 * (1.0 - bright).powi(2),
            _ => touch,
        };
        let level = match hit.voice {
            Voice::Low | Voice::High => 0.72,
            Voice::Claves => 0.79,
            _ => 1.0,
        };
        self.contact.strike(hit, bright, mute, self.rate);
        self.beater.strike(contact, level * hit.velocity, self.rate);
        for (k, &(hz, level, seconds)) in hit.voice.modes().iter().enumerate() {
            let frequency = hz * ratio;
            if frequency >= 0.45 * self.rate.min(44100.0) {
                self.ring.silence(k);
                continue;
            }
            // A stopped bell leaves a short bright tap after the low note.
            let seconds = if hit.voice == Voice::Cowbell && k >= 2 {
                seconds + (0.46 - seconds) * mute
            } else if hit.voice == Voice::High && k == 0 {
                // In the softer takes the higher ring outlasts the main note.
                seconds - 0.29 * (1.0 - hit.velocity.powi(3))
            } else if k >= 5 {
                seconds * (1.0 - 0.54 * wood_touch(hit))
            } else {
                seconds
            };
            self.ring.set_exact(k, frequency, seconds, 1.0);
            let weight = match hit.voice {
                Voice::Cowbell if k < 2 => 1.0 - 0.69 * mute,
                Voice::Cowbell if k >= 6 => 1.0 + 0.82 * mute,
                Voice::Cowbell => 1.0 + 0.22 * mute,
                Voice::Claves | Voice::ClavesII if k >= 5 => {
                    (0.16 + 1.5 * hit.velocity.powi(3)) * (1.0 - 0.12 * wood_touch(hit))
                }
                Voice::Woodblock if k < 2 => 0.55 + 0.9 * hit.position,
                Voice::Woodblock => 1.9 - 1.8 * hit.position,
                _ => 1.0,
            };
            self.ring.take(k, level * weight);
        }
        self.swell(hit, ratio, mute);
    }

    /// Each pair initially cancels most of its own response. The
    /// shorter motion dies away first. The longer one then stands out
    /// over the other modes. These add to the bell already in motion.
    fn swell(&mut self, hit: Strike, ratio: f32, mute: f32) {
        let pairs = match hit.voice {
            Voice::High => {
                let soft = (1.0 - hit.velocity.powi(3)).max(0.0);
                [(3280.0, 0.139 * soft, 1.14, 0.105), (6860.0, -0.16 * soft, 0.58, 0.20)]
            }
            Voice::Cowbell => {
                let open = 1.0 - mute;
                [(2334.0, 0.064 * open, 0.52, 0.14), (4145.0, -0.078 * open, 0.47, 0.19)]
            }
            _ => {
                for k in MODES..MODES + 4 {
                    self.ring.silence(k);
                }
                return;
            }
        };
        for (i, (hz, amount, long, short)) in pairs.into_iter().enumerate() {
            let k = MODES + 2 * i;
            let frequency = hz * ratio;
            if frequency >= 0.45 * self.rate.min(44100.0) {
                self.ring.silence(k);
                self.ring.silence(k + 1);
                continue;
            }
            self.ring.set_exact(k, frequency, long, 1.0);
            self.ring.set_exact(k + 1, frequency, short, 1.0);
            self.ring.take(k, amount);
            self.ring.take(k + 1, -0.91 * amount);
        }
    }

    /// Next sample. Pressure from zero to one removes energy from a
    /// ringing cowbell. Pass zero for an open stroke.
    #[inline]
    pub fn tick(&mut self, mute: f32) -> f32 {
        debug_assert!((0.0..=1.0).contains(&mute));
        if self.rest == 0 {
            self.ring.rest();
        }
        self.rest = self.rest.wrapping_add(1);
        let (push, keep) = self.beater.tick();
        self.ring.tick(push, keep / (1.0 + self.damping * mute)) + self.contact.tick()
    }
}

#[cfg(test)]
mod tests;
