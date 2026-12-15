//! A flute: a jet of air crosses the mouth hole, sways with the sound in the
//! pipe, and blows by turns into and out of it.
//!
//! The jet takes time to cross, which is the delay. How much of it enters the
//! pipe follows `tanh`, as a jet with a bell-shaped profile meets an edge
//! (Fletcher, eq. 8.4). The right crossing time gives the note, and others
//! give its overtones, as on the real instrument.

use super::{Gesture, Steady, bytes_with, line, share};
use crate::instrument::{Control, Entry, Instrument, Play};
use loom_dsp::delay::DelayLine;
use loom_dsp::noise::next_white;

/// The instrument's line in the catalogue.
pub const ENTRY: Entry = Entry {
    id: "flute",
    name: "Flute",
    sketch: true,
    source: "Delayed jet with a tanh flow on a digital waveguide: N. H. Fletcher, Rep. Prog. Phys. 62, 1999, section 8; waveguide from J. O. Smith, ICMC 1986",
    struck: false,
    pitches: &[220.0, 440.0, 880.0],
    controls: [
        Control::new("breath", "Breath", "%", [0.0, 100.0], 60.0),
        Control::new("jet", "Jet crossing time", "% of a period", [15.0, 85.0], 50.0),
        Control::new("noise", "Breath noise", "%", [0.0, 100.0], 20.0),
        Control::new("brightness", "Brightness", "%", [0.0, 100.0], 50.0),
    ],
    make: |rate| Box::new(Flute::new(rate)),
};

/// How far the edge sits from the middle of the jet. Off the middle, the sound
/// has even harmonics too.
const OFFSET: f32 = 0.1;

/// One flute.
struct Flute {
    rate: f32,
    breath: Gesture,
    pipe: DelayLine,
    jet: DelayLine,
    dulled: f32,
    seed: u32,
    steady: Steady,
}

impl Flute {
    /// A pipe with still air.
    fn new(rate: f32) -> Self {
        Self {
            rate,
            breath: Gesture::new(rate),
            pipe: line(rate),
            jet: line(rate),
            dulled: 0.0,
            seed: 88_172_645,
            steady: Steady::new(0.01, rate),
        }
    }
}

impl Instrument for Flute {
    #[inline]
    fn tick(&mut self, play: &Play) -> f32 {
        self.breath.tick(play);
        let [breath, crossing, noise, brightness] = play.controls;
        let breath = share(breath) * self.breath.level;
        let bright = 0.25 + 0.6 * share(brightness);
        let period = self.rate / self.breath.hz;
        let back = self.pipe.read(f64::from(period - (1.0 - bright) / bright));
        self.dulled += bright * (back - self.dulled);
        let wave = self.steady.tick(0.96 * self.dulled);
        self.jet.write(wave);
        let sway = self.jet.read(f64::from(period * share(crossing) + 1.0));
        let rough = next_white(&mut self.seed) * share(noise) * breath * 0.25;
        let into = (2.6 * sway / (0.15 + breath) + 2.0 * rough + OFFSET).tanh() - OFFSET;
        self.pipe.write(0.72 * wave - 0.45 * breath * into);
        (wave + 0.4 * rough) * 0.6
    }

    fn bytes(&self) -> usize {
        bytes_with::<Self>(&[&self.pipe, &self.jet])
    }
}
