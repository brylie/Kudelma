//! Drums: timpani, tom, bass drum, snare drum, frame drum, and hand drum. One
//! model, with the numbers of each in a `Kind`.
//!
//! - **The skin** rings as the modes of a round membrane (P. M. Morse,
//!   *Vibration and Sound*, 1948). Air, a kettle, or a second skin moves their
//!   pitches, so the low ones are measured ones where a measurement was found.
//! - **The place** of the stroke sets how much each mode takes, by the shape the
//!   skin bends in: `J_m(j r)` from the middle to the rim.
//! - **Above the measured modes** a skin has hundreds, too close to tell apart.
//!   A few, drawn unevenly, stand for them.
//! - **A hard stroke stretches the skin,** so it starts sharp and falls. Every
//!   mode moves by the same share (H. Fletcher and I. G. Bassett, *JASA* 64,
//!   1978), so one number bends them all.
//! - **Snares** are wires that lie on the lower skin. They rattle only when the
//!   skin moves far enough to throw them off, and they land a little late.

use crate::filter::flushed;
use crate::modal::bessel;
use crate::noise::next_white;
use crate::ring::{LN_1000, Mallet, Ring, heard, wakes};
use crate::share::{Parting, at_rate, both, per_sample, through};
use core::f32::consts::PI;

/// Which skin is struck.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Instrument {
    /// A skin over a closed kettle, which sings a note.
    Timpani,
    /// A drum with two skins, whose pitch falls after a hard stroke.
    Tom,
    /// A wide, loose concert drum.
    BassDrum,
    /// A drum with wires under its lower skin.
    SnareDrum,
    /// One skin on an open frame.
    FrameDrum,
    /// A goblet or a barrel played with bare hands.
    HandDrum,
}

impl Instrument {
    /// Every drum, in the order of a list.
    pub const ALL: [Self; 6] = [
        Self::Timpani,
        Self::Tom,
        Self::BassDrum,
        Self::SnareDrum,
        Self::FrameDrum,
        Self::HandDrum,
    ];

    /// Its numbers.
    const fn kind(self) -> &'static Kind {
        match self {
            Self::Timpani => &TIMPANI,
            Self::Tom => &TOM,
            Self::BassDrum => &BASS_DRUM,
            Self::SnareDrum => &SNARE_DRUM,
            Self::FrameDrum => &FRAME_DRUM,
            Self::HandDrum => &HAND_DRUM,
        }
    }

    /// The note of the drum that its numbers come from, in hertz.
    #[inline]
    #[must_use]
    pub const fn usual_hz(self) -> f32 {
        self.kind().hz
    }

    /// The stick it is usually struck with, from 0, felt or the palm, to 1, wood
    /// or the fingers.
    #[inline]
    #[must_use]
    pub const fn usual_hardness(self) -> f32 {
        self.kind().usual[0]
    }

    /// Where it is usually struck, from 0 at the rim to 1 in the middle.
    #[inline]
    #[must_use]
    pub const fn usual_place(self) -> f32 {
        self.kind().usual[1]
    }

    /// Whether wires lie under its lower skin.
    #[inline]
    #[must_use]
    pub const fn has_snares(self) -> bool {
        self.kind().wires.is_some()
    }

    /// How hard the stick is for a knob from 0 to 1, where the middle is this
    /// drum's usual one.
    #[inline]
    #[must_use]
    pub fn hardness_at(self, knob: f32) -> f32 {
        through([0.0, self.usual_hardness(), 1.0], knob)
    }

    /// Where a stroke lands for a knob from 0, the rim, to 1, the middle of the
    /// skin, where half is this drum's usual place.
    #[inline]
    #[must_use]
    pub fn place_at(self, knob: f32) -> f32 {
        through([0.0, self.usual_place(), 1.0], knob)
    }

    /// How long the mode that carries the note at `hz` takes to fall by 60 dB, in
    /// seconds. A smaller drum rings for less long.
    #[inline]
    #[must_use]
    pub fn rings_for(self, hz: f32) -> f32 {
        let kind = self.kind();
        kind.modes[0].ring * (kind.hz / hz).sqrt()
    }
}

