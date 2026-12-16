//! The violin, the viola, the cello, the double bass, the viola da gamba, and the
//! erhu: one bowed string on its body, and the arm that draws the bow. They share
//! the code and differ in numbers.
//!
//! - **The string.** Two travelling waves run between the bow and each end (M.
//!   E. McIntyre, R. T. Schumacher, and J. Woodhouse, *JASA* 74(5), 1983; J. O.
//!   Smith, *ICMC*, 1986).
//! - **The friction** between hair and string falls as they slide faster. The
//!   curve is K. Guettler's, "On the creation of the Helmholtz motion in bowed
//!   strings", *Acta Acustica* 88, 2002. It needs a little sliding to change,
//!   and a little rest to come back, as dry friction does (E. Rabinowicz, 1958;
//!   A. Ruina, 1983). So no slip is a sudden step. The string also twists under
//!   the bow, which takes some of the push and calms the motion (L. Cremer,
//!   *Physik der Geige*, 1981).
//! - **The hair is rough**, so its friction varies at random while it slides. The
//!   noise then comes in pulses, one for each slip (C. Chafe, "Pulsed noise in
//!   self-sustained oscillations of musical instruments", *ICASSP*, 1990).
//! - **The weight** of the bow is a share of the most the string can bear before
//!   it scratches (J. C. Schelleng, *JASA* 53(1), 1973). That limit goes with
//!   the bow's speed and its place, so the hand follows both by itself. It also
//!   goes with how heavy the string is, which then makes no difference: a thick
//!   string takes more weight and needs more to move.
//! - **The start.** A bow that gathers speed too fast or too slowly for its
//!   weight gives a rough start. Guettler (2002) says how fast is clean, and the
//!   arm moves so.
//! - **The bow has a length.** Drawing it uses it up, and at its end it turns.
//!   How much is used is a phase, from 0 to 1.
//! - **A technique** is a small curve of the bow's speed and weight (M.
//!   Demoucron, *Proc. Second Vienna Talk*, 2010), or another way to start the
//!   string. It is picked up at the next note.
//! - **The body** is `wood`, a tone filter after the string.

use super::wood::{self, Body, Wood};
use super::{LOWEST_HZ, per_sample, share};
use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use loom_dsp::filter::flushed;
use loom_dsp::random::Rng;
use loom_dsp::ring::heard;
use loom_dsp::string::{Loss, Make, reading_loss, weights};
use std::f32::consts::{PI, TAU};

/// Where the methods come from.
pub(super) const SOURCE: &str = "Stick-slip friction between two travelling waves: M. E. McIntyre, R. T. Schumacher, and J. Woodhouse, JASA 74(5), 1983; friction and the start: K. Guettler, Acta Acustica 88, 2002; friction that lags: A. Ruina, J. Geophys. Res. 88, 1983; weight: J. C. Schelleng, JASA 53(1), 1973. The body is a tone filter after the string, of the peaking and cut filters in R. Bristow-Johnson's Audio EQ Cookbook";

/// The settings that every instrument here has.
pub(super) const CONTROLS: [Control; 9] = [
    Control::new("speed", "Bow speed (0 is still)", "m/s", [-0.6, 0.6], 0.2),
    Control::new(
        "weight",
        "Bow weight, of the most the string bears",
        "%",
        [8.0, 150.0],
        40.0,
    )
    .ratio(),
    Control::new("place", "Distance from the bridge", "%", [4.0, 25.0], 10.0),
    Control::new("arm", "Place of the arm: moving it bows", "%", [-100.0, 100.0], 0.0),
    Control::choice("bow", "Bow", &["Endless", "Turns at its end"]),
    Control::new("body", "Body", "%", [0.0, 100.0], 80.0),
    Control::choice(
        "technique",
        "Technique, from the next note",
        &[
            "Long",
            "Joined",
            "Hammered",
            "Bounced",
            "Trembling",
            "Harmonic",
            "Plucked",
        ],
    ),
    Control::new("mute", "Mute on the bridge", "%", [0.0, 100.0], 0.0),
    Control::new("hair", "Roughness of the hair", "%", [0.0, 100.0], 40.0),
];

/// What sets one instrument of the family apart.
pub(super) struct Kind {
    /// What its body does to the sound.
    body: Body,
    /// How long its bow is, in metres of hair that can be used.
    bow: f32,
    /// How long a string rings by itself: the lowest partials, and those near
    /// 900 Hz, in seconds.
    rings: [f32; 2],
}

