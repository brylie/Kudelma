//! Response of the B flat trumpet at the rate of the player's
//! gestures. The oscillator, returning wave and filters run at audio rate.
//! See docs/research/2026-12-29-trumpet-pressure.md for the measurements.

use super::{Breath, DEFAULT_PRESSURE, Lips, per_sample, share};
use crate::sketch::breath::gesture_rate;
use kudelma_dsp::filter::flushed;

/// Ease into a limit without losing the response to a further push.
/// The slope is one at the knee. The limit is `knee + room`.
fn ease(x: f32, knee: f32, room: f32) -> f32 {
    let extra = (x - knee).max(0.0);
    x - extra * extra / (room + extra)
}

/// Keep some headroom in the vibrating lip even on a strong note.
pub(super) fn drive(pressure: f32) -> f32 {
    ease(pressure, 0.56, 0.13)
}

/// A player can blow harder or ease off at any key velocity.
/// The two shoulders leave room to change colour in either direction.
pub(super) fn intensity(pressure: f32, velocity: f32) -> f32 {
    let effort = (pressure + 0.24 * velocity - 0.54) * 3.3;
    if effort < 0.07 {
        -ease(-effort, -0.07, 0.19)
    } else {
        ease(effort, 0.62, 0.34)
    }
}

/// As the lips meet, the slit shortens as well as narrowing.
/// If a fraction y of the flow is missing, let the two sides
/// take a further share closing * y² of what still passes.
/// This leaves both full flow and a closed lip alone.
#[inline]
pub(super) fn constrict(missing: f32, closing: f32) -> f32 {
    if closing > 0.0 {
        missing + closing * (1.0 - missing) * missing * missing
    } else {
        missing
    }
}

/// How a player sets the lip for the register and the marked dynamic.
pub(super) struct Touch {
    velocity: f32,
    pub quiet: f32,
    pub medium: f32,
    pub height: f32,
}

impl Touch {
    /// The lower keys give the upper harmonics more time to grow.
    pub fn new(hz: f32, velocity: f32) -> Self {
        Self {
            velocity,
            quiet: ((0.60 - velocity) / 0.35).clamp(0.0, 1.0),
            medium: (1.0 - ((velocity - 0.64) / 0.36).abs()).max(0.0),
            height: ((hz - 355.0) / 475.0).clamp(0.0, 1.0),
        }
    }

    /// How firmly the player holds a loud note high in the range.
    /// This shortens the attack and limits the change in colour
    /// that a small adjustment of tension can produce.
    pub fn firmness(&self) -> f32 {
        self.height * self.velocity.powi(4)
    }

    /// Keep a narrower pulse audible. The strongest notes still
    /// grow after the vibrating lip starts to saturate.
    pub fn gain(&self, key: f32, loud: f32, drift: f32, pressure: f32) -> f32 {
        let Self { quiet, height, .. } = *self;
        (430.0 / (key + 48.0)).sqrt()
            * (0.8 + (0.416 + height * (0.24 * quiet + 0.12)) * loud + 0.228 * height)
            * (1.0 + (0.025 - 0.040 * quiet) * drift + (0.27 + 0.18 * (height + quiet)) * (pressure - 0.56).max(0.0))
    }

    /// A larger width in Hz gives a narrower pulse in time.
    /// On a soft high note the short pulse can still excite the bell.
    pub fn width(&self, key: f32, loud: f32, gentle: f32) -> f32 {
        let middle = (1.0 - ((key - 595.0) / 250.0).abs()).max(0.0);
        let top = ((key - 802.0) * 0.0048).clamp(0.0, 1.0);
        let width = 818.0 + 0.74 * key + (1012.0 + 0.82 * key) * loud * (1.75 - 0.75 * loud);
        let narrow = 0.068 + (0.063 - 0.18 * self.height) * loud;
        let width = width * (1.0 + narrow * loud * loud + 0.237 * self.height * loud);
        width * (1.0 + gentle * (0.009 - 0.18 * middle + 0.182 * top))
    }
}

