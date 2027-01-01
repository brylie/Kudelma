//! Concert grand and upright piano, sketches for struck strings (MT-ACOUS-09).
//!
//! A felt hammer excites dispersive strings. The bridge first hears
//! their common motion, then their quieter motion against one another.
//! Lifting the dampers lets the bridge drive other strings as well.
//! No sound is recorded. Each part is calculated at the playing rate.
//! See `docs/learn/piano-strings.md` for the motion behind each sound.

mod body;
mod hammer;
mod strings;
mod voice;

use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
pub(crate) use voice::LOW_A;
pub use voice::{Kind, Piano};

/// The lab's keyboard, MIDI controls and scenes play the same instrument.
pub(crate) const GRAND: Entry = Entry {
    id: "piano",
    name: "Concert grand",
    sketch: true,
    source: "Felt contact and coupled strings (A. Askenfelt, E. Jansson and G. Weinreich, 1990), stiff strings and pedals (B. Bank, 2000).",
    struck: true,
    pitches: &[
        LOW_A,
        32.703,
        55.0,
        65.406,
        110.0,
        130.813,
        195.998,
        261.626,
        329.628,
        440.0,
        523.251,
        659.255,
        880.0,
        1046.502,
        1318.51,
        1760.0,
        2093.005,
        2637.02,
        3520.0,
        4186.01,
    ],
    tuned: Tuned::Partial(1.0),
    controls: &[
        Control::new("lid", "Lid opening", "%", [0.0, 100.0], 80.0),
        Control::new("sustain", "Sustain pedal", "%", [0.0, 100.0], 0.0),
        Control::new("hardness", "Hammer hardness", "%", [0.0, 100.0], 57.0),
        Control::new("soft", "Una corda", "%", [0.0, 100.0], 0.0),
        Control::new("resonance", "Sympathetic strings", "%", [0.0, 100.0], 63.0),
        Control::new("action", "Key and hammer noise", "%", [0.0, 100.0], 53.0),
        crate::instrument::SEED,
    ],
    make: |rate| Box::new(Piano::new(rate, Kind::Grand)),
};

/// A second piano with a shorter scale, a different board and a soft
/// pedal that shortens the hammer travel instead of shifting the action.
pub(crate) const UPRIGHT: Entry = Entry {
    id: "upright-piano",
    name: "Upright piano",
    controls: &[
        Control::new("lid", "Top lid", "%", [0.0, 100.0], 73.0),
        Control::new("sustain", "Sustain pedal", "%", [0.0, 100.0], 0.0),
        Control::new("hardness", "Hammer hardness", "%", [0.0, 100.0], 54.0),
        Control::new("soft", "Soft pedal", "%", [0.0, 100.0], 0.0),
        Control::new("resonance", "Sympathetic strings", "%", [0.0, 100.0], 53.0),
        Control::new("action", "Key and hammer noise", "%", [0.0, 100.0], 53.0),
        crate::instrument::SEED,
    ],
    make: |rate| Box::new(Piano::new(rate, Kind::Upright)),
    ..GRAND
};

impl Kind {
    /// The order, ranges and defaults a host passes to this piano in [`Play::controls`].
    #[must_use]
    pub const fn controls(self) -> &'static [Control] {
        match self {
            Self::Grand => GRAND.controls,
            Self::Upright => UPRIGHT.controls,
        }
    }
}

impl Instrument for Piano {
    /// Pitch follows the wheel. The hammer and the action shift on the
    /// next strike. The pedal, lid and the soundboard answer at once.
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        self.play(play.hz, play.velocity, play.gate, play.strike, play.settings())
    }

    /// Both sets of strings and the board live in the voice.
    fn bytes(&self) -> usize {
        size_of::<Self>()
    }
}

#[cfg(test)]
mod tests;