/// One line of the catalogue.
macro_rules! entry {
    ($id:literal, $name:literal, $pitches:expr, $kind:ident) => {
        Entry {
            id: $id,
            name: $name,
            sketch: true,
            source: SOURCE,
            struck: false,
            pitches: &$pitches,
            tuned: Tuned::Repeats,
            controls: &CONTROLS,
            make: |rate| Box::new(Fiddle::new(&$kind, rate)),
        }
    };
}

/// The violin's line in the catalogue: G3 to C7.
pub const VIOLIN_ENTRY: Entry = entry!(
    "violin",
    "Violin",
    [196.0, 293.66, 440.0, 659.26, 880.0, 1318.51, 2093.0],
    VIOLIN
);
/// The viola's: C3 to A5.
pub const VIOLA_ENTRY: Entry = entry!(
    "viola",
    "Viola",
    [130.81, 196.0, 261.63, 293.66, 440.0, 659.26, 880.0],
    VIOLA
);
/// The cello's: C2 to A5.
pub const CELLO_ENTRY: Entry = entry!(
    "cello",
    "Cello",
    [65.41, 98.0, 146.83, 220.0, 261.63, 440.0, 880.0],
    CELLO
);
/// The double bass's: E1 to G4.
pub const BASS_ENTRY: Entry = entry!(
    "double-bass",
    "Double bass",
    [41.2, 55.0, 73.42, 98.0, 146.83, 261.63, 392.0],
    BASS
);

/// The bass viola da gamba's: D2 to A4. It has six gut strings, tuned D2, G2, C3,
/// E3, A3, and D4.
pub const GAMBA_ENTRY: Entry = entry!(
    "viola-da-gamba",
    "Viola da gamba",
    [73.42, 98.0, 130.81, 164.81, 220.0, 293.66, 440.0],
    GAMBA
);
/// The erhu's (二胡): D4 to D7. Its inner string is tuned to D4 and its outer one
/// to A4.
pub const ERHU_ENTRY: Entry = entry!(
    "erhu",
    "Erhu",
    [293.66, 369.99, 440.0, 587.33, 880.0, 1174.66, 1760.0],
    ERHU
);

// The lengths of the bows and how long the strings ring are our own round
// numbers.

/// The violin.
pub(super) const VIOLIN: Kind = Kind {
    body: wood::VIOLIN,
    bow: 0.65,
    rings: [1.2, 0.5],
};

/// The viola.
pub(super) const VIOLA: Kind = Kind {
    body: wood::VIOLA,
    bow: 0.65,
    rings: [1.5, 0.5],
};

/// The cello.
pub(super) const CELLO: Kind = Kind {
    body: wood::CELLO,
    bow: 0.6,
    rings: [2.5, 0.6],
};

/// The double bass.
pub(super) const BASS: Kind = Kind {
    body: wood::BASS,
    bow: 0.55,
    rings: [4.0, 0.7],
};

/// The viola da gamba. Gut rings shorter than wound steel.
const GAMBA: Kind = Kind {
    body: wood::GAMBA,
    bow: 0.6,
    rings: [1.5, 0.3],
};

/// The erhu. Its bow is longer than a violin's.
const ERHU: Kind = Kind {
    body: wood::ERHU,
    bow: 0.75,
    rings: [1.0, 0.4],
};

/// Friction as a share of the bow's weight: while they stick, at high speed, and
/// the sliding speed, in m/s, at which half of the difference is gone (Guettler,
/// 2002).
const STICKING: f32 = 1.0;
const SLIDING: f32 = 0.5;
const HALVED_AT: f32 = 0.1;

/// How far the hair slides, in metres, while the friction changes by two
/// thirds. Our own number, as the next is.
const WEARS: f32 = 2e-5;
/// How long it takes, in seconds, to come back when the hair is at rest.
const HEALS: f32 = 1e-4;

/// How late the friction's lag makes a bowed string, in seconds: at no weight,
/// and what each hertz of the pitch takes off again.
const LATE: [f32; 2] = [5.1e-6, 1.4e-9];
/// What the square of the weight adds: at any pitch, in seconds, and as a share
/// of the period. These four are a least-squares fit to what the model does from
/// 41 to 1,900 Hz, at weights from 15% to 55% and two sample rates. It leaves 1
/// cent (root mean square).
const LATER: [f32; 2] = [65.5e-6, 5.1e-3];

