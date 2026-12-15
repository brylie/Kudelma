//! A plucked string with a wooden body: a burst of noise goes round a delay
//! line that loses a little of its top at each turn.

use super::{Gesture, Modes, bytes_with, line, share, wooden_body};
use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use loom_dsp::delay::DelayLine;
use loom_dsp::noise::next_white;

/// The instrument's line in the catalogue.
pub const ENTRY: Entry = Entry {
    id: "plucked-string",
    name: "Plucked string",
    sketch: true,
    source: "Karplus-Strong with extensions: K. Karplus and A. Strong, and D. A. Jaffe and J. O. Smith, Computer Music Journal 7(2), 1983",
    struck: true,
    pitches: &[110.0, 220.0, 440.0, 880.0],
    tuned: Tuned::Repeats,
    controls: &[
        Control::new("pluck-place", "Distance from the bridge", "%", [4.0, 50.0], 18.0),
        Control::new("softness", "Pick softness", "%", [0.0, 100.0], 30.0),
        Control::new("ring", "Ring", "s", [0.15, 7.0], 2.7).ratio(),
        Control::new("body", "Body", "%", [0.0, 100.0], 60.0),
    ],
    make: |rate| Box::new(Plucked::new(rate)),
};

/// One plucked string.
struct Plucked {
    rate: f32,
    hand: Gesture,
    string: DelayLine,
    /// The burst, kept to take it away again one pluck distance later.
    burst: DelayLine,
    /// Samples of burst left.
    left: u32,
    seed: u32,
    softened: f32,
    dulled: f32,
    body: Modes<24>,
}

impl Plucked {
    /// A string at rest.
    fn new(rate: f32) -> Self {
        Self {
            rate,
            hand: Gesture::new(rate),
            string: line(rate),
            burst: line(rate),
            left: 0,
            seed: 88_172_645,
            softened: 0.0,
            dulled: 0.0,
            body: wooden_body(rate),
        }
    }
}

impl Instrument for Plucked {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        self.hand.tick(play);
        let [place, softness, ring, body] = play.settings();
        let period = self.rate / self.hand.hz;
        if play.strike {
            self.left = period as u32;
        }
        let mut burst = 0.0;
        if self.left > 0 {
            self.left -= 1;
            burst = next_white(&mut self.seed) * play.velocity;
        }
        self.softened += (1.0 - 0.93 * share(softness)) * (burst - self.softened);
        self.burst.write(self.softened);
        // Plucking a string at one point leaves out the harmonics that are
        // still there.
        let pluck = self.softened - self.burst.read(f64::from(period * share(place) + 1.0));
        let wave = self.string.read(f64::from(period - 0.25));
        self.dulled += 0.8 * (wave - self.dulled);
        let keep = 0.001f32.powf(1.0 / (self.hand.hz * ring));
        self.string.write(0.4 * pluck + keep * self.dulled);
        let wood = self.body.tick(wave);
        let body = share(body);
        0.11 * wave * (1.0 - body) + 0.37 * wood * body
    }

    fn bytes(&self) -> usize {
        bytes_with::<Self>(&[&self.string, &self.burst])
    }
}
