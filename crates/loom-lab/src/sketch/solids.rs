//! Struck and plucked solids: marimba, xylophone, vibraphone, glockenspiel,
//! tubular bells, singing bowl, kalimba, and celesta. One model, with the
//! numbers of each instrument in a [`Kind`].
//!
//! - A solid rings as a few modes. The maker of a marimba cuts an arch under
//!   each bar until the second mode is in tune with the first. A bell's and a
//!   bowl's modes stay out of tune with each other, and that is their sound.
//! - No bell or bowl is quite round, so a mode is two that are nearly alike,
//!   and they beat.
//! - Where the mallet lands sets how much each mode takes, by the shape the bar
//!   bends in. The shapes are those of a bar of even thickness, as
//!   `loom_dsp::modal` has them. An arched bar's differ a little.
//! - A thumb bends a tine and lets go. High modes take less of that than of a
//!   blow.
//! - A tube under a bar, tuned to the first mode, makes that mode louder and
//!   takes its energy sooner.
//! - The vibraphone's motor opens and shuts the tubes, so the first mode comes
//!   and goes.

use super::ring::{LN_1000, Mallet, Ring, heard, wakes};
use super::share;
use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use loom_dsp::modal::beam;
use std::f32::consts::TAU;

/// One partial of a bar.
struct Partial {
    /// Its pitch as a ratio to the first.
    ratio: f32,
    /// How loud it is for a blow that wakes every mode alike.
    level: f32,
    /// How long it rings as a share of the first.
    ring: f32,
    /// On small bars the maker cannot keep the tuning. From this pitch of the
    /// note, in hertz, the ratio slides to the second number at [`TOP`].
    slides: Option<(f32, f32)>,
    /// Whether it is two modes that beat.
    pair: bool,
}

/// Where a partial that [slides](Partial::slides) arrives, in hertz: C7, the
/// marimba's top note.
const TOP: f32 = 2093.0;

impl Partial {
    /// This partial, sliding to `ratio` from the note at `hz` up.
    const fn slides(self, hz: f32, ratio: f32) -> Self {
        Self {
            slides: Some((hz, ratio)),
            ..self
        }
    }

    /// This partial as two that beat.
    const fn pair(self) -> Self {
        Self { pair: true, ..self }
    }

    /// Its ratio on the bar that plays `hz`.
    fn ratio_at(&self, hz: f32) -> f32 {
        let Some((from, to)) = self.slides else {
            return self.ratio;
        };
        let way = ((hz / from).ln() / (TOP / from).ln()).clamp(0.0, 1.0);
        self.ratio * (to / self.ratio).powf(way)
    }
}

/// Short for [`Partial`], so a table reads as a table.
const fn p(ratio: f32, level: f32, ring: f32) -> Partial {
    Partial {
        ratio,
        level,
        ring,
        slides: None,
        pair: false,
    }
}

/// What sets a solid going.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Start {
    /// A blow at a place along a bar that is free at both ends.
    Bar,
    /// A blow where this instrument is always struck. Its levels are measured
    /// or chosen there.
    Blow,
    /// A thumb that bends a tine and lets go.
    Pluck,
}

/// The numbers of one instrument.
struct Kind {
    /// Its partials, the transverse modes of the bar first.
    partials: &'static [Partial],
    /// How fast the first mode dies, with its tube: `a + b f²`, in nepers a
    /// second. `a` is what the cords and the tube take, and `b` is the loss
    /// inside the material (A. Chaigne and V. Doutaut, *JASA* 101(1), 1997, as
    /// T. D. Rossing, *Acoust. Sci. & Tech.* 22(3), 2001, tells it).
    loss: [f32; 2],
    /// What sets it going.
    start: Start,
    /// How long the softest and the hardest mallet touch the bar at 440 Hz, in
    /// seconds, for a full blow.
    touch: [f32; 2],
    /// How much longer the first mode would ring with no tube under it, and how
    /// much softer it would be.
    tube: [f32; 2],
    /// How fast a damper stops the bar when the key is let go, in seconds, for
    /// an instrument that has one.
    damper: Option<f32>,
    /// The mallet it is usually played with, from 0 to 100.
    hardness: f32,
}

