//! One hammer, its strings and their contribution to the shared board.

use super::body::{Action, Sympathy};
use super::hammer::{self, Hammer};
use super::strings::Strings;
use kudelma_dsp::exact;

/// Bottom key of each 88-key piano, in Hz.
pub(crate) const LOW_A: f32 = 27.5;

/// Each construction has its own string scale, board and action.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Long strings and a sideways shift of the action on the soft pedal.
    Grand,
    /// Short strings and a hammer rest that moves closer to them.
    Upright,
}

/// A note keeps its hammer and the strings under it after the key rises.
struct Note {
    strings: Strings,
    // The input frequency that would restore the tuning at the blow.
    reference: f64,
    level: f32,
    rise: f32,
    step: f32,
    damper: f32,
}

impl Note {
    /// A silent set of wires.
    fn new() -> Self {
        Self {
            strings: Strings::new(),
            reference: 1.0,
            level: 0.0,
            rise: 0.0,
            step: 0.0,
            damper: 0.0,
        }
    }

    /// Follow the player's movement relative to this set of strings.
    #[inline]
    fn bend(&mut self, hz: f64) {
        if self.level >= 1.0e-9 {
            self.strings.bend(hz / self.reference);
        }
    }

    /// The damper removes energy. There is no stored envelope that can
    /// be turned back up when the player presses the pedal a second time.
    #[inline]
    fn ring(&mut self, loss: f32, felt: f32) -> f32 {
        if self.level < 1.0e-9 {
            return 0.0;
        }
        let x = self.rise;
        self.rise = (x + self.step).min(1.0);
        self.level *= 1.0 - (loss + 0.64 * felt);
        if felt > 0.0 {
            self.strings.damp(felt);
        }
        self.strings.tick() * self.level * (x * x * (3.0 - 2.0 * x))
    }
}

/// One voice of a piano. All storage is fixed before a note starts.
pub struct Piano {
    kind: Kind,
    rate: f32,
    last_hz: f32,
    current: Note,
    previous: Note,
    fade: f32,
    residual: f32,
    settle: f32,
    action: Action,
    sympathetic: Sympathy,
    age: u32,
    gate: bool,
    key_noise: f32,
    seed: u32,
    strikes: u32,
    low: f32,
    pole: f32,
}

impl Piano {
    /// A piano voice ready for a keyboard. The lab uses 44.1 to 96 kHz.
    #[must_use]
    pub fn new(rate: f32, kind: Kind) -> Self {
        Self {
            kind,
            rate,
            last_hz: 0.0,
            current: Note::new(),
            previous: Note::new(),
            fade: 0.0,
            residual: 0.0,
            settle: exact::exp(-1500.0 / rate),
            action: Action::new(rate, kind),
            sympathetic: Sympathy::new(rate),
            age: 0,
            gate: false,
            key_noise: 0.0,
            seed: 1,
            strikes: 0,
            low: 0.0,
            pole: 1.0 - exact::exp(-std::f32::consts::TAU * 1150.0 / rate),
        }
    }

