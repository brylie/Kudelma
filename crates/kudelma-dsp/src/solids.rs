//! Struck and plucked solids. One model, with the numbers of each
//! instrument in a `Kind`.
//!
//! - A solid rings as a few modes. The maker of a marimba cuts an arch under
//!   each bar until the second mode is in tune with the first. A bell's and a
//!   bowl's modes stay out of tune with each other, and that is their sound.
//! - No bell or bowl is quite round, so a mode is two that are nearly alike,
//!   and they beat.
//! - Where the mallet lands sets how much each mode takes, by the shape the bar
//!   bends in. The shapes are those of a bar of even thickness, as
//!   [`crate::modal`] has them. An arched bar's differ a little.
//! - A thumb bends a tine and lets go. High modes take less of that than of a
//!   blow.
//! - A tube under a bar, tuned to the first mode, makes that mode louder and
//!   takes its energy sooner.
//! - A vibraphone's motor opens and shuts the tubes. Here that is a
//!   [`resonator`](Settings::resonator) that moves.
//! - On the glockenspiel the mallet wakes a group of short upper tones
//!   near C6. See the contact measurements in the Bars and Bells specification,
//!   which covers the Bars and Bells modules.

mod contact;
mod tables;
use crate::modal::beam;
use crate::ring::{LN_1000, Mallet, Ring, heard, wakes};
use crate::share::{Parting, both, through};
use contact::Contact;
use tables::*;

/// Which solid rings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Instrument {
    /// Wooden bars cut to 1 : 4 : 10, over tubes.
    Marimba,
    /// Short, hard bars cut to 1 : 3, over tubes.
    Xylophone,
    /// Aluminium bars over tubes, with dampers.
    Vibraphone,
    /// Flat steel bars.
    Glockenspiel,
    /// Hung brass tubes, whose pitch is heard where no mode is.
    TubularBells,
    /// A metal bowl, whose modes are pairs that beat.
    SingingBowl,
    /// Steel tines plucked with a thumb.
    Kalimba,
    /// Steel plates over wooden boxes, struck with felt.
    Celesta,
    /// A fork and a tube struck with a clapper.
    HandChimes,
    /// Short metal tubes with a strong fundamental.
    TubularGlockenspiel,
    /// Wooden keys with buzzing gourd resonators.
    Balafon,
}

impl Instrument {
    /// Every instrument, in the order of a list.
    pub const ALL: [Self; 11] = [
        Self::Marimba,
        Self::Xylophone,
        Self::Vibraphone,
        Self::Glockenspiel,
        Self::TubularBells,
        Self::SingingBowl,
        Self::Kalimba,
        Self::Celesta,
        Self::HandChimes,
        Self::TubularGlockenspiel,
        Self::Balafon,
    ];