/// How fast a mallet's touch gets shorter with pitch. The bar itself hardly
/// changes it. Players do: they take harder mallets for higher bars, as a soft
/// one cannot wake them at all.
const TOUCH_FALLS: f32 = 0.8;

/// How the touch follows the speed of the blow, for a contact that stiffens as
/// Hertz found for two round bodies: with the speed to this power.
const HERTZ: f32 = -0.2;

/// The loudness every note is brought to at full strength, as an amplitude.
const LOUD: f32 = 0.16;

/// How long the ear adds up a short sound, in seconds.
const LOUDNESS_SECONDS: f32 = 0.2;

/// The most one note's first moments may reach.
const MOST: f32 = 0.5;

/// The place along the bar that a note is played at unless it is moved, as a
/// share of the length from one end.
const USUAL_PLACE: f32 = 0.42;

// The ratios of the marimba and the xylophone are one measured bar of each (J.
// Woodhouse, *Euphonics*, section 3.3). How the marimba's slide on small bars is
// from T. D. Rossing, J. Yoo, and A. Morrison, *Acoust. Sci. & Tech.* 25(6),
// 2004. That mode 2 rings a quarter as long as mode 1 and mode 3 a tenth is from
// I. Bork, *Applied Acoustics* 46, 1995, as others quote it. The tube's effect
// on the ring is from F. Soares and others, *Tecniacústica*, 2022, at a middle
// distance from the bar. How loud each mode sounds, what the tube adds, and the
// mallets' times are our own round numbers, set by measuring in the lab. Nobody
// has judged them by ear yet.

const MARIMBA: Kind = Kind {
    partials: &[
        p(1.0, 1.0, 1.0),
        p(3.92, 0.5, 0.25).slides(740.0, 2.5),
        p(9.24, 0.3, 0.1).slides(262.0, 4.5),
        p(16.27, 0.2, 0.06).slides(131.0, 6.0),
        p(24.22, 0.12, 0.04),
    ],
    loss: [4.0, 9.0e-6],
    start: Start::Bar,
    touch: [0.003, 0.0003],
    tube: [2.0, 0.35],
    damper: None,
    hardness: 50.0,
};

const XYLOPHONE: Kind = Kind {
    partials: &[
        p(1.0, 1.0, 1.0),
        p(3.0, 0.7, 0.5),
        p(6.16, 0.5, 0.25),
        p(10.29, 0.35, 0.12),
        p(14.01, 0.2, 0.08),
        p(19.66, 0.12, 0.06),
    ],
    loss: [9.0, 5.0e-6],
    start: Start::Bar,
    touch: [0.0015, 0.0002],
    tube: [2.0, 0.4],
    damper: None,
    hardness: 60.0,
};

const VIBRAPHONE: Kind = Kind {
    // Its second mode is in tune at two octaves, and C4 falls by 1.2 nepers a
    // second (Wang and others, *ICSV* 19, 2012). The higher ratios are the
    // marimba's, as both bars are cut to 1 : 4 : 10.
    partials: &[
        p(1.0, 1.0, 1.0),
        p(4.0, 0.4, 0.4),
        p(9.9, 0.25, 0.15),
        p(16.3, 0.12, 0.08),
    ],
    loss: [1.18, 2.5e-7],
    start: Start::Bar,
    touch: [0.003, 0.0003],
    tube: [2.0, 0.35],
    damper: Some(0.18),
    hardness: 45.0,
};

