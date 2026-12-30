//! Clarinet in the lab. Keep controls in scene units until the last step.

use super::{PHASE, SUPPLY, TECHNIQUE, stroke};
use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use kudelma_dsp::wind::reed::{Reed, Settings};

#[cfg(test)]
mod tests;

/// Clarinet in B flat. The lab uses sounding pitch, D3 to C6.
pub const ENTRY: Entry = Entry {
    id: "reed",
    name: "Clarinet",
    sketch: false,
    source: "Quasi-static reed, N. H. Fletcher (1999), section 6. Reflection in a tube, M. E. McIntyre, R. T. Schumacher and J. Woodhouse (1983), sections I and II",
    struck: false,
    pitches: &[146.83, 196.0, 220.0, 261.63, 329.63, 440.0, 587.33, 880.0, 1046.5],
    tuned: Tuned::Repeats,
    controls: &[
        // 100 % is the pressure that presses the reed shut. A note needs a
        // third of it or a little more.
        Control::new("breath", "Pressure (100 % shuts the reed)", "%", [0.0, 110.0], 50.0),
        Control::new("opening", "Reed opening", "%", [15.0, 90.0], 49.0),
        Control::new("noise", "Breath noise", "%", [0.0, 100.0], 10.0),
        Control::new("brightness", "Brightness", "%", [0.0, 100.0], 50.0),
        TECHNIQUE,
        SUPPLY,
        PHASE,
        crate::instrument::SEED,
    ],
    make: |rate| Box::new(Reed::<false>::new(rate)),
};

/// Bass clarinet, sounding D flat 2 to B flat 4.
pub const BASS: Entry = Entry {
    id: "bass-clarinet",
    name: "Bass clarinet",
    pitches: &[69.30, 82.41, 110.0, 146.83, 220.0, 261.63, 329.63, 466.16],
    make: |rate| Box::new(Reed::<true>::new(rate)),
    ..ENTRY
};

impl<const BASS: bool> Instrument for Reed<BASS> {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        let [breath, opening, noise, brightness, technique, supply, phase, seed] = play.settings();
        let settings = Settings {
            pressure: breath / 100.0,
            opening: opening / 100.0,
            breath_noise: noise / 100.0,
            brightness: brightness / 100.0,
        };
        self.tick(&settings, &stroke(play, technique, supply, phase, seed))
    }

    fn bytes(&self) -> usize {
        size_of::<Self>()
    }
}