/// What a drum is told.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Settings {
    /// Which drum the next stroke plays.
    pub instrument: Instrument,
    /// The note the skin settles on, in hertz, above 0. It is followed while the
    /// skin rings, as a pedal tunes a kettle.
    pub hz: f32,
    /// The next stroke's stick, from 0, felt or the palm, to 1, wood or the
    /// fingers.
    pub hardness: f32,
    /// Where the next stroke lands, from 0 at the rim to 1 in the middle.
    pub place: f32,
    /// How far a hard stroke falls in pitch, as a multiple of the real drum's fall.
    pub drop: f32,
    /// How long it rings, as a multiple of the real one's time, above 0.
    pub ring: f32,
    /// How firmly a hand lies on the skin, from 0 to 1.
    pub damp: f32,
    /// How loud the wires are, from 0 to 1.
    pub snares: f32,
    /// How tight the wires are, from 0 to 1.
    pub tension: f32,
}

impl Settings {
    /// `instrument` as it is usually played, at `hz`.
    #[inline]
    #[must_use]
    pub const fn usual(instrument: Instrument, hz: f32) -> Self {
        Self {
            instrument,
            hz,
            hardness: instrument.usual_hardness(),
            place: instrument.usual_place(),
            drop: 1.0,
            ring: 1.0,
            damp: 0.0,
            snares: 0.6,
            tension: 0.4,
        }
    }

    /// How long the note takes to fall by 60 dB with all of this, in seconds.
    #[inline]
    #[must_use]
    pub fn rings(&self) -> f32 {
        let rings = self.instrument.rings_for(self.hz) * self.ring;
        if self.damp > 0.0 {
            both(rings, pressed_for(self.damp))
        } else {
            rings
        }
    }
}

/// One mode of a skin.
#[derive(Debug)]
struct Mode {
    /// Its pitch as a ratio to the mode that carries the note.
    ratio: f32,
    /// How many lines through the middle stand still.
    across: u32,
    /// Where the rim is along its shape: a zero of the Bessel function.
    rim: f32,
    /// How long it rings, in seconds, on the drum that was measured.
    ring: f32,
}

/// The zeros of the Bessel functions, for `across` lines through the middle and
/// the first, second, and third circle (M. Abramowitz and I. A. Stegun,
/// *Handbook of Mathematical Functions*, 1964, table 9.5).
const ZEROS: [[f32; 3]; 6] = [
    [2.4048, 5.5201, 8.6537],
    [3.8317, 7.0156, 10.1735],
    [5.1356, 8.4172, 11.6198],
    [6.3802, 9.7610, 13.0152],
    [7.5883, 11.0647, 14.3725],
    [8.7715, 12.3386, 15.7002],
];

/// Short for [`Mode`]: its lines, its circle from 1, its ratio, and its ring.
const fn m(across: usize, circle: usize, ratio: f32, ring: f32) -> Mode {
    Mode {
        ratio,
        across: across as u32,
        rim: ZEROS[across][circle - 1],
        ring,
    }
}

/// The wires under a snare drum.
#[derive(Debug)]
struct Wires {
    /// How loud they are compared with the skin.
    level: f32,
    /// How far the skin must move to throw them, as a share of a full blow.
    from: f32,
}

/// The numbers of one drum.
#[derive(Debug)]
struct Kind {
    /// The modes with a pitch of their own.
    modes: &'static [Mode],
    /// The note of the drum that was measured, in hertz. A smaller drum rings
    /// for less long.
    hz: f32,
    /// The highest of the drawn modes, in hertz, and how long one at 1000 Hz
    /// rings.
    top: f32,
    high_ring: f32,
    /// How much sharper a full blow starts, as a share of the pitch, and how
    /// fast that falls: the time constant in seconds.
    falls: [f32; 2],
    /// How long the softest and the hardest stroke push, in seconds.
    touch: [f32; 2],
    /// The stick it is usually played with, and where, from the rim at 0 to the
    /// middle at 1.
    usual: [f32; 2],
    wires: Option<Wires>,
}

