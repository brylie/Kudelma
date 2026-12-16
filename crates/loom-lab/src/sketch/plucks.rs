//! Plucked strings with a body: nylon-string guitar, harp, steel-string guitar,
//! lute, koto, and kora. One model, with the numbers of each instrument in a
//! `Kind`.
//!
//! - **The string** is `Wire`. How long each partial rings is worked out from
//!   the string itself: its tension, its stiffness, and three losses, to the
//!   air, inside the string, and from bending (J. Woodhouse, *Acta Acustica*
//!   90, 2004, pp. 928 and 945, equation 8).
//! - **Two directions.** A string swings towards the body and along it. The two
//!   differ a little in pitch and in loss, so a note beats slowly and its end
//!   rings longer (G. Weinreich, *JASA* 62(6), 1977).
//! - **The pluck.** A string pulled aside at one place and let go sends a wave
//!   that pushes the bridge with a rectangle, as long as the place is far from
//!   the bridge. A wide, soft finger lets go slowly and rounds its corners (D.
//!   Chadefaux and others, *JASA* 131(1), 2012).
//! - **The finger** lands on the string first and stops what rings there.
//! - **The body comes before the string.** String and body both answer in
//!   proportion to what drives them, so their order may be changed. The pluck
//!   goes through the body's answer first, and what comes out plucks the
//!   string. The string's own wave is the sound, and nothing is worked out
//!   after it. This is commuted synthesis (J. O. Smith, *ICMC*, 1993; US patent
//!   5,500,486, filed in 1993 and expired).
//! - **The body's answer** is a sum of ringing sines: the measured low ones,
//!   then many that lie as a drawn lot, as a body's higher ones do (Woodhouse,
//!   2004).

use super::ring::{LN_1000, Ring, heard};
use super::string::{FEWEST, Loop, Make, Wire};
use super::{Steady, per_sample, share};
use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use loom_dsp::noise::next_white;
use std::f32::consts::{PI, TAU};

/// One open string.
struct Open {
    /// Its pitch, in hertz.
    hz: f32,
    /// Its sounding length, in metres.
    length: f32,
    /// How hard it is pulled, in newtons.
    tension: f32,
    /// How stiff it is against bending, in millionths of N m².
    stiff: f32,
    /// What it loses: inside itself, in hundred-thousandths; by bending, in
    /// hundredths; and to the air, a second.
    loses: [f32; 3],
}

/// Short for [`Open`], so a table reads as a table.
const fn o(hz: f32, length: f32, tension: f32, stiff: f32, loses: [f32; 3]) -> Open {
    Open {
        hz,
        length,
        tension,
        stiff,
        loses,
    }
}

/// A mode of a body: its pitch in hertz, how sharply it rings (Q), and its
/// level beside the higher ones.
type BodyMode = (f32, f32, f32);

/// How many modes a body has.
const BODY: usize = 24;

/// The numbers of one instrument.
struct Kind {
    /// Its strings, the lowest first.
    strings: &'static [Open],
    /// Whether a finger stops the string to make a higher note on it. If not,
    /// there is a string for each note, and the numbers lie between two of the
    /// table's.
    stopped: bool,
    body: &'static [BodyMode],
    /// Where the body's higher modes end, in hertz.
    top: f32,
    /// How fast the softest and the hardest pluck let go of a string at 330 Hz,
    /// as a time constant in seconds.
    lets_go: [f32; 2],
    /// The pluck it is usually played with, from 0 to 100, and its usual place
    /// as a percentage of the string's length from the bridge.
    usual: [f32; 2],
    /// Whether a note rings on when its key is let go.
    rings_on: bool,
}

