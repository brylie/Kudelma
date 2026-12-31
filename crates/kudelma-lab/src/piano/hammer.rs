//! A felt hammer and the strings under it. A. Askenfelt and E. Jansson
//! (1990), From touch to string vibration, figs. 6 to 8. B. Bank
//! (2000), Physics-Based Sound Synthesis of the Piano, §§2.1 to 2.4.
//! The voicing curves are our fit to groups of notes from the VCSL
//! grand and upright pianos (CC0). No recorded wave is used.

use super::{Kind, strings::Strings};
use kudelma_dsp::{exact, noise::next_white, ring::heard};
use std::f64::consts::PI;

/// Logarithmic key number, with middle C at 60.
pub(super) fn key(hz: f64) -> f64 {
    69.0 + 12.0 * exact::log2(hz / 440.0)
}

/// Read an anchor at A0 and every six semitones above it.
fn scale(note: f64, anchors: &[f64; 16]) -> f64 {
    let at = ((note - 21.0) / 6.0).clamp(0.0, 15.0);
    let i = (at as usize).min(14);
    anchors[i] + (anchors[i + 1] - anchors[i]) * (at - i as f64)
}

/// The stiffness B falls as the wound strings get thinner. In the treble
/// the speaking length shrinks. See Galembo and Askenfelt (1994), table 1.
pub(super) fn stiffness(kind: Kind, note: f64) -> f64 {
    let curve = match kind {
        Kind::Grand => [
            170.,
            96.,
            88.,
            104.,
            106.,
            112.,
            145.,
            216.,
            402.,
            758.,
            1690.,
            3180.,
            5620.,
            8700.,
            14900.,
            21100.,
        ],
        Kind::Upright => [
            325.,
            217.,
            147.,
            158.,
            159.,
            176.,
            268.,
            403.,
            674.,
            1110.,
            1820.,
            3220.,
            5640.,
            8820.,
            14900.,
            21100.,
        ],
    };
    scale(note, &curve) * 1.0e-6
}

/// The lowest mode has exactly the requested frequency. The higher ones
/// run sharp by the dispersion of a stiff wire (Bank, eq. 2.3).
pub(super) fn partial(hz: f64, b: f64, n: f64) -> f64 {
    hz * n * ((1.0 + b * n * n) / (1.0 + b)).sqrt()
}

/// An interval in octaves, computed only at a strike.
fn ratio(octaves: f64) -> f64 {
    f64::from(exact::exp2_wide(octaves))
}