// Where a number below names no source, it is our own round number, set
// by measuring in the lab.
//
// **The time of a push.** A drumstick stays on a skin for 5.5 to 8 ms (S. Dahl,
// *TMH-QPSR* 38(1), 1997), but it does not push evenly. The push still has
// strength up to a knee near 1.0 to 1.3 kHz, where it starts to fall by 16 to
// 25 dB an octave. One smooth push does the same when it is about 1.6 ms long,
// so that is the middle of the sticks here.

/// Pitches and rings of one 64 cm drum (R. Christian and others, 1984, as A. M.
/// Packer, *Acoustics of the Orchestral Kettledrum*, MSc, Durham, 1993, tables
/// 7.1 and 7.2). It is struck a quarter of the way in (Packer). No measured fall
/// of pitch was found, so it is small and our own.
const TIMPANI: Kind = Kind {
    modes: &[
        m(1, 1, 1.0, 0.8),
        m(0, 1, 0.81, 0.28),
        m(2, 1, 1.5, 1.7),
        m(0, 2, 1.65, 0.4),
        m(3, 1, 1.97, 2.7),
        m(1, 2, 2.0, 0.5),
        m(4, 1, 2.44, 1.7),
        m(0, 3, 2.71, 0.28),
        m(2, 2, 2.86, 0.5),
        m(5, 1, 2.91, 2.6),
    ],
    hz: 172.0,
    top: 3500.0,
    high_ring: 0.18,
    falls: [0.006, 0.08],
    touch: [0.007, 0.0008],
    usual: [0.4, 0.25],
    wires: None,
};

/// A 14-inch tom with both skins at 116, 176, and 260 Hz, whose tail falls by 15
/// to 20 dB a second (J. Gärder, *Physical Modeling of Percussion Instruments*,
/// MSc, Chalmers, 2005). The fall is that of a 12-inch one struck very hard, 350
/// cents in about 0.15 s (Dahl, 1997). The higher ratios are an ideal skin's.
const TOM: Kind = Kind {
    modes: &[
        m(0, 1, 1.0, 1.6),
        m(1, 1, 1.52, 1.0),
        m(2, 1, 2.14, 0.6),
        m(0, 2, 2.24, 0.5),
        m(3, 1, 2.65, 0.45),
        m(1, 2, 2.92, 0.4),
        m(4, 1, 3.16, 0.35),
        m(2, 2, 3.5, 0.3),
        m(0, 3, 3.6, 0.28),
        m(3, 2, 4.06, 0.25),
    ],
    hz: 116.0,
    top: 6000.0,
    high_ring: 0.07,
    falls: [0.22, 0.075],
    touch: [0.006, 0.0005],
    usual: [0.5, 0.75],
    wires: None,
};

/// A concert bass drum, 90 cm across: its pitches, rings, and fall (Fletcher and
/// Bassett, 1978, table II and figure 1). Which mode each one is was not
/// measured for all. The pairs at (0,1) and (1,1) are as Dahl's review tells
/// them, and the rest are in an ideal skin's order.
const BASS_DRUM: Kind = Kind {
    modes: &[
        m(0, 1, 1.0, 15.0),
        m(1, 1, 1.55, 8.6),
        m(1, 1, 2.1, 0.94),
        m(2, 1, 2.4, 2.5),
        m(0, 1, 2.75, 2.6),
        m(0, 2, 3.28, 1.6),
        m(3, 1, 4.1, 2.1),
        m(1, 2, 4.6, 1.8),
        m(4, 1, 5.25, 3.5),
        m(2, 2, 6.0, 2.0),
    ],
    hz: 40.0,
    top: 4000.0,
    high_ring: 0.35,
    falls: [0.09, 0.37],
    touch: [0.012, 0.0012],
    usual: [0.4, 0.8],
    wires: None,
};