/// How hard the string is to twist beside how hard it is to push aside. Between
/// 2 and 4 on real strings.
const TWIST: f32 = 3.0;

/// How much of a twist comes back from the ends of the string, and how soon, in
/// periods of the note. A twist runs several times as fast as the wave, and dies
/// much sooner. One filter stands for all its ways back.
const UNTWISTS: f32 = 0.95;
const TWIST_PERIODS: f32 = 0.1;

/// The fastest the arm can draw the bow, in m/s.
const FASTEST: f32 = 1.0;

/// How fast the weight comes on and goes off, as time constants in seconds.
const WEIGHT_ON: f32 = 0.004;
const WEIGHT_OFF: f32 = 0.03;

/// Where in the clean range the bow gathers speed: 1 is the least.
const START: f32 = 1.3;

/// How long a hammered and a bounced stroke last, in seconds. The numbers of the
/// techniques are our own round ones.
const HAMMERED: f32 = 0.16;
const BOUNCED: f32 = 0.09;

/// How long the bow goes on after a joined note, in seconds, so the next one
/// can take it over.
const JOINED: f32 = 0.08;

/// How often a trembling bow goes there and back in a second.
const TREMBLES: f32 = 6.5;

/// The least a trembling bow changes its speed by, in m/s². A low string would
/// like a gentler start than there is time for.
const HURRIES: f32 = 30.0;

/// How long a finger rests on the string before it plucks, in seconds. It takes
/// half of each wave that passes, so plucks do not pile up.
const TOUCHES: f32 = 0.006;

/// How far a finger pulls the string, as the speed of the wave it lets go, in
/// m/s, how long it takes to slip off, and how soon the string is back at its
/// place, in seconds.
const PLUCKED: f32 = 1.6;
const SLIPS_OFF: f32 = 0.0008;
const COMES_BACK: f32 = 0.3;

/// Where a mute begins to take the sound away, in hertz. It is a weight on the
/// bridge, and a weight moves less the faster it is pushed.
const MUTED: f32 = 900.0;

/// The nearest the bow comes to the bridge, in samples of the wave's way there
/// and back.
const NEAREST: f32 = 4.0;

/// How much the friction varies with the roughest hair, as a share of itself, at
/// 48 kHz. Noise spread over a wider band needs more to be as strong.
const ROUGHEST: f32 = 0.25;

/// The pitch, in hertz, at which the friction's lag has halved what a string
/// bears. It is fitted to the notes the model holds.
const BEARS_LESS: f32 = 2800.0;

/// Where the hair's random numbers start. Any number but 0 does.
const HAIR: u32 = 0x7669_6f6c;

/// Samples between two looks at what has changed.
const LOOK: u32 = 32;

/// The notes whose loudness is worked out ahead: semitones from [`LOWEST_HZ`].
const NOTES: usize = 84;

/// The level a usual note is brought to.
const LOUD: f32 = 0.125;

/// The speed of the wave's fall at the bridge for a usual note: the bow's speed
/// over its place.
const USUAL: f32 = 2.0;

/// The fastest a delay may move, in samples at each sample, to have its weights
/// worked out at every fourth sample only.
const SLOW: f32 = 0.002;

/// How near a delay must come to where it is going, in samples. The sum of many
/// small steps is not exact.
const THERE: f32 = 0.002;

/// Half of a string: the wave that runs from the bow to one end and back.
struct Half {
    line: Box<[f32]>,
    write: usize,
    delay: f32,
    /// What the delay moves by in each sample until the next look.
    step: f32,
    /// Where the delay is going.
    to: f32,
    whole: usize,
    weights: [f32; 6],
}

impl Half {
    /// A still half that holds one period of the lowest note.
    fn new(rate: f32) -> Self {
        Self {
            line: vec![0.0; ((1.05 / LOWEST_HZ * rate) as usize + 8).next_power_of_two()].into(),
            write: 0,
            delay: 4.0,
            step: 0.0,
            to: 4.0,
            whole: 4,
            weights: weights(0.0),
        }
    }

    /// Moves to `delay` samples, over the next look or at once.
    fn aim(&mut self, delay: f32, now: bool) {
        let delay = delay.clamp(3.0, self.line.len() as f32 - 4.0);
        self.to = delay;
        if now {
            self.delay = delay;
            self.step = 0.0;
            self.point();
        } else {
            self.step = (delay - self.delay) / LOOK as f32;
            if self.step.abs() < 1e-7 {
                self.step = 0.0;
            }
        }
    }