    /// Its numbers.
    const fn kind(self) -> &'static Kind {
        match self {
            Self::Marimba => &MARIMBA,
            Self::Xylophone => &XYLOPHONE,
            Self::Vibraphone => &VIBRAPHONE,
            Self::Glockenspiel => &GLOCKENSPIEL,
            Self::TubularBells => &TUBULAR_BELLS,
            Self::SingingBowl => &SINGING_BOWL,
            Self::Kalimba => &KALIMBA,
            Self::Celesta => &CELESTA,
            Self::HandChimes => &HAND_CHIMES,
            Self::TubularGlockenspiel => &TUBULAR_GLOCKENSPIEL,
            Self::Balafon => &BALAFON,
        }
    }

    /// Whether it can be struck at a place of the player's choice: a bar that
    /// is free at both ends.
    #[inline]
    #[must_use]
    pub const fn has_place(self) -> bool {
        matches!(self.kind().start, Start::Bar)
    }

    /// Whether a tube stands under its bars.
    #[inline]
    #[must_use]
    pub const fn has_resonator(self) -> bool {
        self.kind().tube[1] < 1.0
    }

    /// Whether its modes are pairs that beat.
    #[inline]
    #[must_use]
    pub const fn beats(self) -> bool {
        matches!(self, Self::TubularBells | Self::SingingBowl)
    }

    /// Whether the real one has dampers that stop a note when the key is let
    /// go.
    #[inline]
    #[must_use]
    pub const fn has_damper(self) -> bool {
        self.kind().damper.is_some()
    }

    /// Its partials on the solid that plays `hz`: each one's pitch as a ratio
    /// to the note, and whether it is a pair that beats.
    #[inline]
    pub fn partials(self, hz: f32) -> impl Iterator<Item = (f32, bool)> {
        self.kind().partials.iter().map(move |p| (p.ratio_at(hz), p.pair))
    }

    /// Its tones on the solid that plays `hz` with the player's `beats`: the
    /// numbers the solid is tuned to, for a picture of them. A pair's second
    /// mode is [`Tone::beat`] hertz above the first, and 0.6 as loud.
    #[inline]
    pub fn tones(self, hz: f32, beats: f32) -> impl Iterator<Item = Tone> {
        let kind = self.kind();
        kind.partials.iter().map(move |p| Tone {
            ratio: p.ratio_at(hz),
            level: p.level,
            beat: p.pair.then(|| kind.apart(p, beats)),
            upper: if p.pair { SECOND } else { 0.0 },
        })
    }

    /// How long its first mode takes to fall 60 dB at `hz`, in seconds, with
    /// its tube open: the real one's, which [`Settings::ring`] multiplies.
    #[inline]
    #[must_use]
    pub fn rings_for(self, hz: f32) -> f32 {
        let [outside, wood, inside] = self.kind().loss;
        LN_1000 / (outside + wood * hz + inside * hz * hz)
    }

    /// Relative lifetime of the lowest mode of the instrument in the
    /// solo modules. Our fit to VCSL 1.2.2 RC (2027), described in
    /// docs/research/2027-01-01-vcsl-survey.md. Keep the mallet transient
    /// short even on a bar whose fundamental rings twice as long.
    fn sustain(self, hz: f32) -> f32 {
        match self {
            Self::Marimba => 2.0,
            Self::Xylophone => (2093.0 / hz).clamp(2.2, 4.0),
            Self::Vibraphone => (950.0 / hz).clamp(1.15, 2.0),
            Self::Glockenspiel => (1046.5 / hz).clamp(0.8, 1.0),
            _ => 1.0,
        }
    }

    /// How far its tube is open when the player asks for `resonator`. One that has no
    /// tube is as if it were always open.
    fn tube_at(self, resonator: f32) -> f32 {
        if self.has_resonator() { resonator } else { 1.0 }
    }

    /// How long its first mode rings with the tube open by `tube`, compared with the open
    /// one: a closed tube takes less from the bar.
    fn longer_at(self, tube: f32) -> f32 {
        let longer = self.kind().tube[0];
        longer + (1.0 - longer) * tube
    }
}

/// The three balafon beaters in order from soft to hard. The
/// player's hardness adjusts the contact time around each beater.
#[inline]
#[must_use]
pub fn balafon_hardness(mallet: f32, hardness: f32) -> f32 {
    let centre = if mallet < 0.5 {
        0.24
    } else if mallet < 1.5 {
        0.5
    } else {
        0.76
    };
    centre + (hardness - 0.5) * 0.48
}

/// What a solid is told.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Settings {
    /// Which solid the next strike plays.
    pub instrument: Instrument,
    /// The note the next strike plays, in hertz, above 0.
    pub hz: f32,
    /// The mallet of the next strike, from 0, the softest, to 1, the hardest.
    /// 0.5 is the instrument's usual one.
    pub hardness: f32,
    /// Where the next strike lands on a bar, from 0 at its end to 1 in its
    /// middle. The others are struck where they always are.
    pub place: f32,
    /// How long it rings, as a multiple of the real one's time, above 0.
    pub ring: f32,
    /// How firmly a mallet or a hand stays on it, from 0 to 1.
    pub damp: f32,
    /// How far the tube under a bar is open, from 0 to 1.
    pub resonator: f32,
    /// How fast the lowest pair of modes beats, in hertz, from 0.
    pub beats: f32,
}

impl Settings {
    /// `instrument` as it is usually played, at `hz`.
    #[inline]
    #[must_use]
    pub const fn usual(instrument: Instrument, hz: f32) -> Self {
        Self {
            instrument,
            hz,
            hardness: 0.5,
            place: 2.0 * USUAL_PLACE,
            ring: 1.0,
            damp: 0.0,
            resonator: 1.0,
            beats: 1.0,
        }
    }