/// Both skins together at 183, 275, 330, 344, 405, 451, and 595 Hz (T. D.
/// Rossing, *Physics Today*, March 1992). The rings are one upper skin's (E.
/// Skrodzka and others, *Archives of Acoustics* 31(3), 2006). The fall is of a
/// loose single skin, 37 cents (A. Wagner, *Analysis of Drumbeats*, KTH, 2006).
const SNARE_DRUM: Kind = Kind {
    modes: &[
        m(0, 1, 1.0, 0.16),
        m(1, 1, 1.5, 0.31),
        m(0, 1, 1.8, 0.16),
        m(1, 1, 1.88, 0.28),
        m(2, 1, 2.21, 0.23),
        m(0, 2, 2.46, 0.17),
        m(0, 2, 3.25, 0.15),
        m(3, 1, 3.6, 0.2),
        m(1, 2, 4.1, 0.14),
        m(4, 1, 4.6, 0.12),
    ],
    hz: 183.0,
    top: 9000.0,
    high_ring: 0.05,
    falls: [0.022, 0.02],
    touch: [0.004, 0.0003],
    usual: [0.6, 0.8],
    wires: Some(Wires {
        level: 10.0,
        from: 0.06,
    }),
};

/// One drum with a single skin and an open frame, at 177, 310, 426, 520, and 663
/// Hz (G. Tronel, student report, University of Illinois, 2010). No measured
/// decay was found.
const FRAME_DRUM: Kind = Kind {
    modes: &[
        m(0, 1, 1.0, 0.7),
        m(1, 1, 1.75, 0.8),
        m(2, 1, 2.41, 0.6),
        m(0, 2, 2.94, 0.35),
        m(3, 1, 3.3, 0.4),
        m(1, 2, 3.75, 0.3),
        m(4, 1, 4.1, 0.3),
        m(2, 2, 4.6, 0.22),
        m(5, 1, 4.95, 0.22),
        m(0, 3, 5.3, 0.16),
    ],
    hz: 177.0,
    top: 6000.0,
    high_ring: 0.06,
    falls: [0.03, 0.05],
    touch: [0.005, 0.0004],
    usual: [0.45, 0.45],
    wires: None,
};

/// A goblet-shaped drum played with bare hands. The skin's modes are one
/// measured doumbek's, at 313, 440, 565, 787, 845, and 962 Hz (K. Sørensen,
/// student report, University of Illinois, 2009). The deep tone is the air in
/// the shell, which a djembe has at 70 to 80 Hz under a skin near 350 Hz
/// (Rossing, *Acoust. Sci. & Tech.* 22(3), 2001). A mix of two drums, and so not
/// named after either. No measured decay was found.
const HAND_DRUM: Kind = Kind {
    modes: &[
        m(0, 1, 1.0, 0.35),
        m(0, 1, 0.24, 0.4),
        m(1, 1, 1.41, 0.35),
        m(0, 2, 1.81, 0.25),
        m(1, 2, 2.51, 0.2),
        m(3, 1, 2.7, 0.25),
        m(2, 2, 3.07, 0.18),
        m(4, 1, 3.3, 0.18),
        m(0, 3, 3.6, 0.12),
        m(5, 1, 3.9, 0.14),
    ],
    hz: 313.0,
    top: 7000.0,
    high_ring: 0.045,
    falls: [0.02, 0.04],
    touch: [0.007, 0.0005],
    usual: [0.5, 0.4],
    wires: None,
};

/// How far a push at the rim may lie, as a share of the way from the middle: at
/// the rim itself the skin does not move.
const OUTERMOST: f32 = 0.94;

/// A stick has a width, so the middle is never struck alone.
const INNERMOST: f32 = 0.06;

/// The place and the stick as a share of the skin's radius.
fn from_middle(place: f32) -> f32 {
    (1.0 - place).clamp(INNERMOST, OUTERMOST)
}

/// How many modes a drum has, the drawn ones included.
const MODES: usize = 32;