/// The strings of a nylon-string guitar, all measured by J. Woodhouse, *Acta
/// Acustica* 90, 2004, p. 945, table 1 and its errata.
const NYLON: [Open; 6] = [
    o(82.41, 0.65, 71.6, 57.0, [2.0, 2.0, 1.2]),
    o(110.0, 0.65, 73.9, 40.0, [7.0, 2.5, 0.9]),
    o(146.83, 0.65, 71.2, 51.0, [5.0, 2.0, 1.2]),
    o(196.0, 0.65, 58.3, 310.0, [14.0, 2.0, 1.7]),
    o(246.94, 0.65, 53.4, 160.0, [40.0, 2.0, 1.2]),
    o(329.63, 0.65, 70.3, 130.0, [40.0, 2.4, 1.5]),
];

/// The three lowest modes are measured on one guitar (Woodhouse, 2004). The
/// next three are another's (R. Mores, *DAGA*, 2021).
const GUITAR: Kind = Kind {
    strings: &NYLON,
    stopped: true,
    body: &[
        (91.0, 25.0, 2.0),
        (205.0, 47.0, 2.5),
        (225.0, 59.0, 2.0),
        (277.0, 35.0, 1.2),
        (317.0, 35.0, 1.0),
        (408.0, 35.0, 1.5),
    ],
    top: 6000.0,
    lets_go: [0.0003, 0.000015],
    usual: [50.0, 18.0],
    rings_on: false,
};

/// Lengths, tensions, and widths of four gut strings are measured (D. Chadefaux
/// and others, *JASA* 131(1), 2012). Their stiffness takes gut's as 6 GPa (E.
/// Jansson, *Acoustics for Violin and Guitar Makers*, 2002). The first and the
/// last string are drawn on from those, and the losses are the nylon guitar's,
/// as no measured ones were found. The body's modes are measured (J.-L. Le
/// Carrou and others, *Acta Acustica* 93, 2007).
const HARP: Kind = Kind {
    strings: &[
        o(65.41, 1.45, 330.0, 9000.0, [10.0, 2.0, 1.0]),
        o(138.59, 0.975, 260.0, 4350.0, [14.0, 2.0, 1.2]),
        o(277.18, 0.542, 168.0, 894.0, [20.0, 2.0, 1.4]),
        o(554.37, 0.31, 129.0, 319.0, [30.0, 2.0, 1.6]),
        o(1108.7, 0.176, 86.0, 70.7, [40.0, 2.2, 2.0]),
        o(3136.0, 0.07, 60.0, 20.0, [40.0, 2.2, 3.0]),
    ],
    stopped: false,
    body: &[
        (54.8, 9.0, 1.0),
        (80.9, 10.0, 1.2),
        (123.4, 20.0, 1.5),
        (152.2, 22.0, 2.0),
        (161.9, 56.0, 1.5),
        (168.5, 36.0, 2.0),
    ],
    top: 6000.0,
    lets_go: [0.0001, 0.00001],
    usual: [45.0, 37.0],
    rings_on: true,
};

/// Plain strings as a piano maker would work them out: steel of 200 GPa, of the
/// usual light widths. The wound ones bend on their core. The losses are small
/// and our own, as no measured ones were found. The body's modes are one
/// large guitar's (D. A. Russell, "Hummingbird", Penn State).
const STEEL: Kind = Kind {
    strings: &[
        o(82.41, 0.645, 116.0, 600.0, [8.0, 0.4, 1.0]),
        o(110.0, 0.645, 133.0, 450.0, [8.0, 0.4, 1.0]),
        o(146.83, 0.645, 135.0, 300.0, [8.0, 0.4, 1.0]),
        o(196.0, 0.645, 132.0, 180.0, [8.0, 0.4, 1.0]),
        o(246.94, 0.645, 102.0, 338.0, [8.0, 0.3, 1.1]),
        o(329.63, 0.645, 104.0, 107.0, [8.0, 0.3, 1.2]),
    ],
    stopped: true,
    body: &[
        (103.0, 25.0, 2.0),
        (188.0, 35.0, 2.0),
        (202.0, 35.0, 1.5),
        (223.0, 35.0, 1.2),
        (262.0, 35.0, 1.0),
        (315.0, 35.0, 1.0),
        (385.0, 35.0, 1.2),
        (481.0, 35.0, 1.0),
        (749.0, 35.0, 1.0),
    ],
    top: 9000.0,
    lets_go: [0.00015, 0.00001],
    usual: [60.0, 16.0],
    rings_on: false,
};