    /// Stops where it was going, or goes on if a strike made this look early and
    /// it is still on its way.
    fn arrive(&mut self) {
        if (self.to - self.delay).abs() < THERE {
            self.step = 0.0;
        } else {
            self.aim(self.to, false);
        }
    }

    /// Works out the weights of the six samples around the delay.
    #[inline]
    fn point(&mut self) {
        self.whole = self.delay as usize;
        self.weights = weights(self.delay - self.whole as f32);
    }

    /// The wave that comes back in this sample.
    #[inline]
    fn read(&mut self) -> f32 {
        if self.step != 0.0 {
            self.delay += self.step;
            // A slow movement needs new weights only now and then.
            if self.step.abs() > SLOW || self.write & 3 == 0 {
                self.point();
            }
        }
        let mask = self.line.len() - 1;
        let from = self.write.wrapping_sub(self.whole).wrapping_add(2);
        (0..6)
            .map(|i| self.weights[i] * self.line[from.wrapping_sub(i) & mask])
            .sum()
    }

    /// Sends a wave out.
    #[inline]
    fn write(&mut self, wave: f32) {
        self.line[self.write] = flushed(wave);
        self.write = (self.write + 1) & (self.line.len() - 1);
    }
}

/// The most of its length a bow may need to slow down, so that it never has to
/// turn both ways at once. A little less than half.
const HALF_A_BOW: f32 = 0.49;

/// The arm: how fast the bow moves, how it is weighted, and how much of it is
/// used.
struct Arm {
    rate: f32,
    beat: f32,
    /// How long the bow is, in metres, and how much of it a sample uses at 1 m/s.
    length: f32,
    uses: f32,
    /// The bow's speed now, in m/s.
    speed: f32,
    /// How much of the weight is on the string, from 0 to 1.
    on: f32,
    /// How much of the bow is used, from 0 to 1.
    used: f32,
    /// Which way a drawn bow goes: 1 or -1.
    way: f32,
    /// Where the arm was, and how fast it moves, smoothed.
    last: Option<f32>,
    moved: f32,
    smooth: f32,
    landing: f32,
    lifting: f32,
}

impl Arm {
    /// An arm at rest, with a bow of `length` metres in the air at its start.
    fn new(length: f32, rate: f32) -> Self {
        Self {
            rate,
            beat: rate.recip(),
            length,
            uses: 1.0 / (length * rate),
            speed: 0.0,
            on: 0.0,
            used: 0.0,
            way: 1.0,
            last: None,
            moved: 0.0,
            smooth: per_sample(0.004, rate),
            landing: per_sample(WEIGHT_ON, rate),
            lifting: per_sample(WEIGHT_OFF, rate),
        }
    }

    /// The bow's speed in the next sample, and the speed it is going to. `drawn`
    /// is the speed asked for while a note is held, `place` where the arm is,
    /// from -1 to 1, `most` how fast the speed may change, in m/s²,
    /// and `bows` whether an arm that moves bows.
    #[inline]
    fn tick(&mut self, drawn: f32, place: f32, gate: bool, turns: bool, most: f32, bows: bool) -> (f32, f32) {
        let moved = (place - self.last.unwrap_or(place)) * 0.5 * self.length * self.rate;
        self.last = Some(place);
        let moved = if bows { moved.clamp(-FASTEST, FASTEST) } else { 0.0 };
        self.moved += self.smooth * (moved - self.moved);
        let mut drawn = if gate { drawn } else { 0.0 };
        if turns {
            // A bow that gathers speed slowly draws no faster than lets it speed
            // up in one half of its length and slow down in the other.
            let fits = (2.0 * HALF_A_BOW * most * self.length).sqrt();
            drawn = drawn.clamp(-fits, fits) * self.way;
            // The bow slows down in time to turn at its end.
            let needs = drawn * drawn / (2.0 * most) / self.length;
            if drawn > 0.0 && self.used + needs >= 1.0 || drawn < 0.0 && self.used - needs <= 0.0 {
                self.way = -self.way;
                drawn = -drawn;
            }
        }
        // An arm that moves goes as fast as it likes.
        let wanted = drawn + self.moved;
        let step = most.max(8.0 * self.moved.abs()) * self.beat;
        self.speed += (wanted - self.speed).clamp(-step, step);
        self.used += self.speed * self.uses;
        self.used = if turns {
            self.used.clamp(0.0, 1.0)
        } else {
            self.used - self.used.floor()
        };
        let playing = gate || self.moved.abs() > 1e-3;
        let (to, share) = if playing {
            (1.0, self.landing)
        } else {
            (0.0, self.lifting)
        };
        self.on += share * (to - self.on);
        (self.speed, wanted)
    }
}