const GLOCKENSPIEL: Kind = Kind {
    // Flat steel bars: the ratios of a bar of even thickness (P. M. Morse,
    // *Vibration and Sound*, 1948). No measured decay was found.
    partials: &[
        p(1.0, 1.0, 1.0),
        p(2.76, 0.5, 0.5),
        p(5.4, 0.4, 0.3),
        p(8.93, 0.3, 0.2),
        p(13.34, 0.2, 0.12),
    ],
    loss: [0.8, 8.0e-8],
    start: Start::Bar,
    touch: [0.0012, 0.00028],
    tube: [1.0, 1.0],
    damper: None,
    hardness: 60.0,
};

/// The measured mean of 233 church tubes (W. A. Hibbert, "Tubular bells", 2022),
/// as ratios to the pitch that is heard, an octave below the fourth mode. The
/// levels follow one tube, where the fifth mode is strongest and the first two
/// are hardly there (W. A. Hibbert, "Modes of vibration of a tubular bell",
/// 2024). No measured orchestral chime and no decay was found.
const TUBULAR_BELLS: Kind = Kind {
    partials: &[
        p(0.24, 0.03, 1.3),
        p(0.65, 0.06, 1.2),
        p(1.25, 0.25, 1.1),
        p(2.0, 0.8, 1.0).pair(),
        p(2.88, 1.0, 0.8).pair(),
        p(3.86, 0.7, 0.6).pair(),
        p(4.93, 0.5, 0.45).pair(),
        p(6.08, 0.35, 0.35).pair(),
        p(7.3, 0.25, 0.28).pair(),
        p(8.62, 0.18, 0.22).pair(),
    ],
    loss: [0.75, 5.0e-7],
    start: Start::Blow,
    touch: [0.0016, 0.0003],
    tube: [1.0, 1.0],
    damper: Some(0.35),
    hardness: 50.0,
};

/// One measured bowl (A. Gołaś and R. Filipek, *Archives of Acoustics* 41(1),
/// 2016, table 2). No measured decay was found.
const SINGING_BOWL: Kind = Kind {
    partials: &[
        p(1.0, 1.0, 1.0).pair(),
        p(2.82, 0.8, 0.5).pair(),
        p(5.19, 0.5, 0.25).pair(),
        p(7.92, 0.3, 0.13).pair(),
        p(10.94, 0.2, 0.08).pair(),
    ],
    loss: [0.25, 1.5e-6],
    start: Start::Blow,
    touch: [0.005, 0.0008],
    tube: [1.0, 1.0],
    damper: None,
    hardness: 35.0,
};

/// The second partial is the mean of five tines (D. Chapman, *Canadian
/// Acoustics* 34(3), 2006, table 1), and the third is theory's for a tine held
/// at one end, lowered as much as the second is. The ring is read from his
/// figure 2.
const KALIMBA: Kind = Kind {
    partials: &[p(1.0, 1.0, 1.0), p(5.63, 1.2, 0.3), p(15.8, 1.0, 0.1)],
    loss: [4.3, 6.5e-6],
    start: Start::Pluck,
    touch: [0.003, 0.0003],
    tube: [1.0, 1.0],
    damper: None,
    hardness: 50.0,
};

/// Steel plates like a glockenspiel's (C. Gough, "Musical Acoustics", *Springer
/// Handbook of Acoustics*, 2007, from a measured C6 bar), each over a wooden box
/// that favours the first mode, with felt hammers. No measured celesta was
/// found, so its levels and ring are our own round numbers.
const CELESTA: Kind = Kind {
    partials: &[
        p(1.0, 1.0, 1.0),
        p(2.71, 0.25, 0.5),
        p(5.15, 0.12, 0.3),
        p(8.43, 0.06, 0.2),
    ],
    loss: [1.6, 4.0e-7],
    start: Start::Blow,
    touch: [0.003, 0.0004],
    tube: [1.0, 1.0],
    damper: Some(0.15),
    hardness: 45.0,
};

