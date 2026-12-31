//! Strings that the hammer missed can still ring through the bridge.
//! See B. Bank (2000), Physics-Based Sound Synthesis of the Piano,
//! §2.4. The board and the unstruck strings are linear. Each player
//! contributes its own force, so the lab can sum their answers.

use super::{
    Kind,
    hammer::{Hammer, between, partial, stiffness},
};
use kudelma_dsp::{exact, noise::next_white, ring::Ring};

/// Set the decay and rotation the same way on desktop and WebAssembly.
fn mode<const N: usize>(bank: &mut Ring<N>, i: usize, hz: f32, seconds: f32, gain: f32, rate: f32) {
    let (sin, cos) = exact::sin_cos(std::f64::consts::TAU * f64::from(hz) / f64::from(rate));
    let shrink = exact::exp(-std::f32::consts::LN_10 * 3.0 / (rate * seconds));
    bank.set_turn(i, (cos as f32 * shrink, sin as f32 * shrink));
    bank.louder(i, gain);
}

/// One collision with a power-law spring. Units are chosen so the
/// incoming speed and peak compression are both one. With unit mass
/// the potential energy at compression x is x^3.5 / 2. Integrating
/// dx / sqrt(1 - x^3.5) up and back gives a duration of 2.70145.
/// The physical duration comes from the key, touch and felt.
struct Contact {
    compression: f32,
    speed: f32,
    step: f32,
    impulse: f32,
}

impl Contact {
    /// Start between samples, with the force read midway through each.
    fn new(samples: f32, strength: f32) -> Self {
        let step = 2.701_449 / samples.max(12.0);
        Self {
            compression: step * 0.5,
            speed: 1.0,
            step,
            impulse: strength * 0.5,
        }
    }

    /// The sum of the forces over contact is the change of momentum.
    /// The felt can only push. It loses contact once it springs back.
    fn tick(&mut self) -> f32 {
        let x = self.compression;
        if x <= 0.0 {
            return 0.0;
        }
        let impulse = self.step * 1.75 * x * x * x.sqrt();
        self.speed -= impulse;
        self.compression = x + self.step * self.speed;
        self.impulse * impulse
    }
}

/// A short pulse through the action and the first bending modes of
/// the board. The contact noise has its own fixed clock at all rates.
pub(super) struct Action {
    wood: Ring<16>,
    pulse: Contact,
    bed: u32,
    quiet_bed: bool,
    bed_seed: u32,
    thud: f32,
    rate: f32,
    age: u32,
    noise: u32,
    level: f32,
    pace: f32,
    last: f32,
    next: f32,
    loss: f32,
}

impl Action {
    /// Broad, short resonances below the bright click from the felt.
    pub(super) fn new(rate: f32, kind: Kind) -> Self {
        let mut wood = Ring::new(rate);
        let modes = [
            (91., 0.76, 0.20),
            (118., 0.72, -0.27),
            (166., 0.64, 0.13),
            (224., 0.59, 0.16),
            (277., 0.44, -0.15),
            (394., 0.37, 0.22),
            (526., 0.29, -0.22),
            (636., 0.24, 0.17),
            (137., 0.096, 0.74),
            (182., 0.103, 0.67),
            (251., 0.097, -0.58),
            (449., 0.086, -0.39),
            (583., 0.101, 0.39),
            (857., 0.086, 0.34),
            (1284., 0.106, -0.30),
            (1892., 0.122, -0.21),
        ];
        for (i, (hz, seconds, gain)) in modes.into_iter().enumerate() {
            let (hz, seconds) = match kind {
                Kind::Grand => (hz, seconds),
                Kind::Upright => (hz * if i < 8 { 1.29 } else { 1.14 }, seconds * 0.81),
            };
            mode(&mut wood, i, hz, seconds, gain, rate);
        }
        Self {
            wood,
            pulse: Contact::new(0.0, 0.0),
            bed: 0,
            quiet_bed: true,
            bed_seed: 1,
            thud: 0.0,
            rate,
            age: 0,
            noise: 1,
            level: 0.0,
            pace: 0.0,
            last: 0.0,
            next: 0.0,
            loss: exact::exp(-190.0 / rate),
        }
    }

    /// The key hits its bed on the way down and returns more quietly.
    pub(super) fn knock(&mut self, seed: u32, strength: f32, seconds: f32) {
        self.noise = seed.max(1);
        self.age = (1.43 * self.rate) as u32;
        self.level = strength;
        self.pace = 0.0;
        self.last = 0.0;
        self.next = next_white(&mut self.noise);
        self.pulse = Contact::new(self.rate * seconds, strength);
        // The last sample before the key bottoms out can fall on either
        // side of a noise tick. Give the bed its own random sequence.
        self.bed_seed = seed.rotate_right(11).max(1);
        self.quiet_bed = false;
        self.bed = (self.rate * (0.006 + 1.3 * seconds)).round() as u32;
        self.thud = strength * 0.69;
        for i in 0..16 {
            self.wood.take(i, 1.12 + 0.53 * next_white(&mut self.noise));
        }
    }

