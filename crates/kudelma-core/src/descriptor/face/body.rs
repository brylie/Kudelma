//! What a body face draws: its outline, its words, and a bell's tones
//! (module-faces.md, The body form).

use super::StruckBar;

/// One tone of a bell, as its module plays it: a mode, or a pair of modes
/// that beat (module-faces.md, The bells form).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BodyTone {
    /// Its pitch as a ratio to the note.
    pub ratio: f32,
    /// How loud it is in the module's table, for a blow that wakes every mode
    /// alike.
    pub level: f32,
    /// For a pair, how many times a second it beats; `None` for one mode.
    pub beat: Option<f32>,
    /// For a pair, the upper mode's level as a share of the lower's, as the
    /// module mixes them; 0 for one mode.
    pub upper: f32,
}

/// What the bells form reads from its module (module-faces.md, The bells
/// form).
#[derive(Debug, Clone, Copy)]
pub struct BodyTones {
    /// The chosen instrument's tones, lowest first, by the module's
    /// parameters: from the same tables and the same beat as its sound.
    pub tones: fn(&[f32]) -> Vec<BodyTone>,
    /// The parameter that sets how fast the pairs beat.
    pub beats: &'static str,
    /// The parameter of the mallet, which the ring at the body's edge shows.
    pub hardness: &'static str,
}

/// The words at the corner of a body face: the one thing a player most needs to
/// know now (module-faces.md, The body form).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BodyWords {
    /// A word for the value of `rings`, and that time: "Rings 720 ms". Nothing
    /// before the module has run.
    Time(&'static str),
    /// One word alone: "Growls".
    Says(&'static str),
    /// A number of something: "8 players".
    Counts(u8, &'static str),
    /// No words: the readout says what matters, as a hi-hat's "Closed".
    Nothing,
}

/// What rings on a body face: its outline, and how it swings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BodyShape {
    /// A wind player with a finite breath or a leader.
    Wind(WindDraw),
    /// A bar free at both ends, over two cords.
    Bar,
    /// A struck bar seen from the side, as its instrument makes it.
    Struck(StruckBar),
    /// A tube hung by its top.
    Tube,
    /// A bowl on its foot.
    Bowl,
    /// A tine held at one end.
    Tine,
    /// A string from its bridge, on the left, to its nut, over a body.
    String,
    /// A drum's round skin, seen from above. Its left end is the rim.
    Skin {
        /// Whether wires lie under it, as a snare drum's do.
        wires: bool,
        /// Whether a bare hand plays it, so its mallet has no stick.
        hand: bool,
    },
    /// A closed shell that a hand shakes, with beads in it.
    Shell {
        /// How many beads are drawn. They stand for many more.
        beads: u8,
        /// How large it is, in percent of the largest: 55 to 100.
        size: u8,
    },
    /// The part of a string next to its bridge, with the bows that cross it.
    Bowed {
        /// How many bows cross it. None is a string that the hand plucks.
        bows: u8,
        /// How hard a bow presses, in percent of what the string bears.
        weight: u8,
        /// Whether a bow has ends, and turns there.
        turns: bool,
    },
    /// A string section's six strings, one above another, the chosen one
    /// drawn whole with the bows that cross it (bowed-string.md, Face).
    Section {
        /// The instruments' names, one a row, from the top.
        rows: &'static [&'static str],
        /// The row of the instrument in use.
        chosen: u8,
        /// How many bows cross it. None is a string that the hand plucks.
        bows: u8,
        /// How hard a bow presses, in percent of what the string bears.
        weight: u8,
        /// Whether a bow has ends, and turns there.
        turns: bool,
    },
    /// Two plates on a rod, seen from the side, which a foot opens and closes.
    Plates {
        /// The gap between them, in percent of the widest: 0 is closed.
        gap: u8,
    },
}

/// Which wind instrument to draw. Each has its own moving part.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindKind {
    /// Bassoon.
    Bassoon,
    /// Bass Clarinet.
    BassClarinet,
    /// Clarinet.
    Clarinet,
    /// Duduk.
    Duduk,
    /// Flute.
    Flute,
    /// Horn.
    Horn,
    /// Oboe.
    Oboe,
    /// Ocarina.
    Ocarina,
    /// Pan Flute.
    PanFlute,
    /// Piccolo.
    Piccolo,
    /// Soprano Recorder.
    Recorder,
    /// Trombone.
    Trombone,
    /// Trumpet.
    Trumpet,
    /// Tuba.
    Tuba,
    /// Soprano Saxophone.
    SopranoSax,
    /// Alto Saxophone.
    AltoSax,
    /// Tenor Saxophone.
    TenorSax,
    /// Baritone Saxophone.
    BaritoneSax,
}

/// The extra readings on a wind body. The common readings show pressure,
/// time left and the phase of a breath (wind-instruments.md, Faces).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WindDraw {
    /// Outline and movement of this instrument.
    pub kind: WindKind,
    /// Position of the reed, finger, lips or slide.
    pub movement: &'static str,
    /// How much of the tube sounds at this pitch.
    pub length: &'static str,
    /// Words for the current state of the breath, as a choice.
    pub state: &'static str,
    /// A bend in cents, on a duduk.
    pub bend: Option<&'static str>,
}