/// The method behind every bar.
const SOURCE: &str = "Modal synthesis (J. M. Adrien, 1991) of a tuned bar: modes and losses from T. D. Rossing, Acoust. Sci. & Tech. 22(3), 2001, and 25(6), 2004; contact from H. Hertz, 1882";

/// The first three controls, which every solid has.
const fn controls(hardness: f32) -> [Control; 3] {
    [
        Control::new("hardness", "Mallet hardness", "%", [0.0, 100.0], hardness),
        Control::new("ring", "Ring", "x", [0.2, 3.0], 1.0).ratio(),
        Control::new("mute", "Mallet left on it", "%", [0.0, 100.0], 0.0),
    ]
}

/// Where a bar is struck.
const PLACE: Control = Control::new("place", "Distance from the end", "%", [2.0, 50.0], 100.0 * USUAL_PLACE);
/// How far the tube under a bar is open.
const TUBE: Control = Control::new("tube", "Tube", "%", [0.0, 100.0], 100.0);

/// A bar's controls: place and tube come after the first three.
const fn bar(hardness: f32) -> [Control; 5] {
    let [a, b, c] = controls(hardness);
    [a, b, c, PLACE, TUBE]
}

/// A bell's or a bowl's: how fast its pairs beat comes after the first three.
const fn bell(hardness: f32, beats: f32) -> [Control; 4] {
    let [a, b, c] = controls(hardness);
    [a, b, c, Control::new("beats", "Beats", "Hz", [0.0, 4.0], beats)]
}

const MARIMBA_CONTROLS: [Control; 5] = bar(MARIMBA.hardness);
const XYLOPHONE_CONTROLS: [Control; 5] = bar(XYLOPHONE.hardness);
const VIBRAPHONE_CONTROLS: [Control; 7] = {
    let [a, b, c, d, e] = bar(VIBRAPHONE.hardness);
    let speed = Control::new("motor", "Motor speed", "Hz", [0.5, 10.0], 5.0).ratio();
    [
        a,
        b,
        c,
        d,
        e,
        speed,
        Control::new("tremolo", "Tremolo", "%", [0.0, 100.0], 0.0),
    ]
};
const GLOCKENSPIEL_CONTROLS: [Control; 4] = {
    let [a, b, c] = controls(GLOCKENSPIEL.hardness);
    [a, b, c, PLACE]
};
const TUBULAR_BELLS_CONTROLS: [Control; 4] = bell(TUBULAR_BELLS.hardness, 1.0);
const SINGING_BOWL_CONTROLS: [Control; 4] = bell(SINGING_BOWL.hardness, 1.2);
const KALIMBA_CONTROLS: [Control; 3] = {
    let [a, b, c] = controls(KALIMBA.hardness);
    let a = Control {
        name: "Thumb (0 % is flesh, 100 % is nail)",
        ..a
    };
    let c = Control {
        name: "Thumb left on it",
        ..c
    };
    [a, b, c]
};
const CELESTA_CONTROLS: [Control; 3] = controls(CELESTA.hardness);

/// One line of the catalogue.
macro_rules! entry {
    ($id:literal, $name:literal, $pitches:expr, $controls:ident, $kind:ident) => {
        entry!($id, $name, $pitches, $controls, $kind, 1.0, SOURCE)
    };
    ($id:literal, $name:literal, $pitches:expr, $controls:ident, $kind:ident, $tuned:expr, $source:expr) => {
        Entry {
            id: $id,
            name: $name,
            sketch: true,
            source: $source,
            struck: true,
            pitches: &$pitches,
            tuned: Tuned::Partial($tuned),
            controls: &$controls,
            make: |rate| make(&$kind, rate),
        }
    };
}