    /// Start a blow, keeping the previous vibration for a short overlap.
    /// The action changes a little as the hammer returns. The scaling,
    /// bridge and tuning of the key do not depend on which voice got it.
    fn strike(&mut self, requested: f32, velocity: f32, hardness: f32, soft: f32, seed: u32) {
        // Keep the hammer within its scale even with the wheel held.
        // The first sample applies the rest of the bend to the strings.
        let hz = requested.clamp(LOW_A * 0.8, 5700.0);
        let speed = velocity.clamp(0.0, 1.0);
        let (speed, shift) = match self.kind {
            Kind::Grand => (speed, soft),
            Kind::Upright => (speed * (1.0 - 0.28 * soft), 0.0),
        };
        let hammer = Hammer::new(
            self.kind,
            f64::from(hz),
            f64::from(speed),
            f64::from(hardness),
            f64::from(shift),
        );
        let key = hammer.key.round() as u32;
        let mut wire = (seed ^ key.wrapping_mul(0x9e37_79b9)).max(1);
        self.strikes = self.strikes.wrapping_add(1);
        self.seed = wire ^ self.strikes.wrapping_mul(0x85eb_ca6b);
        // At a third rapid blow, carry the last displacement of the
        // older tail into the board instead of cutting it in one sample.
        self.residual += self.previous.ring(self.fade, 0.0);
        std::mem::swap(&mut self.previous, &mut self.current);
        // A re-strike can arrive with the wheel away from centre. The
        // old wires retain their pitch here and follow subsequent moves
        // by the same interval as the new ones, even on a different key.
        let same = (self.last_hz - requested).abs() < 0.001 * requested;
        if self.last_hz > 0.0 {
            self.previous.reference *= f64::from(requested) / f64::from(self.last_hz);
        }
        self.last_hz = hz;
        self.fade = 1.0 / (self.rate * if same { 0.16 } else { 0.005 });
        let next = &mut self.current;
        next.reference = f64::from(hz);
        next.level = hammer.strike(&mut next.strings, f64::from(self.rate), &mut wire);
        let middle = (hammer::between(hammer.key, 36.0, 51.0) * (1.0 - hammer::between(hammer.key, 72.0, 84.0))) as f32;
        let rise =
            hammer.contact as f32 * 1.58 + 0.0015 + 0.0039 * (1.0 - hammer::between(hammer.key, 72.0, 94.0) as f32);
        let travel = match self.kind {
            Kind::Grand => 0.0084 - 0.00455 * speed,
            Kind::Upright => 0.008 - 0.0040 * speed,
        };
        next.step = 1.0 / (self.rate * (rise + middle * travel));
        next.rise = 0.0;
        // The last 22 keys have no damper. Low strings take longer to stop.
        next.damper = if key >= 87 {
            0.0
        } else {
            let time = 0.21 + 0.38 * (1.0 - hammer::between(hammer.key, 21.0, 73.0) as f32);
            6.91 / (time * self.rate)
        };
        self.sympathetic.tune(&hammer, &mut wire, same);
        let mechanism = if self.kind == Kind::Grand {
            1.0 - 0.12 * middle
        } else {
            1.0 + 0.25 * middle
        };
        self.key_noise = 0.032 * speed * mechanism * (1.0 + 1.65 * hammer::between(hammer.key, 67.0, 101.0) as f32);
        self.action.knock(self.seed, self.key_noise, hammer.contact as f32);
        self.age = 1;
    }

    /// A released key can be caught by the pedal. As the felt gets
    /// further into the string its friction rises quickly. The final
    /// part of the pedal travel leaves the wire free.
    #[inline]
    fn sound(&mut self, hz: f32, gate: bool, lid: f32, pedal: f32, resonance: f32, action: f32) -> f32 {
        if !gate && self.gate {
            self.action
                .knock(self.seed.rotate_left(13), self.key_noise * 0.28, 0.003);
        }
        self.gate = gate;
        let closed = if gate { 0.0 } else { (1.0 - 1.18 * pedal).max(0.0) };
        let contact = closed * closed * closed;
        let loss = if self.age > (self.rate * 36.0) as u32 {
            30.0 / self.rate
        } else {
            0.0
        };
        if self.last_hz != hz {
            self.current.bend(f64::from(hz));
            self.previous.bend(f64::from(hz));
            self.last_hz = hz;
        }
        let bridge = self.current.ring(loss, self.current.damper * contact);
        let tail = self.previous.ring(self.fade, self.previous.damper * contact);
        let other = self.sympathetic.tick(bridge, pedal);
        let wood = self.action.tick();
        let out = bridge + tail + resonance * other + action * wood + self.residual;
        self.residual *= self.settle;
        self.low += self.pole * (out - self.low);
        let colour = 0.22 + 1.04 * lid;
        self.age += 1;
        if self.age.is_multiple_of(512) {
            self.current.strings.rest(self.current.level);
            self.sympathetic.rest();
            if self.residual.abs() < 1.0e-14 {
                self.residual = 0.0;
            }
            if self.low.abs() < 1.0e-14 {
                self.low = 0.0;
            }
            if self.age >= (self.rate * 38.0) as u32 {
                self.age = 0;
            }
        }
        self.low + (out - self.low) * colour
    }
    /// The hammer takes its settings at the strike. The lid, dampers
    /// and bridge follow the player's movements throughout the note.
    #[inline]
    pub(super) fn play(&mut self, hz: f32, velocity: f32, gate: bool, strike: bool, settings: [f32; 7]) -> f32 {
        let [lid, sustain, hardness, soft, resonance, action, seed] = settings;
        if strike {
            self.strike(hz, velocity, hardness * 0.01, soft * 0.01, seed as u32);
        }
        if self.age == 0 {
            return 0.0;
        }
        self.sound(hz, gate, lid * 0.01, sustain * 0.01, resonance * 0.01, action * 0.01)
    }
}