/// How long a hand that lies on the skin by `damp`, from 0 to 1, takes to stop it, in
/// seconds for 60 dB.
fn pressed_for(damp: f32) -> f32 {
    3.0 * (0.03f32 / 3.0).powf(damp)
}

/// Samples between two looks at what has changed.
const LOOK: u32 = 32;

/// The loudness every note is brought to at full strength, as an amplitude.
const LOUD: f32 = 0.16;

/// The highest one note may reach, as [`Reach`] guesses it.
const MOST: f32 = 0.45;

/// The highest the skin may reach when a blow lands while it still rings.
const MOST_TOGETHER: f32 = 0.8;

/// How high a sum of modes reaches. All of them at once is their sum, which
/// hardly ever happens, and the root of their squares is too little. This is
/// the mean of the two, as a ratio.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Reach {
    sum: f32,
    squares: f32,
}

impl Reach {
    /// Adds a mode of this height.
    fn add(&mut self, height: f32) {
        self.sum += height;
        self.squares += height * height;
    }

    /// The guess.
    fn height(self) -> f32 {
        (self.sum * self.squares.sqrt()).sqrt()
    }
}

/// How much of the difference in loudness between sticks and places is taken
/// away.
const EVENED: f32 = 0.7;

/// How long the ear adds up a short sound, in seconds.
const LOUDNESS_SECONDS: f32 = 0.2;

/// How the touch follows the speed of the blow: with the speed to this power, as
/// for a contact that stiffens as Hertz found.
const HERTZ: f32 = -0.2;

/// The most the skin can be stretched. A full blow gives 1.
const MOST_PULL: f32 = 1.5;

/// The shape of a mode at `r` from the middle, from -0.6 to 1.
fn moves(mode: &Mode, r: f32) -> f32 {
    bessel(mode.across, f64::from(mode.rim * r)) as f32
}

/// The loudness of the drawn modes together compared with the rest, for a blow that
/// wakes every mode alike.
const HIGH_LEVEL: f32 = 0.9;

/// How high a mode at `hz` goes while a push of `seconds` is on it, compared with a
/// push in no time at all. Under a long push the skin follows the stick, and
/// that is higher than what rings on after it.
fn pushed(hz: f32, seconds: f32) -> f32 {
    1.0 / (1.0 + PI * hz * seconds)
}

/// One mode as it is tuned now.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Heard {
    hz: f32,
    seconds: f32,
    level: f32,
}

/// How much of its height the swing keeps from one look to the next, at 48 kHz.
const SWING_KEEPS: f32 = 0.97;

/// One drum.
///
/// ```
/// use loom_dsp::skins::{Instrument, Settings, Skin};
///
/// let mut skin = Skin::new(48_000.0, 1);
/// let tom = Settings::usual(Instrument::Tom, 110.0);
/// let first = skin.tick(&tom, Some(1.0));
/// assert!(first.is_finite());
/// assert!((0..480).any(|_| skin.tick(&tom, None) != 0.0));
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Skin {
    instrument: Instrument,
    rate: f32,
    ring: Ring<MODES>,
    modes: [Heard; MODES],
    mallet: Mallet,
    hz: f32,
    /// What brings a usual blow on this note to [`LOUD`], and how loud it is
    /// before that. It is part of the blow and not of the modes, so a note that
    /// still rings keeps its level when the skin is tuned to the next.
    even: f32,
    usual: f32,
    made: Option<[f32; 2]>,
    /// How far blows have stretched the skin, from 0, and how much of it stays
    /// from one look to the next.
    pull: f32,
    eases: f32,
    /// How much sharper the modes are now.
    sharp: f32,
    held: f32,
    wait: u32,
    rattle: Rattle,
    /// What is left of another drum that a stroke cut off.
    parting: Parting,
    /// The highest sample since the last look, and how far it swings.
    highest: f32,
    swing: f32,
    swing_keeps: f32,
}