/// The marimba's line in the catalogue. Its notes go from C2 to C7.
pub const MARIMBA_ENTRY: Entry = entry!(
    "marimba",
    "Marimba",
    [65.41, 130.81, 261.63, 523.25, 1046.5, 2093.0],
    MARIMBA_CONTROLS,
    MARIMBA
);
/// The xylophone's: F4 to C8.
pub const XYLOPHONE_ENTRY: Entry = entry!(
    "xylophone",
    "Xylophone",
    [349.23, 698.46, 1396.9, 2793.8, 4186.0],
    XYLOPHONE_CONTROLS,
    XYLOPHONE
);
/// The vibraphone's: F3 to F6.
pub const VIBRAPHONE_ENTRY: Entry = entry!(
    "vibraphone",
    "Vibraphone",
    [174.61, 349.23, 698.46, 1396.9],
    VIBRAPHONE_CONTROLS,
    VIBRAPHONE
);
/// The glockenspiel's: G5 to C8.
pub const GLOCKENSPIEL_ENTRY: Entry = entry!(
    "glockenspiel",
    "Glockenspiel",
    [783.99, 1567.98, 3135.96, 4186.0],
    GLOCKENSPIEL_CONTROLS,
    GLOCKENSPIEL
);

/// The tubular bells': C4 to F5. The pitch that is heard is an octave below the
/// fourth mode, and no mode is there.
pub const TUBULAR_BELLS_ENTRY: Entry = entry!(
    "tubular-bells",
    "Tubular bells",
    [261.63, 392.0, 523.25, 698.46],
    TUBULAR_BELLS_CONTROLS,
    TUBULAR_BELLS,
    2.0,
    "Modal synthesis (J. M. Adrien, 1991) with the mean partials of 233 measured tubes: W. A. Hibbert, Tubular bells, 2022"
);
/// The singing bowl's, over the sizes that were measured.
pub const SINGING_BOWL_ENTRY: Entry = entry!(
    "singing-bowl",
    "Singing bowl",
    [82.41, 130.81, 196.0, 293.66, 440.0],
    SINGING_BOWL_CONTROLS,
    SINGING_BOWL,
    1.0,
    "Modal synthesis (J. M. Adrien, 1991) with the partials of a measured bowl: A. Golas and R. Filipek, Archives of Acoustics 41(1), 2016; beating pairs: D. Terwagne and J. W. M. Bush, Nonlinearity 24, 2011"
);
/// The kalimba's: G3 to C6.
pub const KALIMBA_ENTRY: Entry = entry!(
    "kalimba",
    "Kalimba",
    [196.0, 392.0, 587.33, 1046.5],
    KALIMBA_CONTROLS,
    KALIMBA,
    1.0,
    "Modal synthesis (J. M. Adrien, 1991) with measured tines: D. Chapman, Canadian Acoustics 34(3), 2006"
);
/// The celesta's: C4 to C8.
pub const CELESTA_ENTRY: Entry = entry!(
    "celesta",
    "Celesta",
    [261.63, 523.25, 1046.5, 2093.0, 4186.0],
    CELESTA_CONTROLS,
    CELESTA,
    1.0,
    "Modal synthesis (J. M. Adrien, 1991) with the partials of a measured steel bar: C. Gough, Springer Handbook of Acoustics, 2007, ch. 15"
);

/// The free bar's roots for its first transverse modes (P. M. Morse,
/// *Vibration and Sound*, 1948), as in `loom_dsp::modal`.
const BETA: [f64; 8] = [
    4.730_040_744_862_704,
    7.853_204_624_095_838,
    10.995_607_838_001_67,
    14.137_165_491_257_46,
    17.278_759_657_399_48,
    20.420_352_245_626_06,
    23.561_944_902_040_46,
    26.703_537_555_508_19,
];

/// How much mode `k` moves at `place`, from 0 at the end of the bar to 0.5 in
/// its middle. 1 is the end, which moves most.
fn moves(k: usize, place: f32) -> f32 {
    (beam(BETA[k], f64::from(place)) / 2.0) as f32
}

/// The most modes a solid has: each partial may be two.
const MODES: usize = 17;