/// Short, light gut strings on a thin round body. No measured lute was found:
/// the strings are gut of a usual size and the body's modes are our own.
const LUTE: Kind = Kind {
    strings: &[
        o(98.0, 0.6, 32.0, 120.0, [20.0, 2.5, 1.6]),
        o(130.81, 0.6, 32.0, 90.0, [20.0, 2.5, 1.7]),
        o(174.61, 0.6, 32.0, 140.0, [30.0, 2.5, 1.8]),
        o(220.0, 0.6, 33.0, 95.0, [35.0, 2.5, 1.9]),
        o(293.66, 0.6, 35.0, 34.0, [40.0, 2.5, 2.1]),
        o(392.0, 0.6, 38.0, 13.0, [40.0, 2.5, 2.3]),
    ],
    stopped: true,
    body: &[
        (132.0, 18.0, 1.6),
        (262.0, 22.0, 2.0),
        (365.0, 25.0, 1.5),
        (470.0, 25.0, 1.5),
        (610.0, 25.0, 1.2),
    ],
    top: 7000.0,
    lets_go: [0.00022, 0.000015],
    usual: [45.0, 13.0],
    rings_on: false,
};

/// Thirteen strings of one width over movable bridges, so a higher note is a
/// shorter string. Two low modes are measured (A. K. Coaldrake, *ICA*, 2019).
/// The tension and the losses were not found, and are our own round numbers.
const KOTO: Kind = Kind {
    strings: &[
        o(146.83, 1.45, 150.0, 260.0, [25.0, 1.5, 0.9]),
        o(293.66, 0.75, 150.0, 260.0, [25.0, 1.5, 1.0]),
        o(880.0, 0.25, 150.0, 260.0, [30.0, 1.5, 1.5]),
    ],
    stopped: false,
    body: &[
        (84.5, 18.0, 1.0),
        (99.5, 20.0, 1.5),
        (190.0, 25.0, 1.5),
        (330.0, 25.0, 1.5),
        (520.0, 25.0, 1.2),
    ],
    top: 8000.0,
    lets_go: [0.0001, 0.00001],
    usual: [60.0, 9.0],
    rings_on: true,
};

/// Nylon line over a bridge that stands on the skin of a large calabash. No
/// measured kora was found: the strings are nylon of a usual size, and the
/// skin's and the shell's modes are our own.
const KORA: Kind = Kind {
    strings: &[
        o(87.31, 1.0, 90.0, 500.0, [25.0, 2.2, 1.4]),
        o(174.61, 0.75, 70.0, 200.0, [30.0, 2.2, 1.6]),
        o(349.23, 0.5, 60.0, 70.0, [40.0, 2.2, 2.0]),
        o(880.0, 0.25, 45.0, 20.0, [40.0, 2.2, 3.0]),
    ],
    stopped: false,
    body: &[
        (112.0, 9.0, 2.0),
        (196.0, 10.0, 2.0),
        (300.0, 12.0, 1.5),
        (415.0, 14.0, 1.3),
        (540.0, 15.0, 1.2),
    ],
    top: 5000.0,
    lets_go: [0.00022, 0.000012],
    usual: [60.0, 25.0],
    rings_on: true,
};