/// A way to play a note.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Technique {
    /// One stroke for as long as the note is held.
    Long,
    /// The bow goes on from note to note.
    Joined,
    /// A heavy start that lets go at once, and a stop.
    Hammered,
    /// The bow falls on the string and springs off, and the string rings.
    Bounced,
    /// Fast small strokes, there and back.
    Trembling,
    /// A finger touches the middle of the string, and it sounds an octave up.
    Harmonic,
    /// A finger in place of the bow.
    Plucked,
}

/// What a technique makes of a stroke at one moment.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Stroke {
    /// The bow's speed and weight, beside the controls' values.
    speed: f32,
    weight: f32,
    /// Whether the bow is on the string.
    down: bool,
}

impl Technique {
    /// The technique at place `number` of the control.
    fn of(number: f32) -> Self {
        [
            Self::Long,
            Self::Joined,
            Self::Hammered,
            Self::Bounced,
            Self::Trembling,
            Self::Harmonic,
        ]
        .get(number as usize)
        .copied()
        .unwrap_or(Self::Plucked)
    }

    /// The stroke `age` seconds after the note began and `over` seconds after
    /// it was let go, which is 0 while it is held. A short stroke is played to
    /// its end in any case.
    #[inline]
    fn stroke(self, age: f32, gate: bool, over: f32) -> Stroke {
        let held = Stroke {
            speed: 1.0,
            weight: 1.0,
            down: gate,
        };
        match self {
            Self::Long => held,
            Self::Joined => Stroke {
                down: gate || over < JOINED,
                ..held
            },
            Self::Hammered => {
                let way = (age / HAMMERED).min(1.0);
                Stroke {
                    speed: 1.6 * (1.0 - way * way),
                    weight: 1.6 - 1.1 * (3.0 * way).min(1.0),
                    down: way < 1.0,
                }
            }
            Self::Bounced => {
                let way = (age / BOUNCED).min(1.0);
                Stroke {
                    speed: 1.6,
                    weight: 1.2 * (PI * way).sin(),
                    down: way < 1.0,
                }
            }
            Self::Trembling => Stroke {
                speed: if (age * TREMBLES).fract() < 0.5 { 1.0 } else { -1.0 },
                ..held
            },
            Self::Harmonic => Stroke { weight: 0.7, ..held },
            Self::Plucked => Stroke { down: false, ..held },
        }
    }
}

/// One string with its bow.
pub(super) struct Fiddle {
    rate: f32,
    /// How long a sample lasts, in seconds.
    beat: f32,
    rings: [f32; 2],
    arm: Arm,
    nut: Half,
    bridge: Half,
    loss: Loss,
    keep: f32,
    lost: [f32; 2],
    /// The pitch now, and how fast it follows the note.
    hz: f32,
    glide: f32,
    /// What the strings are made for: the pitch, the place, and the weight.
    made: [f32; 3],
    /// The same for the loss filter, and how many looks ago it was made.
    lossy: [f32; 3],
    looks: u32,
    /// How much the friction varies, and its random numbers.
    rough: f32,
    roughest: f32,
    hair: Rng,
    /// The friction now, as a share of the bow's weight.
    grip: f32,
    /// The twist that comes back to the bow from each side, and how fast it follows.
    twist: f32,
    untwist: f32,
    technique: Technique,
    /// Seconds since the note began, and since it was let go.
    age: f32,
    over: f32,
    /// The wave that a finger has let go, and the rest of its way to slip off.
    pulled: f32,
    slipping: f32,
    /// Seconds the finger still rests on the string.
    touching: f32,
    home: f32,
    back: f32,
    /// The most the speed may change now, in m/s².
    most: f32,
    /// The weight now, as [`most_weight`] gives it.
    force: f32,
    even: Box<[f32; NOTES]>,
    level: f32,
    /// How fast the level rises.
    settle: f32,
    wood: Wood,
    /// The sound through a bridge with a mute on it.
    muted: f32,
    heavier: f32,
    wait: u32,
}

