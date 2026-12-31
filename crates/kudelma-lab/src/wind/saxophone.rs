//! Four saxophones in the lab. Keep the scene controls in their original units.

use super::{PHASE, SUPPLY, TECHNIQUE, stroke};
use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use kudelma_dsp::wind::saxophone::{Alto, Baritone, Settings, Soprano, Tenor};

/// Tenor saxophone in B flat, sounding A flat 2 to E5.
pub const ENTRY: Entry = Entry {
    id: "tenor-sax",
    name: "Tenor saxophone",
    sketch: false,
    source: "Reed valve, N. H. Fletcher (1999), section 6. Conical reed pressure, J. P. Dalmont, J. Gilbert and J. Kergomard (2000)",
    struck: false,
    pitches: &[103.83, 130.81, 164.81, 220.0, 261.63, 329.63, 440.0, 523.25, 659.26],
    tuned: Tuned::Repeats,
    controls: &[
        Control::new("breath", "Pressure", "%", [0.0, 110.0], 54.0),
        Control::new("opening", "Reed opening", "%", [15.0, 85.0], 50.0),
        Control::new("lip", "Lower the jaw", "%", [0.0, 100.0], 0.0),
        Control::new("subtone", "Subtone", "%", [0.0, 100.0], 0.0),
        Control::new("growl", "Hum into the mouthpiece", "%", [0.0, 100.0], 0.0),
        Control::new("vibrato", "Jaw vibrato", "cent", [0.0, 35.0], 0.0),
        TECHNIQUE,
        SUPPLY,
        PHASE,
        crate::instrument::SEED,
    ],
    make: |rate| Box::new(Tenor::new(rate)),
};

/// Soprano saxophone in B flat, sounding A flat 3 to E6.
pub const SOPRANO: Entry = Entry {
    id: "soprano-sax",
    name: "Soprano saxophone",
    pitches: &[207.65, 261.63, 329.63, 440.0, 523.25, 659.26, 880.0, 1046.5, 1318.51],
    make: |rate| Box::new(Soprano::new(rate)),
    ..ENTRY
};

/// Alto saxophone in E flat, sounding D flat 3 to A5.
pub const ALTO: Entry = Entry {
    id: "alto-sax",
    name: "Alto saxophone",
    pitches: &[138.59, 164.81, 220.0, 261.63, 329.63, 440.0, 523.25, 659.26, 880.0],
    make: |rate| Box::new(Alto::new(rate)),
    ..ENTRY
};

/// Baritone saxophone in E flat with a low A key, sounding C2 to A4.
pub const BARITONE: Entry = Entry {
    id: "baritone-sax",
    name: "Baritone saxophone",
    pitches: &[65.41, 82.41, 110.0, 146.83, 196.0, 261.63, 329.63, 392.0, 440.0],
    make: |rate| Box::new(Baritone::new(rate)),
    ..ENTRY
};

/// Scene units are percentages and cents, just as on the lab sliders.
macro_rules! in_lab {
    ($kind:ident) => {
        impl Instrument for $kind {
            #[inline]
            fn tick(&mut self, play: &Play<'_>) -> f32 {
                let [
                    breath,
                    opening,
                    lip,
                    subtone,
                    growl,
                    vibrato,
                    technique,
                    supply,
                    phase,
                    seed,
                ] = play.settings();
                let settings = Settings {
                    pressure: breath / 100.0,
                    reed_opening: opening / 100.0,
                    jaw_drop: lip / 100.0,
                    subtone: subtone / 100.0,
                    growl: growl / 100.0,
                    jaw_vibrato: vibrato,
                };
                self.tick(&settings, &stroke(play, technique, supply, phase, seed))
            }

            fn bytes(&self) -> usize {
                size_of::<Self>()
            }
        }
    };
}

in_lab!(Soprano);
in_lab!(Alto);
in_lab!(Tenor);
in_lab!(Baritone);