/// The controls of every plucked string.
const fn controls(kind: &Kind) -> [Control; 7] {
    let [hardness, place] = kind.usual;
    let mut rings = Control::choice("let-ring", "Let ring", &["Off", "On"]);
    if kind.rings_on {
        rings.default = 1.0;
    }
    [
        Control::new(
            "hardness",
            "Pluck (0 % is flesh, 100 % is a pick)",
            "%",
            [0.0, 100.0],
            hardness,
        ),
        Control::new("place", "Distance from the bridge", "%", [3.0, 50.0], place),
        Control::new("ring", "Ring", "x", [0.1, 3.0], 1.0).ratio(),
        Control::new("damp", "Hand on the strings", "%", [0.0, 100.0], 0.0),
        Control::new("body", "Body", "%", [0.0, 100.0], 75.0),
        Control::choice("technique", "Technique", &["Normal", "Harmonic", "Snap"]),
        rings,
    ]
}

const GUITAR_CONTROLS: [Control; 7] = controls(&GUITAR);
const HARP_CONTROLS: [Control; 7] = controls(&HARP);
const STEEL_CONTROLS: [Control; 7] = controls(&STEEL);
const LUTE_CONTROLS: [Control; 7] = controls(&LUTE);
const KOTO_CONTROLS: [Control; 7] = controls(&KOTO);
const KORA_CONTROLS: [Control; 7] = controls(&KORA);

/// The method behind every string.
const SOURCE: &str = "Digital waveguide (K. Karplus and A. Strong, and D. A. Jaffe and J. O. Smith, Computer Music Journal 7(2), 1983) with the losses of J. Woodhouse, Acta Acustica 90, 2004, two directions after G. Weinreich, JASA 62(6), 1977, and the body's answer in the pluck (commuted synthesis, J. O. Smith, ICMC, 1993)";

/// One line of the catalogue.
macro_rules! entry {
    ($id:literal, $name:literal, $pitches:expr, $controls:ident, $kind:ident) => {
        Entry {
            id: $id,
            name: $name,
            sketch: true,
            source: SOURCE,
            struck: true,
            pitches: &$pitches,
            tuned: Tuned::Partial(1.0),
            controls: &$controls,
            make: |rate| Box::new(Plucked::new(&$kind, rate)),
        }
    };
}

/// The nylon-string guitar's line in the catalogue: E2 to B5.
pub const GUITAR_ENTRY: Entry = entry!(
    "nylon-guitar",
    "Nylon-string guitar",
    [82.41, 110.0, 146.83, 220.0, 329.63, 493.88, 987.77],
    GUITAR_CONTROLS,
    GUITAR
);
/// The harp's: C2 to G7.
pub const HARP_ENTRY: Entry = entry!(
    "harp",
    "Harp",
    [65.41, 130.81, 261.63, 523.25, 1046.5, 2093.0, 3136.0],
    HARP_CONTROLS,
    HARP
);
/// The steel-string guitar's: E2 to B5.
pub const STEEL_ENTRY: Entry = entry!(
    "steel-guitar",
    "Steel-string guitar",
    [82.41, 110.0, 146.83, 220.0, 329.63, 493.88, 987.77],
    STEEL_CONTROLS,
    STEEL
);
/// The lute's: G2 to G5.
pub const LUTE_ENTRY: Entry = entry!(
    "lute",
    "Lute",
    [98.0, 146.83, 220.0, 392.0, 783.99],
    LUTE_CONTROLS,
    LUTE
);
/// The koto's: D3 to A5.
pub const KOTO_ENTRY: Entry = entry!(
    "koto",
    "Koto",
    [146.83, 196.0, 293.66, 440.0, 880.0],
    KOTO_CONTROLS,
    KOTO
);
/// The kora's: F2 to A5.
pub const KORA_ENTRY: Entry = entry!(
    "kora",
    "Kora",
    [87.31, 130.81, 174.61, 349.23, 587.33, 880.0],
    KORA_CONTROLS,
    KORA
);

