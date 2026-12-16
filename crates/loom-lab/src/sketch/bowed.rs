//! A bowed string with a wooden body.
//!
//! Two travelling waves run between the bow and each end of the string. Where
//! they meet, the bow and string stick or slip, as friction falls with the
//! speed between them. The wave at the bridge then goes through `wood`, a tone
//! filter that stands for the body.

use super::wood::{self, Wood};
use super::{Gesture, at_rate, bytes_with, lag, line, share};
use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use loom_dsp::delay::DelayLine;

/// The instrument's line in the catalogue.
pub const ENTRY: Entry = Entry {
    id: "bowed-string",
    name: "Bowed string",
    sketch: true,
    source: "Stick-slip friction on a digital waveguide: J. O. Smith, ICMC 1986, and Physical Audio Signal Processing, 2010; N. H. Fletcher, Rep. Prog. Phys. 62, 1999, section 4. The body is a tone filter after the string, as in US 5,157,218 (filed 1990, expired)",
    struck: false,
    pitches: &[110.0, 220.0, 440.0, 880.0],
    tuned: Tuned::Repeats,
    controls: &[
        Control::new("bow-speed", "Bow speed (0 is still)", "m/s", [-0.5, 0.5], 0.22),
        Control::new("bow-force", "Bow force", "N", [0.03, 3.0], 0.63).ratio(),
        Control::new("bow-place", "Distance from the bridge", "%", [3.0, 23.0], 11.0),
        Control::new("body", "Body", "%", [0.0, 100.0], 70.0),
    ],
    make: |rate| Box::new(Bowed::new(rate)),
};

/// Friction while the string sticks, as a share of the bow's force.
const STICKING: f32 = 0.8;
/// The friction that is left at high slipping speeds.
const SLIDING: f32 = 0.3;
/// The slipping speed at which the rest of the friction has halved, in m/s.
const HALVED_AT: f32 = 0.1;
/// Twice the string's wave impedance, in kg/s: about a violin's.
const IMPEDANCE: f32 = 0.7;
/// Samples the loop's filter and lines add to one period at 48 kHz.
const ADDED: f32 = 0.67;
/// The share of the bridge's filter, at 48 kHz.
const DULLING: f32 = 0.6;

/// One bowed string.
struct Bowed {
    rate: f32,
    hand: Gesture,
    /// From the bow to the far end and back.
    nut: DelayLine,
    /// From the bow to the bridge and back.
    bridge: DelayLine,
    /// The wave the bridge sends back, dulled by its losses.
    dulled: f32,
    dulling: f32,
    /// Samples the loop's filter and lines add to one period.
    added: f32,
    sticking: bool,
    wood: Wood,
}

impl Bowed {
    /// A string at rest.
    fn new(rate: f32) -> Self {
        Self {
            rate,
            hand: Gesture::new(rate),
            nut: line(rate),
            bridge: line(rate),
            dulled: 0.0,
            dulling: at_rate(DULLING, rate),
            added: ADDED + lag(at_rate(DULLING, rate)) - lag(DULLING),
            sticking: true,
            wood: Wood::new(&wood::VIOLA, rate),
        }
    }

    /// The string's speed under a bow at speed `bow`, pressed with `force`,
    /// when the arriving waves alone would move it at `free`.
    #[inline]
    fn under_bow(&mut self, bow: f32, force: f32, free: f32) -> f32 {
        let gap = (bow - free).abs();
        let push = force / IMPEDANCE;
        // The slipping speed `s` solves
        // s = gap - push (SLIDING + (STICKING - SLIDING) / (1 + s / HALVED_AT)).
        let rest = gap - push * SLIDING;
        let half = HALVED_AT - rest;
        let inside = half * half - 4.0 * (push * (STICKING - SLIDING) * HALVED_AT - rest * HALVED_AT);
        let slip = if inside >= 0.0 {
            0.5 * (inside.sqrt() - half)
        } else {
            -1.0
        };
        // Where both would hold, the string goes on as it was.
        self.sticking = gap <= push * STICKING && (self.sticking || slip <= 0.0);
        if self.sticking {
            bow
        } else {
            bow - (bow - free).signum() * slip.max(0.0)
        }
    }
}

impl Instrument for Bowed {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        self.hand.tick(play);
        let [speed, force, place, body] = play.settings();
        let period = self.rate / self.hand.hz - self.added;
        let place = share(place);
        let from_nut = -0.998 * self.nut.read(f64::from(period * (1.0 - place)));
        let at_bridge = self.bridge.read(f64::from(period * place));
        self.dulled += self.dulling * (at_bridge - self.dulled);
        let from_bridge = -0.985 * self.dulled;
        let free = from_nut + from_bridge;
        let speed = self.under_bow(speed * self.hand.level, force * self.hand.level, free);
        self.nut.write(from_bridge + speed - free);
        self.bridge.write(from_nut + speed - free);
        let (plain, wood) = self.wood.tick(at_bridge);
        let body = share(body);
        0.15 * plain * (1.0 - body) + 0.12 * wood * body
    }

    fn bytes(&self) -> usize {
        bytes_with::<Self>(&[&self.nut, &self.bridge])
    }
}