/// What a string that `rings` so long loses at `hz`.
fn make(hz: f32, [ring, middle_ring]: [f32; 2]) -> Make {
    Make {
        hz,
        ring,
        middle_ring,
        high_ring: 0.12,
        middle_hz: 900.0,
        high_hz: 4000.0,
        stiffness: 0.0,
    }
}

/// The most weight a string bears at a bow's `speed` and `place` (Schelleng, with
/// the curve's sliding speed). It is in m/s: newtons over the string's wave
/// impedance.
fn most_weight(speed: f32, place: f32) -> f32 {
    2.0 * (speed + place * HALVED_AT) / ((STICKING - SLIDING) * place)
}

/// The least a bow of weight `force` must gain speed for a clean start, in m/s²
/// (Guettler, 2002).
fn least_start(hz: f32, force: f32, place: f32) -> f32 {
    let root = (2.0 * STICKING * STICKING - STICKING * SLIDING).sqrt();
    place * (1.0 - place) * force * (3.0 * STICKING - SLIDING - 2.0 * root) * hz
}

impl Fiddle {
    /// A still instrument, the `number`th of its kind: the same but for its body,
    /// which is `size` times as large, and the noise of its hair.
    pub(super) fn one_of(kind: &Kind, rate: f32, number: u32, size: f32) -> Self {
        let body = wood::sized(&kind.body, size);
        Self {
            wood: Wood::new(&body, rate),
            hair: Rng::new(HAIR.wrapping_add(number)),
            ..Self::new(kind, rate)
        }
    }

    /// A still instrument.
    fn new(kind: &Kind, rate: f32) -> Self {
        let (loss, keep) = make(220.0, kind.rings).losses(rate, &|_| 0.0);
        let wood = Wood::new(&kind.body, rate);
        let mut loud = [0.0; NOTES];
        for (k, loud) in loud.iter_mut().enumerate() {
            *loud = loudness(&kind.body, LOWEST_HZ * (k as f32 / 12.0).exp2());
        }
        let even = std::array::from_fn(|k| {
            let (below, above) = (loud[k.saturating_sub(1)], loud[(k + 1).min(NOTES - 1)]);
            LOUD / (0.25 * below + 0.5 * loud[k] + 0.25 * above)
        });
        Self {
            rate,
            beat: rate.recip(),
            rings: kind.rings,
            arm: Arm::new(kind.bow, rate),
            nut: Half::new(rate),
            bridge: Half::new(rate),
            loss,
            keep,
            lost: [0.0; 2],
            hz: 0.0,
            glide: 1.0 - (-(LOOK as f32) / (0.005 * rate)).exp(),
            made: [0.0; 3],
            lossy: [f32::MIN_POSITIVE, 0.0, 0.0],
            looks: 0,
            rough: 0.0,
            roughest: ROUGHEST * (rate / 48_000.0).sqrt(),
            hair: Rng::new(HAIR),
            grip: STICKING,
            twist: 0.0,
            untwist: 0.0,
            technique: Technique::Long,
            age: 1e3,
            over: 1e3,
            pulled: 0.0,
            slipping: 0.0,
            touching: 0.0,
            home: (-4.0 / (TOUCHES * rate)).exp(),
            back: (-1.0 / (COMES_BACK * rate)).exp(),
            most: 1.0,
            force: 0.0,
            even: Box::new(even),
            level: 0.0,
            settle: 1.0 - (-(LOOK as f32) / (0.03 * rate)).exp(),
            wood,
            muted: 0.0,
            heavier: 1.0 - (-TAU * MUTED / rate).exp(),
            wait: 0,
        }
    }