impl Kind {
    /// The string that plays `hz`: a longer one stopped by a finger, or one
    /// between two of the table's.
    fn string(&self, hz: f32) -> Open {
        let after = self.strings.partition_point(|string| string.hz <= hz * 1.001);
        let below = &self.strings[after.saturating_sub(1)];
        if self.stopped || after == 0 || after == self.strings.len() {
            return Open {
                hz,
                length: below.length * below.hz / hz,
                ..*below
            };
        }
        let above = &self.strings[after];
        let way = (hz / below.hz).ln() / (above.hz / below.hz).ln();
        let mix = |a: f32, b: f32| a * (b / a).powf(way);
        Open {
            hz,
            length: mix(below.length, above.length),
            tension: mix(below.tension, above.tension),
            stiff: mix(below.stiff, above.stiff),
            loses: std::array::from_fn(|i| mix(below.loses[i], above.loses[i])),
        }
    }
}

/// Where the last two points of the loss filter's fit lie, in hertz: the higher
/// one sets the brightness and is heard for a while, and the lower one is where
/// a low string still rings almost as long as at its pitch.
const MIDDLE_HZ: f32 = 900.0;
const HIGH_HZ: f32 = 2500.0;

impl Open {
    /// How long its partial `n` takes to fall by 60 dB, in seconds.
    fn ring(&self, n: f32) -> f32 {
        let [inside, bending, air] = self.loses;
        let stiff = self.stiff * 1e-6 * (n * PI / self.length).powi(2);
        let turn = TAU * self.hz * n;
        let loss = (self.tension * (inside * 1e-5 + air / turn) + stiff * bending * 1e-2) / (self.tension + stiff);
        2.0 * LN_1000 / (turn * loss)
    }

    /// The string for [`Loop`]. `ring` makes it ring longer, and `damp`, from 0
    /// to 1, is the hand on it, which takes the high partials most.
    fn make(&self, ring: f32, damp: f32) -> Make {
        let number = (HIGH_HZ / self.hz).round().max(FEWEST);
        let between = (MIDDLE_HZ / self.hz).round().clamp(2.0, number);
        let touched = |seconds: f32, stopped: f32| {
            if damp == 0.0 {
                seconds * ring
            } else {
                1.0 / (1.0 / (seconds * ring) + damp * damp / stopped)
            }
        };
        Make {
            hz: self.hz,
            ring: touched(self.ring(1.0), 0.3),
            // A hand stops the middle partials less than the high ones.
            middle_ring: touched(self.ring(between), 0.12),
            high_ring: touched(self.ring(number), 0.05),
            middle_hz: MIDDLE_HZ,
            high_hz: HIGH_HZ,
            stiffness: PI * PI * self.stiff * 1e-6 / (self.tension * self.length * self.length),
        }
    }
}

/// How much of the sound the body takes before any control: the string alone
/// is heard a little.
const DRY: f32 = 0.35;

/// The answer of a body, which the pluck goes through on its way to the string.
struct Body {
    ring: Ring<BODY>,
    /// Each mode, for working out its answer.
    modes: [BodyMode; BODY],
    still: Steady,
}

impl Body {
    /// A silent body.
    fn new(kind: &Kind, rate: f32) -> Self {
        let mut modes = [(0.0, 1.0, 0.0); BODY];
        modes[..kind.body.len()].copy_from_slice(kind.body);
        // The higher modes are a drawn lot, the same one every time.
        let mut seed = 71_993;
        let many = BODY - kind.body.len();
        let start = kind.body[kind.body.len() - 1].0 * 1.15;
        let step = (kind.top / start).powf(1.0 / many as f32);
        for (k, mode) in modes[kind.body.len()..].iter_mut().enumerate() {
            let mut lot = || next_white(&mut seed);
            let hz = start * step.powf(k as f32 + 0.35 * lot());
            let side = if lot() > 0.0 { 1.0 } else { -1.0 };
            *mode = (hz, 25.0 + 10.0 * lot(), side * (1.0 + 0.4 * lot()));
        }
        let mut ring = Ring::new(rate);
        for (k, &(hz, q, level)) in modes.iter().enumerate() {
            // A wave at the mode's pitch comes out at `level`.
            let falls = PI * hz / q;
            ring.set(k, hz, LN_1000 / falls, level * 2.0 * falls / rate);
        }
        Self {
            ring,
            modes,
            still: Steady::new(0.008, rate),
        }
    }