impl Skin {
    /// A drum at rest, at a sample rate above 0. `seed`, which is not 0, picks
    /// the noise of the wires.
    #[inline]
    #[must_use]
    pub fn new(rate: f32, seed: u32) -> Self {
        debug_assert!(rate > 0.0);
        let mut skin = Self {
            instrument: Instrument::Tom,
            rate,
            ring: Ring::new(rate),
            modes: [Heard::default(); MODES],
            mallet: Mallet::new(),
            hz: 0.0,
            even: 1.0,
            usual: 1.0,
            made: None,
            pull: 0.0,
            eases: 0.0,
            sharp: 1.0,
            held: 1.0,
            wait: 0,
            rattle: Rattle::new(rate, seed),
            parting: Parting::new(rate),
            highest: 0.0,
            swing: 0.0,
            swing_keeps: SWING_KEEPS.powf(48_000.0 / rate),
        };
        skin.become_one(Instrument::Tom);
        skin
    }

    /// Back to the state of [`new`](Self::new) with `seed`.
    #[inline]
    pub fn reset(&mut self, seed: u32) {
        *self = Self::new(self.rate, seed);
    }

    /// Starts the noise of the wires again from `seed`, which is not 0. The
    /// skin rings on.
    #[inline]
    pub fn reseed(&mut self, seed: u32) {
        debug_assert!(seed != 0);
        self.rattle.seed = seed;
    }

    /// How far it swings now, near 1 for a hard stroke.
    #[inline]
    #[must_use]
    pub const fn swing(&self) -> f32 {
        self.swing
    }

    /// How far the wires are thrown now, near 1 after a hard stroke, and 0 on a
    /// drum with none.
    #[inline]
    #[must_use]
    pub fn rattles(&self) -> f32 {
        self.rattle.landing / MOST
    }

    /// Which drum it is since the last stroke.
    #[inline]
    #[must_use]
    pub const fn instrument(&self) -> Instrument {
        self.instrument
    }

    /// Turns into `instrument`, at rest.
    fn become_one(&mut self, instrument: Instrument) {
        self.instrument = instrument;
        self.ring.stop();
        self.hz = 0.0;
        self.made = None;
        self.pull = 0.0;
        self.sharp = 1.0;
        self.eases = (-(LOOK as f32) / (instrument.kind().falls[1] * self.rate)).exp();
        self.rattle.rest();
    }

    /// How long a stick pushes, in seconds, for a full blow.
    fn touch(&self, hardness: f32) -> f32 {
        let [soft, hard] = self.instrument.kind().touch;
        soft * (hard / soft).powf(hardness)
    }

    /// How much of a push mode `k` takes at `r` from the middle.
    fn takes(&self, k: usize, r: f32) -> f32 {
        match self.instrument.kind().modes.get(k) {
            Some(mode) => moves(mode, r),
            // Each drawn mode stands for many, so no place leaves it out. There
            // are more of them that move near the rim.
            None => 0.3 * (1.0 + r) * if k.is_multiple_of(2) { 1.0 } else { -1.0 },
        }
    }

    /// Works out each mode for this note, before it is evened out.
    fn lay_out(&mut self) {
        let kind = self.instrument.kind();
        let smaller = (kind.hz / self.hz).sqrt();
        let measured = kind.modes.len();
        let last = self.hz * kind.modes[measured - 1].ratio;
        let many = (MODES - measured) as f32;
        for k in 0..MODES {
            self.modes[k] = if let Some(mode) = kind.modes.get(k) {
                Heard {
                    hz: self.hz * mode.ratio,
                    seconds: mode.ring * smaller,
                    level: 1.0,
                }
            } else {
                // Even steps in pitch, each moved by a share of a step that
                // never repeats.
                let i = (k - measured) as f32;
                let way = (i + 0.5 + 0.8 * ((i * 0.618_034).fract() - 0.5)) / many;
                let hz = last * 1.08 * (kind.top / last).powf(way);
                Heard {
                    hz,
                    seconds: kind.high_ring * smaller * (1000.0 / hz).powf(0.7),
                    level: HIGH_LEVEL / many.sqrt(),
                }
            };
            if self.modes[k].hz > 19_000.0 {
                self.modes[k].level = 0.0;
            }
        }
        // Brings the note to one loudness, struck as it usually is.
        let touch = self.touch(kind.usual[0]);
        let r = from_middle(kind.usual[1]);
        let [loud, most] = self.wakes(touch, r);
        let even = (LOUD / loud).min(MOST / most);
        self.even = even;
        self.usual = loud;
    }