    /// How long the note takes to fall by 60 dB with all of this, in seconds.
    #[inline]
    #[must_use]
    pub fn rings(&self) -> f32 {
        self.rings_with(1.0)
    }

    /// Count the player's damping after the bar's natural loss.
    fn rings_with(&self, sustain: f32) -> f32 {
        let tube = self.instrument.tube_at(self.resonator);
        let rings = self.instrument.rings_for(self.hz) * self.ring * self.instrument.longer_at(tube) * sustain;
        if self.damp > 0.0 {
            both(rings, pressed_for(self.damp))
        } else {
            rings
        }
    }
}

/// One partial of a bar.
#[derive(Debug, PartialEq)]
struct Partial {
    /// Its pitch as a ratio to the first.
    ratio: f32,
    /// How loud it is for a blow that wakes every mode alike.
    level: f32,
    /// How long it rings as a share of the first.
    ring: f32,
    /// Two note frequencies and the ratio at the higher one. Shorter
    /// bars have different ratios of their upper modes.
    slides: Option<(f32, f32, f32)>,
    /// Whether it is two modes that beat.
    pair: bool,
}

/// The marimba's top note, C7 in hertz.
const TOP: f32 = 2093.0;

/// One tone of an instrument: a mode, or a pair of modes that beat.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tone {
    /// Its pitch as a ratio to the note.
    pub ratio: f32,
    /// How loud it is for a blow that wakes every mode alike, from the table.
    pub level: f32,
    /// For a pair, how far apart its two modes are in hertz, which is how many
    /// times a second they beat; `None` for a single mode.
    pub beat: Option<f32>,
    /// For a pair, the upper mode's level as a share of the lower's, as the
    /// solid mixes them; 0 for a single mode.
    pub upper: f32,
}

impl Partial {
    /// A marimba partial that reaches `ratio` at the highest bar.
    const fn slides(self, hz: f32, ratio: f32) -> Self {
        self.between(hz, TOP, ratio)
    }

    /// The ratio changes between two notes, in even steps on a log scale.
    const fn between(self, low: f32, high: f32, ratio: f32) -> Self {
        Self {
            slides: Some((low, high, ratio)),
            ..self
        }
    }

    /// This partial as two that beat.
    const fn pair(self) -> Self {
        Self { pair: true, ..self }
    }