    /// How loud a wave of 1 at `hz` comes out, with the body at `share`.
    fn answer(&self, hz: f32, share: f32) -> f32 {
        let (mut re, mut im) = (DRY + (1.0 - DRY) * (1.0 - share), 0.0);
        for &(at, q, level) in &self.modes {
            // A decaying sine answers as f0 g / (f0² - f² + i f f0 / Q), where
            // `g` brings the top to `level`.
            let (x, y) = (at * at - hz * hz, hz * at / q);
            let size = share * level * at * at / q / (x * x + y * y);
            re += size * x;
            im -= size * y;
        }
        re.hypot(im)
    }

    /// Stills it for a new pluck.
    fn stop(&mut self) {
        self.ring.stop();
        self.still.mean = 0.0;
    }

    /// The next sample of what plucks the string, with the finger's push.
    #[inline]
    fn tick(&mut self, push: f32, share: f32) -> f32 {
        let dry = self.still.tick(push) * (DRY + (1.0 - DRY) * (1.0 - share));
        dry + share * self.ring.tick(push, 1.0)
    }
}

/// The notes whose loudness is worked out ahead: semitones from [`LOWEST`].
const NOTES: usize = 88;

/// The lowest pitch, in hertz. A lower note plays on a string of this length
/// and bends down no further. It is B0, so that the table of loudness lies on
/// the notes of a keyboard.
const LOWEST: f32 = 30.868;

/// The loudness every note is brought to at full strength, as an amplitude.
const LOUD: f32 = 0.125;

/// How long the ear adds up a short sound, in seconds.
const LOUDNESS_SECONDS: f32 = 0.2;

/// How much the second direction of the string is heard beside the first, how
/// much higher it is, and how much longer it rings. The difference in pitch is
/// about what Woodhouse found, as if one direction were a string's width
/// longer.
const ACROSS: [f32; 3] = [0.3, 1.0008, 1.6];

/// How long a finger takes to stop the string it lands on, in seconds.
const LANDS: f32 = 0.002;

/// The fastest a string can be let go of, as a time constant in seconds.
const SHORTEST: f32 = 0.000_01;

/// How fast a finger stops a string when its key is let go, in seconds for
/// 60 dB.
const STOPS: f32 = 0.12;

/// The finger that comes back to a string when its key is let go.
struct LetGo {
    /// What it takes from the wave each time it passes.
    taken: f32,
    /// What it takes now, as it lands or leaves.
    now: f32,
    /// The share of the way it moves in each sample.
    share: f32,
}

/// How a string that is let go of moves the bridge over time.
struct Pluck {
    /// Samples since the string was let go.
    age: f32,
    /// How fast the finger lets go, as a time constant in samples, and the
    /// samples to the far edge of the rectangle.
    slope: f32,
    wide: f32,
    /// Samples to a second pluck half a period later, for a harmonic.
    again: Option<f32>,
    height: f32,
}

impl Pluck {
    /// How high the rectangle stands after `age` samples.
    #[inline]
    fn height(&self, age: f32) -> f32 {
        let edge = |x: f32| {
            let x = (x / self.slope).max(0.0);
            1.0 - (1.0 + x) * (-x).exp()
        };
        edge(age) - edge(age - self.wide)
    }

    /// The next sample of the push.
    #[inline]
    fn tick(&mut self) -> f32 {
        let last = self.wide + 16.0 * self.slope + self.again.unwrap_or(0.0);
        if self.age > last {
            return 0.0;
        }
        let mut push = self.height(self.age);
        if let Some(later) = self.again {
            push = 0.5 * (push + self.height(self.age - later));
        }
        self.age += 1.0;
        push * self.height
    }
}