    /// Follows the note, the place, and the weight, once in a while.
    fn look(&mut self, hz: f32, speed: f32, weight: f32, place: f32, [playing, bowed]: [bool; 2]) {
        let new = self.hz == 0.0;
        self.hz = if new { hz } else { self.hz + self.glide * (hz - self.hz) };
        if (self.hz / hz - 1.0).abs() < 1e-5 {
            self.hz = hz;
        }
        let hz = self.hz;
        // The bow cannot come nearer than the few samples a wave is read from, so a
        // very high note is bowed a little farther out, and weighted for it.
        let place = place.max(NEAREST * hz / self.rate);
        // The friction's lag is a larger part of a short period, so a high note
        // bears less.
        let weight = weight / (1.0 + (hz / BEARS_LESS).powi(2));
        // A string that rings by itself is not late.
        let held = if bowed { weight.min(1.0) } else { -1.0 };
        let asked = [hz, place, held];
        if self.made != asked || self.lossy != asked {
            self.made = asked;
            self.untwist = per_sample(TWIST_PERIODS / hz, self.rate);
            let late = if bowed {
                (LATE[0] - LATE[1] * hz + held * held * (LATER[0] + LATER[1] / hz)) * self.rate
            } else {
                0.0
            };
            let period = self.rate / hz - late;
            let split = |loss: &Loss| {
                let late = loss.does(TAU * hz / self.rate).1;
                let near = (period * place - late).max(3.0);
                (near, period - late - near)
            };
            // The loss costs the most to work out. While things move a little it
            // gets a new one at every fourth look. The pitch is right at each.
            self.looks += 1;
            let jumped = (hz / self.lossy[0] - 1.0).abs() > 0.01;
            if self.looks >= 4 || jumped {
                (self.looks, self.lossy) = (0, asked);
                // The loss depends on where the waves are read, and that on the
                // loss. After a jump the last one says little, so it goes twice.
                for _ in 0..if jumped { 2 } else { 1 } {
                    let (near, far) = split(&self.loss);
                    let (near, far) = (weights(near.fract()), weights(far.fract()));
                    let read = |turn: f32| reading_loss(&near, turn) + reading_loss(&far, turn);
                    (self.loss, self.keep) = make(hz, self.rings).losses(self.rate, &read);
                }
            }
            let (near, far) = split(&self.loss);
            self.bridge.aim(near, new);
            self.nut.aim(far, new);
        } else {
            self.bridge.arrive();
            self.nut.arrive();
        }
        let speed = speed.abs();
        self.force = weight * most_weight(speed, place);
        self.most = (START * least_start(hz, self.force, place)).max(0.5);
        if !playing {
            // A string that rings on after the bow keeps its level.
            return;
        }
        // Half of the loudness that a faster or nearer bow gives is evened out.
        let semitone = (12.0 * (hz / LOWEST_HZ).log2()).clamp(0.0, NOTES as f32 - 1.001);
        let below = semitone as usize;
        let way = semitone - below as f32;
        let even = self.even[below] + way * (self.even[below + 1] - self.even[below]);
        let fall = (speed / place / USUAL).max(0.2);
        // A string pressed past what it bears growls, and is louder for it.
        let level = even / (USUAL * (fall * weight.max(1.0)).sqrt());
        // It falls at once, so a sudden stroke is never too loud.
        let share = if new || level < self.level { 1.0 } else { self.settle };
        self.level += share * (level - self.level);
    }

    /// What a finger adds to the string, where the wave would be `free`. It rests
    /// there, pulls, and lets go: a step, as a pulled string springs back, which
    /// is round as the finger is.
    #[inline]
    fn finger(&mut self, free: f32) -> f32 {
        if self.touching > 0.0 {
            self.touching -= self.beat;
            // The string comes back to the finger, from the last pluck's place.
            self.pulled = flushed(self.pulled * self.home);
            return self.pulled - 0.5 * free;
        }
        if self.slipping > 0.0 {
            let before = self.slipping;
            self.slipping = (self.slipping - self.beat / SLIPS_OFF).max(0.0);
            let round = |x: f32| 0.5 - 0.5 * (PI * x).cos();
            self.pulled += PLUCKED * (round(before) - round(self.slipping));
        } else {
            self.pulled = flushed(self.pulled * self.back);
        }
        self.pulled
    }

    /// What a bow at speed `bow`, weighted with `force`, adds to the speed of the
    /// string, when the arriving waves alone would move it at `free`.
    #[inline]
    fn under_bow(&mut self, bow: f32, force: f32, free: f32) -> f32 {
        // Pushing the string moves it aside and twists it.
        let both = TWIST / (1.0 + TWIST);
        // The twist comes back from both sides.
        let skin = free + 2.0 * self.twist;
        let gap = (bow - skin).abs();
        // The friction holds up to its grip. Past that the hair slides.
        let push = 0.5 * force / both;
        // Hair that rests on the string is quiet.
        let slip = gap - gap.min(push * self.grip);
        let to = SLIDING + (STICKING - SLIDING) / (1.0 + slip * (1.0 / HALVED_AT));
        // The grip goes to what this speed leaves, as the hair slides or rests.
        let worn = (slip * (1.0 / WEARS) + 1.0 / HEALS) * self.beat;
        self.grip += worn / (1.0 + worn) * (to - self.grip);
        // The grip of this sample, not of the last one, holds the string.
        // The hair is rough, but quiet while it rests on the string.
        let slides = (STICKING - self.grip) * (1.0 / (STICKING - SLIDING));
        let rough = 1.0 + slides * self.rough * (2.0 * self.hair.draw() - 1.0);
        let given = gap.min(push * self.grip * rough);
        let shares = (bow - skin).signum() * both;
        let given = given * shares;
        let away = self.twist + given * (1.0 / TWIST);
        self.twist += self.untwist * (-UNTWISTS * away - self.twist);
        given
    }
}