    /// How loud a full blow is that pushes for `touch` seconds at `r` from the
    /// middle, and how high its modes reach.
    fn wakes(&self, touch: f32, r: f32) -> [f32; 2] {
        let (mut loud, mut reach) = (0.0, Reach::default());
        for (k, mode) in self.modes.iter().enumerate() {
            let height = mode.level * self.takes(k, r).abs();
            let rings = height * wakes(mode.hz, touch);
            let falls = 2.0 * LN_1000 / mode.seconds;
            let time = (1.0 - (-falls * LOUDNESS_SECONDS).exp()) / (falls * LOUDNESS_SECONDS);
            loud += (rings * heard(mode.hz)).powi(2) * time;
            reach.add(rings.max(height * pushed(mode.hz, touch)));
        }
        [loud.sqrt(), reach.height()]
    }

    /// What the strength of a blow is multiplied by. A hard stick wakes many
    /// more modes than a soft one, and a blow near the rim wakes few. Most of
    /// that is evened out, so a control changes the sound more than the level.
    fn evens(&self, touch: f32, r: f32) -> f32 {
        let [loud, most] = self.wakes(touch, r);
        let mut rings = Reach::default();
        (0..MODES).for_each(|k| rings.add(self.ring.height(k)));
        // A skin that is stretched already moves less for the next blow.
        let room = (MOST_TOGETHER - rings.height()).clamp(0.1, MOST);
        (self.even * (self.usual / loud).powf(EVENED)).min(room / most)
    }

    /// Strikes the skin.
    fn strike(&mut self, hardness: f32, place: f32, velocity: f32) {
        let r = from_middle(place);
        (0..MODES).for_each(|k| self.ring.take(k, self.takes(k, r)));
        let touch = self.touch(hardness);
        let strength = velocity * self.evens(touch, r);
        self.mallet
            .strike(touch * velocity.max(0.01).powf(HERTZ), strength, self.rate);
        self.pull = (self.pull + velocity * velocity).min(MOST_PULL);
    }

    /// Follows the note, the settings, and the stretch of the skin.
    fn look(&mut self, hz: f32, drop: f32, ring: f32, damp: f32) {
        let moved = self.hz != hz || self.made.is_none();
        if moved {
            self.hz = hz;
            self.lay_out();
        }
        self.pull = flushed(self.pull * self.eases);
        // The pitch goes with the root of the tension, and the stretch with the
        // square of how far the skin moves (Fletcher and Bassett, 1978, eq. 7).
        let full = (1.0 + self.instrument.kind().falls[0]).powi(2) - 1.0;
        let sharp = if self.pull < 1e-4 {
            1.0
        } else {
            (1.0 + drop * full * self.pull).sqrt()
        };
        let wanted = Some([hz, ring]);
        if moved || self.made != wanted || self.sharp != sharp {
            self.made = wanted;
            self.sharp = sharp;
            for (k, mode) in self.modes.iter().enumerate() {
                self.ring.set(k, mode.hz * sharp, mode.seconds * ring, mode.level);
            }
        }
        self.ring.rest();
        self.held = if damp > 0.0 {
            (-LN_1000 / (pressed_for(damp) * self.rate)).exp()
        } else {
            1.0
        };
    }
}