/// Samples between two looks at what has changed.
const LOOK: u32 = 32;

/// One plucked string on its body.
struct Plucked {
    kind: &'static Kind,
    rate: f32,
    wires: [Wire; 2],
    loops: [Loop; 2],
    body: Body,
    /// What brings each note to [`LOUD`].
    even: Box<[f32; NOTES]>,
    pluck: Pluck,
    /// Samples until the finger that landed lets go, or 0.
    landing: u32,
    /// What the strings keep while a finger is on them.
    touched: f32,
    /// The pitch, ring, and damping the strings are made for.
    made: [f32; 3],
    velocity: f32,
    let_go: LetGo,
    wait: u32,
}

impl Plucked {
    /// A still string.
    fn new(kind: &'static Kind, rate: f32) -> Self {
        let body = Body::new(kind, rate);
        let wire = || Wire::new(LOWEST, rate);
        let mut new = Self {
            kind,
            rate,
            wires: [wire(), wire()],
            loops: [Loop::default(); 2],
            body,
            even: Box::new([1.0; NOTES]),
            pluck: Pluck {
                age: 1.0,
                slope: 0.0,
                wide: 0.0,
                again: None,
                height: 0.0,
            },
            landing: 0,
            touched: 1.0,
            made: [0.0; 3],
            velocity: 0.0,
            let_go: LetGo {
                taken: 0.0,
                now: 0.0,
                share: per_sample(0.004, rate),
            },
            wait: 0,
        };
        let loud: [f32; NOTES] = std::array::from_fn(|k| new.loud(LOWEST * (k as f32 / 12.0).exp2()));
        for (k, even) in new.even.iter_mut().enumerate() {
            // The mean over some neighbours, so that a note on one of the
            // body's modes still stands out a little, as on the real one.
            let (below, above) = (loud[k.saturating_sub(1)], loud[(k + 1).min(NOTES - 1)]);
            *even = LOUD / (0.25 * below + 0.5 * loud[k] + 0.25 * above);
        }
        new
    }

    /// How loud the note at `hz` is, as the ear adds it up over a fifth of a
    /// second, plucked as usual.
    fn loud(&self, hz: f32) -> f32 {
        let string = self.kind.string(hz);
        let [hardness, place] = self.kind.usual;
        let make = string.make(1.0, 0.0);
        let slope = self.slope(hardness, hz);
        let mut sum = 0.0;
        for n in 1..=48 {
            let n = n as f32;
            let at = hz * n * ((1.0 + make.stiffness * n * n) / (1.0 + make.stiffness)).sqrt();
            if at > 14_000.0 {
                break;
            }
            let falls = 2.0 * LN_1000 / string.ring(n);
            let time = (1.0 - (-falls * LOUDNESS_SECONDS).exp()) / (falls * LOUDNESS_SECONDS);
            let height = 2.0 / (n * PI) * (n * PI * share(place)).sin() * rounds(at, slope);
            sum += (height * self.body.answer(at, 0.75) * heard(at)).powi(2) * time;
        }
        sum.sqrt().max(1e-4)
    }

    /// How fast the string at `hz` is let go of, as a time constant in seconds.
    /// A light, short string slips off sooner.
    fn slope(&self, hardness: f32, hz: f32) -> f32 {
        let [soft, hard] = self.kind.lets_go;
        soft * (hard / soft).powf(share(hardness)) * (hz / 330.0).powf(-0.5)
    }