/// How loud the second mode of a pair is beside the first. Two alike would
/// cancel to silence at each beat, which no real bowl does.
const SECOND: f32 = 0.6;

/// One solid.
struct Solid<const N: usize> {
    kind: &'static Kind,
    rate: f32,
    ring: Ring<N>,
    mallet: Mallet,
    hz: f32,
    /// The pitch, ring, tube, and beats the modes are tuned to.
    made: Option<[f32; 4]>,
    /// What a mallet or a thumb that stays, and the damper, leave in each
    /// sample.
    held: f32,
    let_go: f32,
    /// The motor's turn, from 0 to 1.
    turn: f32,
    /// The gain of the first mode with the tube open. The tubes make only this
    /// mode louder, so only it follows the motor.
    first: f32,
    wait: u32,
}

/// Samples between two looks at what has changed.
const LOOK: u32 = 32;

/// Makes one solid with as many modes as its partials need.
fn make(kind: &'static Kind, rate: f32) -> Box<dyn Instrument> {
    let modes = kind
        .partials
        .iter()
        .map(|partial| 1 + usize::from(partial.pair))
        .sum::<usize>();
    if modes <= 8 {
        Box::new(Solid::<8>::new(kind, rate))
    } else {
        Box::new(Solid::<MODES>::new(kind, rate))
    }
}

impl<const N: usize> Solid<N> {
    /// A solid at rest.
    fn new(kind: &'static Kind, rate: f32) -> Self {
        Self {
            kind,
            rate,
            ring: Ring::new(rate),
            mallet: Mallet::new(),
            hz: 440.0,
            made: None,
            held: 1.0,
            let_go: kind.damper.map_or(1.0, |seconds| (-LN_1000 / (seconds * rate)).exp()),
            turn: 0.0,
            first: 0.0,
            wait: 0,
        }
    }

    /// How long a mallet touches the solid, in seconds, for a full blow.
    fn touch(&self, hardness: f32) -> f32 {
        let [soft, hard] = self.kind.touch;
        soft * (hard / soft).powf(share(hardness)) * (self.hz / 440.0).powf(-TOUCH_FALLS)
    }

    /// How much of a push partial `k` takes at `place`.
    fn takes(&self, k: usize, place: f32) -> f32 {
        match self.kind.start {
            Start::Bar => moves(k, place),
            Start::Blow => 1.0,
            // A bent tine lets go of a place, not of a speed, so a mode takes
            // less the faster it swings.
            Start::Pluck => 1.0 / self.kind.partials[k].ratio,
        }
    }

    /// Whether partial `k` is low enough to play. One that 44.1 kHz could not
    /// hold is left out at every rate.
    fn plays(&self, hz: f32) -> bool {
        hz < 0.45 * self.rate.min(44_100.0)
    }

    /// What brings this note to [`LOUD`]: from the level as the ear adds it up
    /// over a fifth of a second, struck at the usual place with the usual
    /// mallet.
    fn even(&self, decay: f32) -> f32 {
        let touch = self.touch(self.kind.hardness);
        let (mut loud, mut most) = (0.0, 0.0);
        for (k, partial) in self.kind.partials.iter().enumerate() {
            let hz = self.hz * partial.ratio_at(self.hz);
            if !self.plays(hz) {
                continue;
            }
            let height = partial.level * self.takes(k, USUAL_PLACE).abs() * wakes(hz, touch);
            let falls = 2.0 * LN_1000 / (decay * partial.ring);
            let time = (1.0 - (-falls * LOUDNESS_SECONDS).exp()) / (falls * LOUDNESS_SECONDS);
            loud += (height * heard(hz)).powi(2) * time;
            most += height;
        }
        (LOUD / loud.sqrt()).min(MOST / most)
    }

