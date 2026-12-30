//! Ocarina in the lab. Keep controls in scene units until the last step.

use super::{PHASE, SUPPLY, TECHNIQUE, stroke};
use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use kudelma_dsp::wind::ocarina::{Ocarina, Settings};

#[cfg(test)]
mod tests;

/// A vessel flute. A finger closes part of the effective open area.
pub const ENTRY: Entry = Entry {
    id: "ocarina",
    name: "Ocarina",
    sketch: false,
    source: "Cavity resonance, H. von Helmholtz (1863). Mode amplitude, N. H. Fletcher (1999), section 3",
    struck: false,
    pitches: &[
        440.0,
        493.88,
        587.33,
        659.26,
        830.61,
        880.0,
        932.33,
        1046.5,
        1108.73,
        1567.98,
        1975.53,
    ],
    tuned: Tuned::Repeats,
    controls: &[
        Control::new("breath", "Pressure", "%", [0.0, 100.0], 50.0),
        Control::new("cover", "Area covered", "%", [0.0, 25.0], 0.0),
        Control::new("rock", "Finger vibrato", "%", [0.0, 6.0], 0.0),
        Control::choice("vessel", "Vessel", &["Standard", "Small"]),
        Control::new("noise", "Wind noise", "%", [0.0, 100.0], 18.0),
        Control::new("movement", "Breath movement", "%", [0.0, 100.0], 50.0),
        TECHNIQUE,
        SUPPLY,
        PHASE,
        crate::instrument::SEED,
    ],
    make: |rate| Box::new(Ocarina::new(rate)),
};

impl Instrument for Ocarina {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        let [
            breath,
            cover,
            rock,
            vessel,
            noise,
            movement,
            technique,
            supply,
            phase,
            seed,
        ] = play.settings();
        let settings = Settings {
            pressure: breath / 100.0,
            area_covered: cover / 100.0,
            finger_vibrato: rock / 100.0,
            small: vessel != 0.0,
            wind_noise: noise / 100.0,
            breath_movement: movement / 100.0,
        };
        self.tick(&settings, &stroke(play, technique, supply, phase, seed))
    }

    fn bytes(&self) -> usize {
        size_of::<Self>()
    }
}