/// A rounded transition from 0 to 1.
pub(super) fn between(value: f64, from: f64, to: f64) -> f64 {
    let x = ((value - from) / (to - from)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Felt contact in milliseconds at the reference speed and hardness.
const CONTACT_MS: [f64; 16] = [
    4.0,
    3.8,
    3.5,
    3.2,
    2.95,
    2.65,
    2.38,
    2.1,
    1.84,
    1.61,
    1.4,
    1.23,
    1.05,
    0.90,
    0.76,
    0.64,
];

/// Loss in dB per second when the wires first move together.
const PROMPT_DB: [f64; 16] = [
    9.,
    8.,
    9.,
    11.,
    13.,
    16.,
    21.,
    24.,
    30.,
    36.,
    42.,
    53.,
    86.,
    123.,
    151.,
    178.,
];

/// Loss in dB per second for their slower, opposing motion.
const AFTERSOUND_DB: [f64; 16] = [
    2.,
    2.,
    2.3,
    2.5,
    2.85,
    3.3,
    3.9,
    4.15,
    5.,
    6.,
    8.,
    10.,
    13.,
    15.,
    17.,
    18.,
];

/// The strike and the part of the frame that belongs to this note.
pub(super) struct Hammer {
    pub(super) kind: Kind,
    pub(super) hz: f64,
    pub(super) key: f64,
    pub(super) contact: f64,
    point: f64,
    loss: f64,
    sing: f64,
    colour: f64,
    soft: f64,
    pub(super) energy: f64,
}

impl Hammer {
    /// With force proportional to compression to power p, energy at
    /// maximum compression is proportional to compression to power p+1.
    /// Hence contact time scales as speed to power (1-p)/(1+p).
    /// Use p = 2.5. A soft pedal shifts the action onto less worn felt.
    pub(super) fn new(kind: Kind, hz: f64, speed: f64, hardness: f64, soft: f64) -> Self {
        let note = key(hz);
        let speed = speed.clamp(0.0, 1.0);
        let pace = (0.25 + 0.75 * speed) / 0.73;
        let colour =
            (speed - 0.64) * (1.45 + 0.41 * (1.0 - between(speed, 0.48, 0.70))) + (hardness - 0.5) * 1.4 - soft * 0.58;
        let contact = scale(note, &CONTACT_MS)
            * 0.001
            * ratio(-3.0 / 7.0 * exact::log2(pace) - (hardness - 0.5) * 0.54 + soft * 0.23);
        let point = 0.122 + 0.004 * exact::sin(note * 0.59) - 0.068 * between(note, 66.0, 108.0);
        let loss = scale(note, &PROMPT_DB);
        let sing = scale(note, &AFTERSOUND_DB);
        let energy = speed * (0.32 + 0.68 * speed) * (1.0 - 0.18 * soft);
        let (loss, sing, point) = match kind {
            Kind::Grand => (loss, sing, point),
            Kind::Upright => (loss * 1.12, sing * 1.14, point + 0.002),
        };
        Self {
            kind,
            hz,
            key: note,
            contact,
            point,
            loss,
            sing,
            colour,
            soft,
            energy,
        }
    }

    /// The part of the scale with strong interactions within each
    /// unison. The bass and the short treble strings behave differently.
    fn middle(&self) -> f64 {
        between(self.key, 36.0, 52.0) * (1.0 - between(self.key, 73.0, 85.0))
    }

    /// The standing wave at the strike point gives the gaps around every
    /// eighth mode. Project a rounded force pulse onto the string, with
    /// a wider spectrum from the short, stiff part of a hard blow.
    fn drive(&self, n: f64, hz: f64) -> f64 {
        let x = PI * n * self.point;
        let contact = self.contact * hz;
        let hard = 1.0 / (1.0 + (contact / (7.2 * ratio(self.colour * 0.74))).powi(4)).sqrt();
        let felt = 1.0 / (1.0 + (contact / (3.85 * ratio(self.colour * 0.74))).powi(2)).sqrt();
        let wound = 1.0 - between(self.key, 34.0, 68.0);
        let treble = ((self.key - 60.0) * 0.057).max(0.0);
        let slope =
            0.22 + 0.37 * wound - treble - 0.77 * between(self.key, 70.0, 88.0) + (0.30 - 0.12 * wound) * self.colour;
        // The reflected pulse and the width of the contact fill the
        // bottom of the notch. The wound bass strings radiate a stronger
        // high band than a thin string on a single smooth bridge.
        let place = exact::sin(x);
        let floor = 0.20 * between(n, 2.0, 10.0);
        let force = (place * place + floor * floor).sqrt().copysign(place);
        let shelf = (1.0 + (hz / 240.0).powi(2)) / (1.0 + (hz / 3750.0).powi(2));
        let tilt = (0.28 + 0.67 * wound - 0.14 * between(self.key, 31.0, 42.0) * (1.0 - between(self.key, 46.0, 58.0)))
            * (0.84 + 0.16 * between(self.colour, -0.75, -0.04));
        // The compressed crown of the hammer wakes a second, brighter
        // group of modes. It has little effect at a very soft touch.
        let compression = between(self.colour, -0.81, 0.05);
        let projection = (0.65 + 1.01 * between(self.key, 48.0, 74.0)) * (1.0 - 0.49 * between(self.key, 82.0, 103.0));
        let bright = between(hz, 710.0, 3600.0) * (0.48 + 0.68 * compression) * projection;
        let roll = ratio(slope * exact::log2(n) + 0.5 * tilt * exact::log2(shelf) + bright);
        // The bridge does not carry all the orders equally. In the
        // bass the fourth is weak. Across middle C the third, then
        // the second, fall back towards the fundamental.
        let balance = match n as u32 {
            1 => 1.0 + 0.20 * between(self.key, 48.0, 61.0),
            2 => {
                1.0 - 0.21 * between(self.key, 64.0, 74.0)
                    - 0.19 * between(self.key, 36.0, 47.0) * (1.0 - between(self.key, 48.0, 55.0))
            }
            3 => 1.0 - 0.36 * between(self.key, 46.0, 55.0) * (1.0 - between(self.key, 63.0, 69.0)),
            4 => {
                0.63 + 0.54 * between(self.key, 43.0, 65.0) - 0.70 * between(self.key, 69.0, 76.0)
                    + 0.53 * between(self.key, 78.0, 91.0)
            }
            7 => 1.66,
            _ => 1.0,
        };
        // In the middle register the first two modes speak before the
        // upper ones. A strong third or fourth at the very start makes
        // a blow sound like a pluck.
        let mid = between(self.key, 34.0, 46.0) * (1.0 - between(self.key, 74.0, 85.0));
        let shift = between(self.key, 47.0, 64.0);
        let felt_band = match n as u32 {
            1 => 1.0 + 0.48 * (1.0 - between(self.key, 49.0, 60.0)),
            2 => 1.0 + 0.16 * between(self.key, 51.0, 61.0) - 0.51 * between(self.key, 69.0, 77.0),
            3 => 0.71 - 0.12 * shift,
            4..=6 => 0.77 - 0.37 * shift,
            _ => 0.85,
        };
        let upper = 0.28 * between(hz, 2000.0, 4100.0) + 1.18 * between(hz, 3650.0, 5500.0);
        let shoulder = |centre: f64, width: f64| 1.0 / (1.0 + ((hz - centre) / width).powi(2));
        let crown = 0.09 * shoulder(1150.0, 135.0) + 0.52 * shoulder(2340.0, 327.0) - 0.23 * shoulder(537.0, 78.0);
        // A broad, soft contact averages out more of the short waves.
        let cut = match self.kind {
            Kind::Grand => {
                let light = 1.0 - between(self.colour, -0.75, -0.02);
                let width = 0.52 + 1.41 * light + 0.66 * (1.0 - between(self.key, 49.0, 60.0));
                width * between(hz, 995.0, 3470.0)
            }
            Kind::Upright => 0.0,
        };
        let edge = ratio(mid * ((upper + crown) * (1.0 - 0.41 * between(self.colour, 0.22, 0.66)) - cut));
        force / x * felt * hard * roll * balance * (1.0 + (felt_band - 1.0) * mid) * edge
    }

    /// Project the strike through the bridge before the strings ring.
    /// The board radiates little below its first bending modes. Local
    /// rises and dips give neighbours on the keyboard different colours.
    fn radiation(&self, hz: f64) -> f64 {
        let base = if self.kind == Kind::Grand { 68.0 } else { 82.0 };
        let low = 1.0 / (1.0 + (base / hz).powi(9)).sqrt();
        let high = 1.0 / (1.0 + (hz / 250.0).powi(2)).sqrt();
        let rise = |centre: f64, width: f64| 1.0 / (1.0 + ((hz - centre) / width).powi(2));
        let bridge = match self.kind {
            Kind::Grand => {
                1.0 + 0.96 * rise(100.0, 19.0) + 0.21 * rise(192.0, 24.0) - 0.18 * rise(151.0, 17.0)
                    + 0.39 * rise(391.0, 36.0)
                    + 0.18 * rise(518.0, 51.0)
                    - 0.13 * rise(688.0, 78.0)
                    + 0.41 * rise(309.0, 27.0)
                    + 0.91 * rise(1115.0, 156.0)
                    + 0.61 * rise(1665.0, 251.0)
                    + 0.48 * rise(2740.0, 305.0)
            }
            Kind::Upright => {
                1.0 + 0.85 * rise(132.0, 21.0) + 0.49 * rise(190.0, 24.0) + 0.80 * rise(254.0, 37.0)
                    - 0.17 * rise(337.0, 21.0)
                    + 0.38 * rise(520.0, 54.0)
                    + 0.33 * rise(811.0, 100.0)
                    + 0.51 * rise(1210.0, 187.0)
                    + 0.54 * rise(2180.0, 239.0)
            }
        };
        low * high * bridge
    }

    /// At the bridge the two planes lose energy at different rates.
    /// The loss of the strong motion controls when the quieter one
    /// becomes audible. Both losses are in dB per second.
    fn decays(&self, hz: f64, bass: f64, head: f64, seed: &mut u32) -> (f64, f64) {
        let middle = self.middle();
        let early = middle * head;
        let late = middle * (1.0 - head);
        let high = (hz / 1825.0).powi(2);
        let scatter = 0.25 + 0.36 * bass;
        let variation = f64::from(next_white(seed));
        let (loss, sing) = match self.kind {
            Kind::Grand => {
                // Limit the fastest losses of the lowest two modes. If the
                // main string fades too soon, its neighbours pull the pitch.
                let change = variation * (1.0 - 0.49 * early * variation.max(0.0));
                let prompt = 0.16 * early + 0.09 * late;
                let gain = 1.0 + (scatter + 0.16 * middle) * change;
                (self.loss * (1.0 + prompt) * gain, self.sing)
            }
            Kind::Upright => {
                let prompt = 0.43 * early - 0.02 * late;
                let gain = 1.0 + scatter * variation;
                (self.loss * (1.0 + prompt) * gain, self.sing * (1.0 - 0.20 * middle))
            }
        };
        let sing = sing * (1.0 + 0.22 * f64::from(next_white(seed)));
        (loss + 4.1 * high, sing + 2.2 * high)
    }

    /// One fast bridge motion and the slower motions that survive it.
    /// On a single wire the quieter motion is in the other plane. On
    /// paired and tripled strings the small differences also give beats.
    /// G. Weinreich, The coupled motion of piano strings (1990), fig. 1.
    fn course(&self, order: u32, hz: f64, seed: &mut u32) -> Course {
        let n = f64::from(order);
        let rand = |s: &mut u32| f64::from(next_white(s));
        let bass = 1.0 - between(self.key, 34.0, 60.0);
        let middle = self.middle();
        let head = 1.0 - between(n, 1.0, 3.0);
        let early = middle * head;
        let late = middle * (1.0 - head);
        let high_mid = middle * between(self.key, 51.0, 75.0);
        let (loss, sing) = self.decays(hz, bass, head, seed);
        let spread = match self.kind {
            Kind::Grand => 1.0 - 0.47 * middle + 0.50 * late,
            Kind::Upright => 1.0 - 0.48 * late,
        };
        let pair = between(self.key, 28.0, 34.0);
        let triple = between(self.key, 41.0, 47.0);
        let width = (0.00026 + 0.00038 * pair) * (1.0 + 0.32 * rand(seed));
        // Winding makes the spacing of the two planes less regular
        // towards the top of the spectrum of a bass string.
        let detune = width * spread * (1.0 + 0.056 * n.min(12.0))
            + 0.0024 * bass * (1.0 - middle) * between(n, 1.0, 10.0) * (1.0 + 0.3 * rand(seed));
        let tail = (0.17 + 0.025 * middle + 0.026 * late + 0.13 * bass * between(n, 1.0, 8.0) + 0.061 * rand(seed))
            * (1.0 + 0.32 * self.soft)
            * (1.0 - 0.82 * between(self.key, 82.0, 100.0));
        let phase = PI * rand(seed);
        let (phase, delay, tail, colour, lag) = match self.kind {
            Kind::Grand => {
                // In the long middle strings the quieter motion can
                // initially oppose the blow. As the two slip past one
                // another, the upper partials return at different times.
                let lower = 0.69 + 0.31 * between(self.key, 44.0, 60.0);
                let delay = 0.72 * late - lower * (2.27 * middle - 0.38 * high_mid) * head;
                let start = phase * (1.0 - 0.6 * early + 0.92 * late);
                (
                    start,
                    delay,
                    tail * (1.0 - 0.24 * high_mid),
                    0.47 - 0.2 * middle,
                    0.62 * early,
                )
            }
            Kind::Upright => (phase, 0.91 * late, tail, 0.47, 0.0),
        };
        let level = self.drive(n, hz) * self.radiation(hz) * ratio(colour * rand(seed));
        // Adjacent orders lead on opposite wires. The two quieter
        // motions also share a lag against the first bridge motion.
        // Use the same offsets in the energy estimate and the sound.
        let side = if order.is_multiple_of(2) { -detune } else { detune };
        let offset = delay * side.signum();
        Course {
            hz,
            loss,
            sing,
            side,
            tail,
            phase,
            level,
            second_phase: 0.35 * phase - offset + lag,
            third_phase: -0.29 * phase + offset + lag,
            third: triple
                * (1.0 - self.soft)
                * if self.kind == Kind::Grand {
                    0.72 - 0.20 * early
                } else {
                    0.72
                },
        }
    }

    /// Balance the lowest orders of the grand after accounting for
    /// cancellations within a unison. Keep the low middle register full.
    fn balance(&self, n: u32) -> f64 {
        let middle = self.middle();
        let order = match n {
            1 => 1.0 + 0.2 * middle,
            2 => 1.0 - 0.31 * middle * between(self.key, 51.0, 75.0),
            7 => 1.0 - 0.31 * middle,
            _ => 1.0,
        };
        let n = f64::from(n);
        let high = 0.16 * between(n, 2.0, 4.0) + 0.25 * between(self.key, 60.0, 73.0) * between(n, 1.0, 2.0);
        let low = 0.35 * between(n, 1.0, 3.0) * (1.0 - between(self.key, 52.0, 60.0));
        order * (1.0 + middle * (low - high))
    }

    /// Set all string modes at the blow. Normalise the estimated energy
    /// over the first fifth of a second, before the player's dynamics.
    pub(super) fn strike(&self, strings: &mut Strings, rate: f64, seed: &mut u32) -> f32 {
        strings.clear();
        let b = stiffness(self.kind, self.key);
        let mut power = 0.0;
        let ceiling = (0.39 * rate).min(14_000.0);
        let mut loudest: f64 = 0.0;
        // At most 76 main modes, 24 slower ones, 12 on the third wire and 8 on the board.
        for n in 1..=76 {
            let hz = partial(self.hz, b, f64::from(n));
            if hz >= ceiling {
                break;
            }
            let mut c = self.course(n, hz, seed);
            if self.kind == Kind::Grand {
                c.level *= self.balance(n);
            }
            c.level *= 1.0 - between(hz, ceiling * 0.80, ceiling);
            loudest = loudest.max(c.level.abs());
            if n > 12 && c.level.abs() < loudest * if self.key > 40.0 { 0.0014 } else { 0.0045 } {
                continue;
            }
            let slow = n <= 24 && (n <= 5 || c.level.abs() > loudest * 0.021);
            let share = c.power(n, slow);
            if slow && self.kind == Kind::Grand {
                // Adjust for the change in early energy without
                // levelling out the later changes in colour.
                let correction = (c.prompt_power() / share.max(1.0e-5)).sqrt();
                c.level *= 1.0 + 0.8 * self.middle() * (correction - 1.0);
            }
            c.add(strings, n, rate, slow);
            power += (c.level * f64::from(heard(hz as f32))).powi(2) * share;
        }
        let scale = 0.1 * self.energy / power.max(1.0e-12).sqrt();
        scale as f32
    }
}

/// Modes of one order that meet at the bridge.
struct Course {
    hz: f64,
    loss: f64,
    sing: f64,
    side: f64,
    second_phase: f64,
    third_phase: f64,
    tail: f64,
    third: f64,
    phase: f64,
    level: f64,
}

impl Course {
    /// The mean square of the main decay over 200 ms, relative
    /// to the same mode without damping.
    fn prompt_power(&self) -> f64 {
        let d = self.loss * std::f64::consts::LN_10 * 0.02;
        -f64::from(exact::exp_m1(-d as f32)) / d
    }

    /// Average the power over the first 200 ms. The two slower modes
    /// can reinforce or cancel the first. Include their relative phase
    /// so this does not put accents on particular keys in a scale.
    fn power(&self, n: u32, slow: bool) -> f64 {
        if !slow {
            return self.prompt_power();
        }
        let side = self.side;
        let mut sum = 0.0;
        for i in 0..4 {
            let time = (f64::from(i) + 0.5) * 0.05;
            let turn = 2.0 * PI * time * self.hz * side;
            let amp = |loss: f64| f64::from(exact::exp((-std::f64::consts::LN_10 * 0.05 * time * loss) as f32));
            let (sin, cos) = exact::sin_cos(self.second_phase + turn);
            let second = self.tail * amp(self.sing);
            let mut x = amp(self.loss) + second * cos;
            let mut y = second * sin;
            if n <= 12 && self.third > 0.0 {
                let (sin, cos) = exact::sin_cos(self.third_phase - 0.76 * turn);
                let third = self.tail * self.third * amp(self.sing * 1.28);
                x += third * cos;
                y += third * sin;
            }
            sum += x * x + y * y;
        }
        sum * 0.25
    }

    /// Let the slower motions slip past the fast one. The two sides of
    /// a unison have different offsets so that the beats do not line up.
    fn add(&self, out: &mut Strings, n: u32, rate: f64, slow: bool) {
        let step = self.hz / rate;
        let phase = self.phase;
        // Near a seventh of the length a damper meets very little
        // motion of the seventh mode. Bank (2000), fig. 6.1.
        let felt = exact::sin(PI * f64::from(n) / 7.0).powi(2);
        out.excite(step, self.loss / rate, self.level, phase, felt);
        // A struck plate rings briefly near each driving frequency,
        // before it settles to the motion of the strings. Approximate
        // a dense set of plate modes by the nearest one on either side.
        if n <= 8 && self.hz > 87.0 {
            let shift = (14.0 + 18.0 * self.side.abs() * 720.0) * self.phase.signum();
            let free = self.hz + shift;
            out.excite(
                free / rate,
                (self.loss + 149.0 + shift.abs()) / rate,
                self.level * if n < 3 { 0.14 } else { 0.45 },
                self.phase + PI * 0.41,
                0.0,
            );
        }
        if slow {
            let level = self.level * self.tail;
            let side = self.side;
            out.excite(
                step * (1.0 + side),
                self.sing / rate,
                level,
                phase + self.second_phase,
                felt,
            );
            if n <= 12 && self.third > 0.0 {
                out.excite(
                    step * (1.0 - 0.76 * side),
                    self.sing * 1.28 / rate,
                    level * self.third,
                    phase + self.third_phase,
                    felt,
                );
            }
        }
    }
}