    /// Between knocks the noise and wood die away independently.
    #[inline]
    pub(super) fn tick(&mut self) -> f32 {
        if self.age == 0 {
            return 0.0;
        }
        self.age -= 1;
        if self.bed > 0 {
            self.bed -= 1;
            if self.bed == 0 {
                for i in 8..16 {
                    self.wood
                        .hit(i, self.thud * (1.0 + 0.48 * next_white(&mut self.bed_seed)));
                }
            }
        }
        // The last eight modes are short knocks. Once at rest they
        // stay at rest until the next blow. Keep the low board ringing.
        let mut sound = if self.quiet_bed {
            self.wood.tick_first::<8>(0.0, 1.0)
        } else {
            self.wood.tick(self.pulse.tick(), 1.0)
        };
        if self.age == 0 {
            self.wood.stop();
        } else if self.level > 1.0e-7 {
            sound += (self.last + (self.next - self.last) * self.pace) * self.level * 0.25;
            self.level *= self.loss;
            self.pace += (12_000.0 / self.rate).min(1.0);
            if self.pace >= 1.0 {
                self.pace -= 1.0;
                self.last = self.next;
                self.next = next_white(&mut self.noise);
            }
        }
        if self.age.is_multiple_of(512) {
            self.wood.rest();
            if !self.quiet_bed && self.bed == 0 {
                self.quiet_bed = (8..16).all(|i| self.wood.height(i) == 0.0);
            }
        }
        sound
    }
}

/// A reduced bank of sympathetic strings. Only modes close enough to
/// one of the strong partials receive much energy.
pub(super) struct Sympathy {
    strings: Ring<8>,
    open: Ring<8>,
    remaining: u32,
    rate: f32,
    closing: f32,
    active: bool,
}

impl Sympathy {
    /// Start with the unplayed strings at rest.
    pub(super) fn new(rate: f32) -> Self {
        Self {
            strings: Ring::new(rate),
            open: Ring::new(rate),
            remaining: 0,
            rate,
            closing: 1.0 / (0.029 * rate),
            active: false,
        }
    }

    /// Where possible use an overtone of a lower key or the fundamental
    /// of an upper key. A stretch of a few cents separates the wires.
    pub(super) fn tune(&mut self, hit: &Hammer, seed: &mut u32, same_key: bool) {
        // A second blow on the same wires adds to the energy that
        // is still circulating through the bridge.
        if !same_key {
            self.strings.stop();
            self.open.stop();
            self.active = false;
        }
        // The hammer also reaches the highest, always open, strings
        // through the board. Sample eight of those strings. The ones
        // near an overtone of the struck key take the strongest push.
        self.remaining = (3.4 * self.rate) as u32;
        for i in 0..8 {
            let note = (87.0 + 2.76 * i as f64 + f64::from(next_white(seed)))
                .round()
                .clamp(87.0, 108.0);
            let hz = 440.0 * exact::exp2_wide((note - 69.0) / 12.0);
            let nearest = (f64::from(hz) / hit.hz).round().max(1.0);
            let target = partial(hit.hz, stiffness(hit.kind, hit.key), nearest);
            let d = (f64::from(hz) - target) / (20.0 + target * 0.005);
            let strength = hit.energy * (0.0016 + 0.0040 / (1.0 + d * d));
            let decay = 2.56 - 1.40 * between(note, 87.0, 108.0);
            mode(&mut self.open, i, hz, decay as f32, 1.0, self.rate);
            self.open.hit(i, strength as f32 * next_white(seed));
        }
        let sources = [
            (-12, 2, 0.0, 1.85),
            (-19, 3, 0.6, 1.46),
            (12, 1, -0.6, 2.8),
            (19, 1, 0.9, 3.5),
            (24, 1, -1.7, 3.7),
            (28, 1, 1.0, 3.8),
            (31, 1, 0.8, 4.1),
            (36, 1, -1.4, 4.2),
        ];
        for (i, (offset, order, cents, strength)) in sources.into_iter().enumerate() {
            let note = hit.key + f64::from(offset);
            if !(21.0..=108.0).contains(&note) {
                self.strings.silence(i);
                continue;
            }
            let ratio = exact::exp2_wide((f64::from(offset) + cents / 100.0) / 12.0);
            let f = partial(hit.hz * f64::from(ratio), stiffness(hit.kind, note), f64::from(order));
            let decay = 13.0 - 11.6 * between(note, 41.0, 101.0);
            let middle = between(hit.key, 34.0, 50.0) * (1.0 - between(hit.key, 73.0, 85.0));
            let gain = strength * (1.0 - (if i < 2 { 0.47 } else { 0.18 }) * middle as f32);
            mode(
                &mut self.strings,
                i,
                f as f32,
                decay as f32,
                gain / self.rate,
                self.rate,
            );
        }
    }

    /// Both the incoming force and losses follow the dampers. Opening
    /// them late only catches the motion that is still in the bridge.
    #[inline]
    pub(super) fn tick(&mut self, force: f32, pedal: f32) -> f32 {
        let air = if self.remaining > 0 {
            self.remaining -= 1;
            self.open.tick(0.0, 1.0)
        } else {
            0.0
        };
        if pedal <= 0.0 && !self.active {
            return air;
        }
        self.active = true;
        let closed = 1.0 - pedal;
        air + self.strings.tick(force * pedal, 1.0 - self.closing * closed * closed)
    }

    /// Stop visiting strings once their last motion has died out.
    pub(super) fn rest(&mut self) {
        self.strings.rest();
        self.active = !self.strings.is_still();
    }
}

#[cfg(test)]
mod tests;