    /// Makes both strings anew, or moves them while they ring.
    fn tune(&mut self, hz: f32, ring: f32, damp: f32, new: bool) {
        if !new && self.made == [hz, ring, damp] {
            return;
        }
        self.made = [hz, ring, damp];
        self.let_go.taken = 1.0 - (-LN_1000 / (STOPS * hz)).exp();
        let string = self.kind.string(hz);
        let [_, higher, longer] = ACROSS;
        for (k, (wire, was)) in self.wires.iter_mut().zip(&mut self.loops).enumerate() {
            let mut make = string.make(ring, share(damp));
            if k == 1 {
                make.hz *= higher;
                make.ring *= longer;
            }
            *was = if new {
                Loop::new(make, self.rate)
            } else {
                was.moved(make, self.rate)
            };
            wire.set(*was, new);
        }
    }

    /// Lets the string go.
    fn release(&mut self, hz: f32, [hardness, place]: [f32; 2], technique: f32) {
        let period = self.rate / hz;
        let semitone = 12.0 * (hz / LOWEST).log2();
        let below = (semitone.max(0.0) as usize).min(NOTES - 2);
        let way = (semitone - below as f32).clamp(0.0, 1.0);
        let even = self.even[below] + way * (self.even[below + 1] - self.even[below]);
        let snap = technique == 2.0;
        // A string pulled further leaves the finger faster.
        let faster = self.velocity.max(0.05).powf(-0.35);
        let slope = self.slope(if snap { 100.0 } else { hardness }, hz) * faster;
        // A pull of one strength gives more of the low partials nearer the
        // middle. Half of that is evened out.
        let strong = |place: f32| (PI * share(place)).sin();
        let pull = (strong(self.kind.usual[1]) / strong(place)).sqrt().min(1.0);
        self.pluck = Pluck {
            age: 0.5,
            slope: slope.max(SHORTEST) * self.rate,
            wide: share(place) * period,
            again: (technique == 1.0).then_some(0.5 * period),
            height: even * self.velocity * pull,
        };
    }
}

/// How much is left of a wave at `hz` when the edges of the rectangle are
/// rounded by a time constant of `slope` seconds, twice over.
fn rounds(hz: f32, slope: f32) -> f32 {
    1.0 / (1.0 + (TAU * hz * slope).powi(2))
}

impl Instrument for Plucked {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        let [hardness, place, ring, damp, body, technique, let_ring] = play.settings();
        let hz = play.hz.max(LOWEST * 1.1);
        if play.strike {
            self.velocity = play.velocity;
            self.landing = (LANDS * self.rate) as u32;
            self.touched = 1.0;
        }
        let keep;
        if self.landing > 0 {
            // The finger lands and stops the string, then lets go.
            self.landing -= 1;
            self.touched = (self.touched - 1.0 / (LANDS * self.rate)).max(0.0);
            keep = self.touched;
            if self.landing == 0 {
                self.tune(hz, ring, damp, true);
                self.release(hz, [hardness, place], technique);
                self.body.stop();
                self.let_go.now = 0.0;
            }
        } else {
            if self.wait == 0 {
                self.wait = LOOK;
                if self.made[0] > 0.0 {
                    self.tune(hz, ring, damp, false);
                }
                self.body.ring.rest();
            }
            self.wait -= 1;
            // A finger that stays on the string takes more from each turn of
            // the wave. It lands softly.
            let on = if play.gate || let_ring >= 0.5 {
                0.0
            } else {
                self.let_go.taken
            };
            self.let_go.now += self.let_go.share * (on - self.let_go.now);
            keep = 1.0 - self.let_go.now;
        }
        // A finger that lands stops what the last pluck still sends, too.
        let landed = if self.landing > 0 { keep } else { 1.0 };
        let push = landed * self.body.tick(self.pluck.tick(), share(body));
        let [level, ..] = ACROSS;
        let [first, second] = &mut self.wires;
        first.tick(push, keep) + level * second.tick(push, keep)
    }

    fn bytes(&self) -> usize {
        size_of::<Self>() + size_of::<[f32; NOTES]>() + self.wires.iter().map(Wire::heap_bytes).sum::<usize>()
    }
}

#[cfg(test)]
mod tests;