impl Skin {
    /// The next sample. `strike` is the strength of a stroke that lands now, from
    /// 0 to 1.
    ///
    /// The drum, the stick, and the place act at the next stroke. The other
    /// settings act at once, with no click.
    #[inline]
    pub fn tick(&mut self, settings: &Settings, strike: Option<f32>) -> f32 {
        debug_assert!(settings.hz > 0.0 && settings.ring > 0.0);
        let Settings {
            hz, drop, ring, damp, ..
        } = *settings;
        if let Some(velocity) = strike {
            if self.instrument != settings.instrument {
                self.parting.cut();
                self.become_one(settings.instrument);
            }
            // The note is laid out first, as the strength of the blow asks
            // which modes it wakes.
            self.look(hz, drop, ring, damp);
            self.strike(settings.hardness, settings.place, velocity);
            self.wait = 0;
        }
        if self.wait == 0 {
            self.wait = LOOK;
            self.look(hz, drop, ring, damp);
            self.swing = flushed((self.highest / MOST).max(self.swing * self.swing_keeps));
            self.highest = 0.0;
        }
        self.wait -= 1;
        let (push, keep) = self.mallet.tick();
        let mut skin = self.ring.tick(push, keep * self.held);
        self.highest = self.highest.max(skin.abs());
        if let Some(wires) = &self.instrument.kind().wires {
            skin += self.rattle.tick(skin, wires, [settings.snares, settings.tension, damp]);
        }
        self.parting.tick(skin)
    }
}

/// Snares that rattle on a skin: noise that follows how far the skin throws
/// them.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Rattle {
    seed: u32,
    /// The throw, followed twice, so the wires land late.
    thrown: f32,
    landing: f32,
    rises: f32,
    sinks: f32,
    /// Two filters on each side keep the noise between 1 and 5 kHz or so: the
    /// wires are too light to make much sound below that.
    low: [f32; 2],
    high: [f32; 2],
    low_share: f32,
    high_share: f32,
    /// White noise has its strength spread up to half the sample rate, so it
    /// gets taller with the rate to be as strong in each octave.
    size: f32,
}

impl Rattle {
    /// Wires at rest.
    fn new(rate: f32, seed: u32) -> Self {
        debug_assert!(seed != 0);
        Self {
            seed,
            thrown: 0.0,
            landing: 0.0,
            rises: per_sample(0.002, rate),
            sinks: per_sample(0.02, rate),
            low: [0.0; 2],
            high: [0.0; 2],
            low_share: at_rate(0.15, rate),
            high_share: at_rate(0.5, rate),
            size: (rate / 48_000.0).sqrt(),
        }
    }

    /// Stills the wires. Their noise goes on from where it is.
    fn rest(&mut self) {
        self.thrown = 0.0;
        self.landing = 0.0;
    }

    /// What the wires add while the skin is at `skin`.
    #[inline]
    fn tick(&mut self, skin: f32, wires: &Wires, [snares, tension, damp]: [f32; 3]) -> f32 {
        // Tighter wires need more to leave the skin, and come back sooner. A
        // hand that holds the drum stops them too.
        let from = wires.from * (0.3 + 1.7 * tension) * 0.5;
        let over = (skin.abs() - from).max(0.0);
        let share = if over > self.thrown {
            self.rises
        } else {
            self.sinks * (0.5 + 1.2 * tension) * (1.0 + 4.0 * damp)
        };
        self.thrown = flushed(self.thrown + share * (over - self.thrown));
        self.landing = flushed(self.landing + self.rises * (self.thrown - self.landing));
        if self.landing < 1e-6 {
            // Too little to hear, and never so small that it slows the processor.
            return 0.0;
        }
        let hiss = next_white(&mut self.seed) * self.size;
        self.high[0] += self.high_share * (hiss - self.high[0]);
        self.high[1] += self.high_share * (self.high[0] - self.high[1]);
        self.low[0] += self.low_share * (self.high[1] - self.low[0]);
        let cut = self.high[1] - self.low[0];
        self.low[1] += self.low_share * (cut - self.low[1]);
        (cut - self.low[1]) * self.landing * wires.level * snares
    }
}

#[cfg(test)]
mod tests;