/// How loud a usual note at `hz` is, as the ear hears it: the partials of a saw
/// through the body.
fn loudness(body: &Body, hz: f32) -> f32 {
    let mut sum = 0.0;
    for n in 1..=60 {
        let at = hz * n as f32;
        if at > 14_000.0 {
            break;
        }
        // The corner of the wave is round, so high partials are weaker.
        let height = 2.0 / (n as f32 * PI) / (1.0 + (at / 4000.0).powi(2));
        sum += (height * wood::answer(body, at, share(CONTROLS[5].default)) * heard(at)).powi(2);
    }
    (0.5 * sum).sqrt().max(1e-3)
}

impl Instrument for Fiddle {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        let [speed, weight, place, arm, turns, body, technique, mute, hair] = play.settings();
        let (place, turns) = (share(place), turns >= 0.5);
        self.rough = share(hair) * self.roughest;
        if play.strike {
            let was_on = self.arm.on > 0.01;
            self.technique = Technique::of(technique);
            self.age = 0.0;
            if turns && was_on && self.technique != Technique::Joined {
                // A new note is a new stroke, the other way.
                self.arm.way = -self.arm.way;
            }
            if self.technique == Technique::Plucked {
                self.slipping = 1.0;
                self.touching = TOUCHES;
            } else {
                // The bow takes the finger's place.
                self.slipping = 0.0;
                self.touching = 0.0;
            }
            self.wait = 0;
        }
        self.over = if play.gate { 0.0 } else { self.over + self.beat };
        let stroke = self.technique.stroke(self.age, play.gate, self.over);
        self.age += self.beat;
        if self.wait == 0 {
            self.wait = LOOK;
            let moved = self.arm.moved.abs();
            let plucked = self.technique == Technique::Plucked && play.gate;
            let playing = stroke.down || plucked || moved > 1e-3;
            let fastest = if plucked {
                USUAL * place
            } else if stroke.down {
                speed.abs()
            } else {
                0.0
            };
            let fastest = fastest.max(moved).max(self.arm.speed.abs());
            let octave = if self.technique == Technique::Harmonic {
                2.0
            } else {
                1.0
            };
            let hz = octave * play.hz.max(LOWEST_HZ * 1.1);
            let bowed = stroke.down || moved > 1e-3;
            self.look(hz, fastest, share(weight) * stroke.weight, place, [playing, bowed]);
        }
        self.wait -= 1;
        let most = match self.technique {
            Technique::Trembling => self.most.max(HURRIES),
            _ => self.most,
        };
        let bows = self.technique != Technique::Plucked;
        let (bow, _) = self
            .arm
            .tick(speed * stroke.speed, share(arm), stroke.down, turns, most, bows);
        let from_nut = -self.nut.read();
        let at_bridge = self.bridge.read();
        let from_bridge = -self.loss.tick(at_bridge * self.keep, &mut self.lost);
        let free = from_nut + from_bridge;
        let adds = self.under_bow(bow, self.force * self.arm.on, free) + self.finger(free);
        self.nut.write(from_bridge + adds);
        self.bridge.write(from_nut + adds);
        let sound = self.wood.mixed(at_bridge * self.level, share(body));
        // A heavy bridge passes less of what is fast.
        self.muted = flushed(self.muted + self.heavier * (sound - self.muted));
        sound + share(mute) * (self.muted - sound)
    }

    fn bytes(&self) -> usize {
        size_of::<Self>() + size_of::<[f32; NOTES]>() + size_of_val(&*self.nut.line) + size_of_val(&*self.bridge.line)
    }
}

#[cfg(test)]
mod tests;