    /// Tunes the modes when the note or a setting is new.
    fn tune(&mut self, [ring, tube, beats]: [f32; 3]) {
        let wanted = Some([self.hz, ring, tube, beats]);
        if self.made == wanted {
            return;
        }
        self.made = wanted;
        let kind = self.kind;
        let [outside, inside] = kind.loss;
        let decay = LN_1000 / (outside + inside * self.hz * self.hz);
        let even = self.even(decay);
        let tube = share(tube);
        let mut mode = 0;
        for (k, partial) in kind.partials.iter().enumerate() {
            let hz = self.hz * partial.ratio_at(self.hz);
            let (mut seconds, mut gain) = (decay * ring * partial.ring, partial.level * even);
            if k == 0 {
                let longer = kind.tube[0];
                seconds *= longer + (1.0 - longer) * tube;
            }
            if !self.plays(hz) {
                gain = 0.0;
            }
            if partial.pair {
                // The louder one is the pitch, as the ear takes the stronger
                // of two tones that beat.
                // A higher pair is further apart, as a tube's are.
                let apart = beats * (partial.ratio / kind.partials[0].ratio.max(1.0)).sqrt();
                let gain = gain / (1.0 + SECOND);
                self.ring.set(mode, hz, seconds, gain);
                self.ring.set(mode + 1, hz + apart, seconds, gain * SECOND);
                mode += 2;
            } else {
                self.ring.set(mode, hz, seconds, gain);
                mode += 1;
            }
        }
        self.first = self.ring.gain(0);
    }

    /// Sets how much each mode takes of the blow that lands at `place`.
    fn aim(&mut self, place: f32) {
        let mut mode = 0;
        for (k, partial) in self.kind.partials.iter().enumerate() {
            for _ in 0..=usize::from(partial.pair) {
                self.ring.take(mode, self.takes(k, place));
                mode += 1;
            }
        }
    }
}

impl<const N: usize> Instrument for Solid<N> {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        let [hardness, ring, mute] = play.settings();
        if play.strike {
            // A solid keeps its pitch until the next strike.
            if self.hz != play.hz {
                self.ring.stop();
                self.hz = play.hz;
            }
            self.wait = 0;
        }
        let other = |i: usize, usual: f32| play.controls.get(i).copied().unwrap_or(usual);
        let bar = self.kind.start == Start::Bar;
        if self.wait == 0 {
            self.wait = LOOK;
            let (tube, beats) = if bar {
                (other(4, 100.0), 0.0)
            } else {
                (100.0, other(3, 0.0))
            };
            self.tune([ring, tube, beats]);
            self.ring.rest();
            // A mallet pressed on it stops it within this time.
            let pressed = 3.0 * (0.04f32 / 3.0).powf(share(mute));
            self.held = if mute > 0.0 {
                (-LN_1000 / (pressed * self.rate)).exp()
            } else {
                1.0
            };
        }
        self.wait -= 1;
        if play.strike {
            self.aim(share(if bar { other(3, 100.0 * USUAL_PLACE) } else { 0.0 }));
            let speed = play.velocity.max(0.01);
            self.mallet
                .strike(self.touch(hardness) * speed.powf(HERTZ), play.velocity, self.rate);
        }
        if let [_, _, _, _, tube, rest @ ..] = play.controls {
            // In every sample, so that a tube that opens makes no click.
            let softer = self.kind.tube[1];
            let mut open = softer + (1.0 - softer) * share(*tube);
            if let [motor, tremolo] = rest {
                self.turn = (self.turn + motor / self.rate).fract();
                open *= 1.0 - 0.9 * share(*tremolo) * (0.5 - 0.5 * (TAU * self.turn).cos());
            }
            self.ring.louder(0, self.first * open);
        }
        let (push, keep) = self.mallet.tick();
        let free = if play.gate {
            self.held
        } else {
            self.held.min(self.let_go)
        };
        self.ring.tick(push, keep * free)
    }

    fn bytes(&self) -> usize {
        size_of::<Self>()
    }
}

#[cfg(test)]
mod tests;