/// Short and long averages of the same vibrating lip. Keep them
/// through slurs, changes of pressure and attacks on a held key.
pub(super) struct Response {
    step: f32,
    fast: f32,
    slow: f32,
    rise: f32,
    front: f32,
    back: f32,
    settled: f32,
    level: f32,
}

/// What the lip sends into the bore. The same change of energy
/// affects the pulse, the level and the position of the main peak.
pub(super) struct Opening {
    pub start: f32,
    pub round: f32,
    pub level: f32,
    pub shift: f32,
}

impl Response {
    /// Start with the lips at rest. The two shorter time constants
    /// set how long the first bright pulse stands out.
    pub fn new(rate: f32) -> Self {
        let rate = gesture_rate(rate);
        Self {
            step: rate.recip(),
            fast: per_sample(0.007, rate),
            slow: per_sample(0.022, rate),
            rise: per_sample(0.025, rate),
            front: 0.0,
            back: 0.0,
            settled: 0.0,
            level: 0.0,
        }
    }

    /// The mode's steady energy is close to drive minus loss.
    /// Measure it against a normal breath at this velocity, so a
    /// change of pressure moves the sound even after the tongue lifts.
    pub fn follow(&mut self, touch: &Touch, pressure: f32, energy: f32, support: f32, mute: f32) -> Opening {
        let Touch {
            velocity,
            height,
            medium,
            quiet,
        } = *touch;
        let nominal = share(DEFAULT_PRESSURE) * Breath::strength(velocity);
        let power = ease(energy / (drive(nominal) - Lips::THRESHOLD), 1.0, 0.36);
        self.front = flushed(self.front + self.fast * (power - self.front));
        self.back = flushed(self.back + self.slow * (power - self.back));
        let surge = (self.front - self.back).max(-0.15) * self.front * self.front;
        let shortfall = 1.0 - self.front;
        let soft_start = quiet * (1.0 - 0.68 * height) * shortfall.max(0.0);

        // High, forceful notes fill in sooner. When the lips stop,
        // let the memory die away in time for the next articulation.
        let fill = 0.124 - 0.112 * touch.firmness();
        let time = 0.016 + (fill - 0.016) * (power * 4.0).min(1.0);
        self.settled = flushed(self.settled + (self.step / time).min(1.0) * (self.back - self.settled));
        let start = (1.0 - self.settled) * (1.0 + 0.38 * self.settled.min(1.0));

        // A straight mute needs some of the edge sooner or a soft
        // attack can miss the first resonance.
        let round = (0.09 + 0.45 * velocity + 0.05 * medium
            - quiet * (0.195 - 0.16 * height + 0.05 * mute * (1.0 - height)))
            * start
            + (0.05 + 0.07 * height + 0.04 * quiet) * shortfall
            + 0.18 * soft_start
            - (0.78 * velocity + 0.07 * quiet + (0.2 * velocity - 0.52 * medium) * height) * surge;

        let target = (pressure * 2.3).min(1.0) * support;
        self.level = flushed(self.level + self.rise * (target - self.level));
        let level = 1.0 - (0.20 + 0.39 * velocity + 0.11 * medium - 0.04 * height) * start
            + (1.14 * velocity + 0.21) * (1.0 - 0.5 * height) * surge;

        // The player changes how far the lip enters the cup. Shift
        // the broad peak separately from the pitch locked to the bore.
        let offset = pressure - nominal;
        let shift = 0.2 * offset / (1.0 + 2.5 * offset.abs())
            - (0.04 + 0.10 * height) * shortfall
            - 0.14 * soft_start
            - (0.05 - 0.03 * medium * (1.0 - height)) * start
            + (0.09 - 0.10 * medium * height) * surge;
        Opening {
            start,
            round,
            level: self.level * level,
            shift,
        }
    }
}