    /// Its ratio on the bar that plays `hz`.
    fn ratio_at(&self, hz: f32) -> f32 {
        let Some((from, high, to)) = self.slides else {
            return self.ratio;
        };
        let way = ((hz / from).ln() / (high / from).ln()).clamp(0.0, 1.0);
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
#[derive(Debug, PartialEq)]
struct Kind {
    /// Its partials, the transverse modes of the bar first.
    partials: &'static [Partial],
    /// How fast the first mode dies, with its tube: `a + c f + b f²`, in nepers
    /// a second. `a` is what the cords and the tube take, and `b` is the loss
    /// inside the material (A. Chaigne and V. Doutaut, *JASA* 101(1), 1997, as
    /// T. D. Rossing, *Acoust. Sci. & Tech.* 22(3), 2001, tells it). `c` is 0
    /// but for the marimba, whose recorded bars lose in step with their pitch.
    loss: [f32; 3],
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
    /// The mallet it is usually played with, from 0, the softest, to 1.
    hardness: f32,
    /// How fast a mallet's touch gets shorter with pitch: with the pitch to
    /// minus this power, [`TOUCH_FALLS`] where no recording says otherwise.
    /// `None` is one mallet for every bar, as a recorded player used: its
    /// touch is the same on each, but in a full blow never longer than half
    /// a swing of the note: the bar pushes the mallet off as it comes back.
    /// The half is our own round number. A softer blow still touches
    /// longer, by `stiffens`, as the recorded soft strokes do.
    falls: Option<f32>,
    /// How the touch follows the speed of the blow: with the speed to this
    /// power. [`HERTZ`] for a solid head, [`WOUND`] for a wound one.
    stiffens: f32,
}

impl Kind {
    /// How far apart the two modes of `pair` are, in hertz, for the player's
    /// `beats`: a higher pair is further apart, as a tube's are, and a pair
    /// at the note itself beats at `beats`.
    fn apart(&self, pair: &Partial, beats: f32) -> f32 {
        beats * (pair.ratio / self.partials[0].ratio.max(1.0)).sqrt()
    }
}

/// How fast a mallet's touch gets shorter with pitch. The bar itself hardly
/// changes it. Players do: they take harder mallets for higher bars, as a soft
/// one cannot wake them at all.
const TOUCH_FALLS: f32 = 0.8;

/// How the touch follows the speed of the blow, for a contact that stiffens as
/// Hertz found for two round bodies: with the speed to this power.
///
/// A contact whose force grows as its squeeze to the power `p` lasts as the
/// speed to the power `(1 - p) / (1 + p)`: the energy of the blow sets the
/// deepest squeeze, and the time is that depth over the speed. Hertz's `p` is
/// 3/2.
const HERTZ: f32 = -0.2;

/// The same for a head wound with yarn or cord, which stiffens faster than a
/// solid one as a harder blow presses the winding flat. Our own fit: the
/// marimba of the Versilian Community Sample Library, struck soft, medium,
/// and loud, loses 20 to 30 dB of its second mode against its first from loud
/// to soft, which a touch about three times longer gives. That is a `p` near
/// 2.2.
const WOUND: f32 = -0.375;

/// The loudness every note is brought to at full strength, as an amplitude.
const LOUD: f32 = 0.16;

/// How long the ear adds up a short sound, in seconds.
const LOUDNESS_SECONDS: f32 = 0.2;

/// The most one note's first moments may reach.
const MOST: f32 = 0.5;

/// The most the same note may reach with the hardest mallet. It holds back only
/// notes far above an instrument's range, which its usual mallet hardly wakes:
/// made as loud as the others, they would be deafening with a hard one.
const HARDEST_MOST: f32 = 0.9;

/// The place along the bar that a note is played at unless it is moved, as a
/// share of the length from one end.
const USUAL_PLACE: f32 = 0.42;

/// The free bar's roots for its first transverse modes (P. M. Morse,
/// *Vibration and Sound*, 1948), as in `kudelma_dsp::modal`.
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

/// The modes of a solid with no pairs, which costs half as much.
const FEW: usize = 8;

/// How loud the second mode of a pair is compared with the first. Two alike would
/// cancel to silence at each beat, which no real bowl does.
const SECOND: f32 = 0.6;

/// How fast a hand stops a solid that has no damper, in seconds: the
/// vibraphone's time. Our own choice.
const HAND: f32 = 0.18;

/// How long a mallet pressed on a solid by `damp`, from 0 to 1, takes to stop it, in
/// seconds for 60 dB.
fn pressed_for(damp: f32) -> f32 {
    3.0 * (0.04f32 / 3.0).powf(damp)
}

/// Samples between two looks at what has changed.
const LOOK: u32 = 32;

/// One struck or plucked solid.
///
/// ```
/// use kudelma_dsp::solids::{Instrument, Settings, Solid};
///
/// let mut solid = Solid::new(48_000.0);
/// let marimba = Settings::usual(Instrument::Marimba, 261.63);
/// let first = solid.tick(&marimba, Some(1.0), true);
/// assert!(first.is_finite());
/// assert!((0..480).any(|_| solid.tick(&marimba, None, true) != 0.0));
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Solid {
    /// Use the solo bar measurements, leaving the family tables intact.
    solo: bool,
    instrument: Instrument,
    rate: f32,
    ring: Ring<MODES>,
    contact: Contact,
    mallet: Mallet,
    hz: f32,
    /// The pitch, ring, tube, and beats the modes are tuned to.
    made: Option<[f32; 4]>,
    /// What a mallet or a thumb that stays, and the damper, leave in each
    /// sample.
    held: f32,
    let_go: f32,
    /// The gain of the first mode with the tube open. The tubes make only this
    /// mode louder, so only it follows the resonator.
    first: f32,
    /// Fraction of the resonator's air response reached since the blow.
    filling: f32,
    /// What is left of a note that another one cut off.
    parting: Parting,
    wait: u32,
}

impl Solid {
    /// A solid at rest, at a sample rate above 0.
    #[inline]
    #[must_use]
    pub fn new(rate: f32) -> Self {
        debug_assert!(rate > 0.0);
        let mut solid = Self {
            solo: false,
            instrument: Instrument::Marimba,
            rate,
            ring: Ring::new(rate),
            contact: Contact::new(rate),
            mallet: Mallet::new(),
            hz: 440.0,
            made: None,
            held: 1.0,
            let_go: 1.0,
            first: 0.0,
            filling: 1.0,
            parting: Parting::new(rate),
            wait: 0,
        };
        solid.become_one(Instrument::Marimba);
        solid
    }

    /// A solid with the measured sustain of the solo bars.
    #[must_use]
    #[inline]
    pub fn solo(rate: f32) -> Self {
        Self {
            solo: true,
            ..Self::new(rate)
        }
    }

    /// Lifetime of the first mode for this solid with the given controls.
    #[must_use]
    #[inline]
    pub fn rings(&self, settings: &Settings) -> f32 {
        let sustain = if self.solo {
            settings.instrument.sustain(settings.hz)
        } else {
            1.0
        };
        settings.rings_with(sustain)
    }

    /// Silence the solid and keep its choice of bar measurements.
    #[inline]
    pub fn reset(&mut self) {
        *self = Self {
            solo: self.solo,
            ..Self::new(self.rate)
        };
    }

    /// How far it swings now: the height of all its modes together, which is
    /// near 0.5 at most for one full strike at the usual settings.
    #[inline]
    #[must_use]
    pub fn swing(&self) -> f32 {
        (0..MODES).map(|k| self.ring.height(k)).sum()
    }

    /// Which solid it is since the last strike.
    #[inline]
    #[must_use]
    pub const fn instrument(&self) -> Instrument {
        self.instrument
    }

    /// Turns into `instrument`, at rest.
    fn become_one(&mut self, instrument: Instrument) {
        self.instrument = instrument;
        self.ring = Ring::new(self.rate);
        self.contact = Contact::new(self.rate);
        self.made = None;
        let seconds = instrument.kind().damper.unwrap_or(HAND);
        self.let_go = (-LN_1000 / (seconds * self.rate)).exp();
    }

    /// How long a mallet of `hardness` from 0 to 1 touches the solid, in
    /// seconds, for a full blow.
    fn touch(&self, hardness: f32) -> f32 {
        let [soft, hard] = self.instrument.kind().touch;
        let touch = soft * (hard / soft).powf(hardness);
        match self.instrument.kind().falls {
            Some(falls) => touch * (self.hz / 440.0).powf(-falls),
            None => touch.min(0.5 / self.hz),
        }
    }

    /// The mallet that `relative` asks for, where 0.5 is the usual one.
    fn mallet_of(&self, relative: f32) -> f32 {
        through([0.0, self.instrument.kind().hardness, 1.0], relative)
    }

    /// How much of a push partial `k` takes at `place`, a share of the length
    /// from one end.
    fn takes(&self, k: usize, place: f32) -> f32 {
        let kind = self.instrument.kind();
        match kind.start {
            Start::Bar if self.instrument == Instrument::Balafon && k >= 3 => moves(0, place),
            Start::Bar => moves(k, place),
            Start::Blow => 1.0,
            // A bent tine lets go of a place, not of a speed, so a mode takes
            // less the faster it swings.
            Start::Pluck => 1.0 / kind.partials[k].ratio,
        }
    }

    /// Whether a partial at `hz` is low enough to play. One that 44.1 kHz could
    /// not hold is left out at every rate.
    fn plays(&self, hz: f32) -> bool {
        hz < 0.45 * self.rate.min(44_100.0)
    }

    /// Relative level of one mode. Fits to VCSL strikes across the keyboard.
    fn level(&self, k: usize, partial: &Partial) -> f32 {
        let scale = match self.instrument {
            Instrument::Balafon if matches!(k, 1 | 2) => (570.0 / self.hz).powi(3).clamp(0.32, 8.0),
            Instrument::TubularGlockenspiel if matches!(k, 1 | 2) => (self.hz / 2200.0).powi(2).clamp(0.55, 2.4),
            Instrument::Glockenspiel if k == 1 => {
                (self.hz / 1046.5).clamp(1.0, 2.0).powi(2) * (2093.0 / self.hz).clamp(0.5, 1.0).powi(2)
            }
            Instrument::Glockenspiel if k == 2 => (1046.5 / self.hz).clamp(1.0, 1.4).powi(3),
            _ => 1.0,
        };
        partial.level * scale
    }

    /// What brings this note to [`LOUD`]: from the level as the ear adds it up
    /// over a fifth of a second, struck at the usual place with the usual
    /// mallet.
    fn even(&self, decay: f32) -> f32 {
        let kind = self.instrument.kind();
        let (touch, hardest) = (self.touch(kind.hardness), self.touch(1.0));
        let (mut loud, mut most, mut hard) = (0.0, 0.0, 0.0);
        for (k, partial) in kind.partials.iter().enumerate() {
            let hz = self.hz * partial.ratio_at(self.hz);
            if !self.plays(hz) {
                continue;
            }
            let taken = self.level(k, partial) * self.takes(k, USUAL_PLACE).abs();
            let height = taken * wakes(hz, touch);
            let falls = 2.0 * LN_1000 / (decay * partial.ring);
            let time = (1.0 - (-falls * LOUDNESS_SECONDS).exp()) / (falls * LOUDNESS_SECONDS);
            loud += (height * heard(hz)).powi(2) * time;
            most += height;
            hard += taken * wakes(hz, hardest);
        }
        if most <= 0.0 {
            // A note too high for any partial is silent.
            return 0.0;
        }
        (LOUD / loud.sqrt()).min(MOST / most).min(HARDEST_MOST / hard.max(most))
    }

    /// Tunes the modes when the note or a setting is new.
    fn tune(&mut self, ring: f32, tube: f32, beats: f32) {
        let wanted = Some([self.hz, ring, tube, beats]);
        if self.made == wanted {
            return;
        }
        self.made = wanted;
        let kind = self.instrument.kind();
        let decay = self.instrument.rings_for(self.hz);
        let even = self.even(decay);
        let mut mode = 0;
        for (k, partial) in kind.partials.iter().enumerate() {
            let hz = self.hz * partial.ratio_at(self.hz);
            let (mut seconds, mut gain) = (decay * ring * partial.ring, self.level(k, partial) * even);
            if k == 0 {
                seconds *= self.instrument.longer_at(tube);
                if self.solo {
                    seconds *= self.instrument.sustain(self.hz);
                }
            }
            if !self.plays(hz) {
                gain = 0.0;
            }
            if partial.pair {
                // The louder one is the pitch, as the ear takes the stronger
                // of two tones that beat.
                // A higher pair is further apart, as a tube's are.
                let apart = kind.apart(partial, beats);
                let gain = gain / (1.0 + SECOND);
                self.ring.set(mode, hz, seconds, gain);
                self.ring.set(mode + 1, hz + apart, seconds, gain * SECOND);
                mode += 2;
            } else {
                self.ring.set(mode, hz, seconds, gain);
                mode += 1;
            }
        }
        if self.solo && self.instrument == Instrument::TubularBells {
            self.contact.tune_tube(self.hz, ring);
        }
        self.first = self.ring.gain(0);
    }

    /// Sets how much each mode takes of the blow that lands at `place`.
    fn aim(&mut self, place: f32) {
        let mut mode = 0;
        for (k, partial) in self.instrument.kind().partials.iter().enumerate() {
            for _ in 0..=usize::from(partial.pair) {
                self.ring.take(mode, self.takes(k, place));
                mode += 1;
            }
        }
    }

    /// The next sample. `strike` is the strength of a blow that lands now, from
    /// 0 to 1. While `free` is false a damper stops the solid.
    ///
    /// The instrument, the note, the mallet, and the place act at the next
    /// strike. The other settings act at once, and make no click if the caller
    /// moves the resonator smoothly.
    #[inline]
    pub fn tick(&mut self, settings: &Settings, strike: Option<f32>, free: bool) -> f32 {
        debug_assert!(settings.hz > 0.0 && settings.ring > 0.0 && settings.beats >= 0.0);
        if strike.is_some() {
            self.turn_to(settings);
        }
        let tube = self.instrument.tube_at(settings.resonator);
        if self.wait == 0 {
            self.wait = LOOK;
            self.tune(settings.ring, tube, settings.beats);
            self.ring.rest();
            self.contact.rest();
            self.held = if settings.damp > 0.0 {
                (-LN_1000 / (pressed_for(settings.damp) * self.rate)).exp()
            } else {
                1.0
            };
        }
        self.wait -= 1;
        if let Some(velocity) = strike {
            self.aim(0.5 * settings.place);
            let speed = velocity.max(0.01);
            let touch = self.touch(self.mallet_of(settings.hardness));
            let seconds = touch * speed.powf(self.instrument.kind().stiffens);
            let seconds = if self.instrument == Instrument::Glockenspiel {
                // The steel bar comes back to the mallet in about half a
                // swing. The softer the blow, the longer the contact.
                // Our own fit to VCSL Glockenspiel (2026).
                seconds.min(touch.max((0.6 - 0.2 * speed) / self.hz))
            } else {
                seconds
            };
            let force = if self.solo && self.instrument == Instrument::TubularBells {
                self.contact.strike_tube(settings, velocity)
            } else {
                velocity
            };
            self.mallet.strike(seconds, force, self.rate);
            if self.instrument == Instrument::Glockenspiel {
                let share = contact::focus(self.hz);
                // The short contact takes over the fourth mode around C6.
                // Two tones almost on top of one another beat too fast.
                let left = 1.0 - share;
                let soft = (1.0 - speed / 0.63).max(0.0).powi(2) * share;
                self.ring
                    .take(2, self.takes(2, 0.5 * settings.place) * (1.0 + soft * 6.2));
                self.ring
                    .take(1, self.takes(1, 0.5 * settings.place) * (1.0 - soft * 1.35).max(0.48));
                self.ring.take(3, self.takes(3, 0.5 * settings.place) * left);
                self.contact.strike(settings, velocity, self.first, self.rate);
            }
        }
        // In every sample, so that a tube that opens makes no click.
        let softer = self.instrument.kind().tube[1];
        if self.filling < 1.0 {
            // The air tone takes about 18 cycles to reach full strength.
            self.filling = (self.filling + self.hz / (18.0 * self.rate)).min(1.0);
            self.ring.louder(0, self.first * self.filling);
        } else {
            self.ring.louder(0, self.first * (softer + (1.0 - softer) * tube));
        }
        let (push, keep) = self.mallet.tick();
        let free = if free { self.held } else { self.held.min(self.let_go) };
        let rings = if self.instrument.beats() {
            self.ring.tick_first::<MODES>(push, keep * free)
        } else {
            self.ring.tick_first::<FEW>(push, keep * free)
        };
        let sound = if self.instrument == Instrument::Glockenspiel {
            rings + self.contact.tick(keep * free)
        } else if self.solo && self.instrument == Instrument::TubularBells {
            rings + self.contact.tick_tube(keep * free)
        } else {
            rings
        };
        self.parting.tick(sound)
    }

    /// Takes the instrument and the note of a strike. A solid keeps both until
    /// the next one, and what rang before gives way.
    fn turn_to(&mut self, settings: &Settings) {
        self.wait = 0;
        let other = self.instrument != settings.instrument;
        let same = !other && self.hz == settings.hz;
        // The fork and the lowest keys speak before the air does. A
        // repeated note shares the air already moving. Restarting its
        // rise would cut the ringing fundamental in one sample.
        self.filling = match settings.instrument {
            Instrument::HandChimes | Instrument::Balafon if same && self.ring.height(0) > 1e-5 => self.filling,
            Instrument::HandChimes => 0.15,
            Instrument::Balafon => ((settings.hz - 320.0) / 180.0).clamp(0.05, 1.0),
            _ => 1.0,
        };
        if same {
            return;
        }
        self.parting.cut();
        self.hz = settings.hz;
        if other {
            self.become_one(settings.instrument);
        } else {
            self.ring.stop();
            self.contact.stop();
        }
    }
}

#[cfg(test)]
mod tests;
