//! The loose parts of a rattle: pairs of jingles on their pins, each a thing of
//! its own.
//!
//! - **Parts that fly.** A loose part keeps its speed while the frame's speed
//!   changes, so it crosses its gap, meets a wall, and bounces with a share of
//!   its speed. Below a least speed it rests. Its weight pulls it to one wall.
//!   This is a ball that bounces on a moving table (P. J. Holmes, "The dynamics
//!   of repeated impacts with a sinusoidally vibrating table", *Journal of Sound
//!   and Vibration* 84(2), 1982), with a second wall. Grains in a shaken box
//!   cross and land in the same way (A. Sack and others, *Physical Review
//!   Letters* 111, 2013).
//! - **Tones of its own.** Each bounce wakes the tones of that part alone, as
//!   hard as it was fast (modal synthesis, as in [`ring`](crate::ring); a solid
//!   that is hit rings in its modes: K. van den Doel and D. K. Pai, "The sounds
//!   of physical shapes", *Presence* 7(4), 1998). A slow bounce touches for
//!   longer, and wakes less of what is high.
//! - **A jingle is a small plate.** Its tones stand in the ratios of a thin round
//!   plate with a free edge (A. W. Leissa, *Vibration of Plates*, 1969), which no
//!   two of are in tune.
//!
//! The parts move in every sample, with sums, products, and comparisons alone,
//! so the same strokes give the same bounces at any block size and on any
//! machine.

use crate::noise::next_white;
use crate::ring::Ring;
use crate::share::per_sample;

/// How many loose parts a rattle can have.
pub(super) const PARTS: usize = 8;

/// How many tones each has.
pub(super) const TONES: usize = 11;

/// The tones of a thin round plate with a free edge, as ratios to the lowest,
/// for a Poisson's ratio of 1/3. Solved from the condition of a free edge; the
/// five that Leissa's tables 2.5 and 2.6 print are within 0.1%.
const PLATE: [f32; 22] = [
    1.0,
    1.73,
    2.33,
    3.91,
    4.09,
    6.29,
    6.71,
    7.33,
    8.90,
    10.08,
    11.40,
    11.93,
    13.97,
    15.37,
    16.07,
    16.72,
    18.37,
    19.22,
    21.31,
    22.66,
    23.27,
    23.48,
];

/// The numbers of one kind of rattle. All of them are our own, but the plate's
/// ratios.
#[derive(Debug)]
pub(super) struct Rattle {
    /// How far a part can go, in metres, and how much that differs among them.
    pub gap: f32,
    pub gaps_differ: f32,
    /// The share of its speed a part keeps at a bounce, and how uneven that is
    /// from one bounce to the next.
    pub keeps: f32,
    pub rough: f32,
    /// What holds a part back as it slides, in 1/s.
    pub drag: f32,
    /// The speed below which a part rests, in metres a second.
    pub least: f32,
    /// The lowest tone of a jingle, in hertz, and how much the jingles differ.
    pub low: f32,
    pub lows_differ: f32,
    /// How long a tone at [`MIDDLE_HZ`] takes to fall 60 dB, in seconds.
    pub long: f32,
    /// Where a bounce at half the full speed has lost half of a tone, in hertz.
    pub soft: f32,
    /// What a bounce leaves of what rang in the part: the wall touches it.
    pub left: f32,
    /// How long the hand takes to stop: on the palm for a full stroke, and in
    /// the air for the lightest, in seconds.
    pub stops: [f32; 2],
    /// The fewest and the most parts that play.
    pub count: [usize; 2],
}

/// A tambourine's jingles: pairs of small brass discs, each pair on a pin in a
/// slot of the frame.
pub(super) const JINGLES: Rattle = Rattle {
    gap: 0.006,
    gaps_differ: 0.3,
    keeps: 0.45,
    rough: 0.3,
    drag: 3.0,
    least: 0.03,
    low: 900.0,
    lows_differ: 0.12,
    long: 0.3,
    soft: 8000.0,
    left: 0.4,
    stops: [0.002, 0.01],
    count: [2, PARTS],
};

/// The tone whose time to fall is [`Rattle::long`], in hertz. Higher ones fall
/// sooner, as the root of how much higher.
const MIDDLE_HZ: f32 = 3000.0;

/// The size of a jingle as a pitch, in hertz: it is as wide as a wavelength
/// there, and sends out little of what is lower.
const SENDS_HZ: f32 = 2200.0;

/// Where the highest tones begin to fall away, in hertz.
const TOP_HZ: f32 = 14_000.0;

/// The speed of a full stroke, in metres a second.
pub(super) const FULL: f32 = 1.5;

/// How hard a bounce can be, as a multiple of a full stroke's. A hand that
/// shakes as fast as it can throws no harder than this.
const HARDEST: f32 = 1.0;

/// How far the hand goes from the middle to one end of its range, in metres.
pub(super) const REACH: f32 = 0.15;

/// The pull of the earth, in metres a second squared.
const WEIGHT: f32 = 9.8;

/// The seed the parts are made from: every rattle of a kind is the same one.
const MADE_FROM: u32 = 0x9E37_79B9;

/// One tone: its pitch in hertz, its time to fall 60 dB in seconds, and its
/// level.
type Tone = (f32, f32, f32);

/// One loose part.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Part {
    gap: f32,
    keeps: f32,
    /// The share of the frame's movement it feels along its own line.
    feels: f32,
    /// The share of its weight that pulls it along that line.
    pull: f32,
    tones: [Tone; TONES],
}

/// The loose parts of one rattle, and what rings in them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Loose {
    parts: [Part; PARTS],
    place: [f32; PARTS],
    speed: [f32; PARTS],
    rings: [Ring<TONES>; PARTS],
    /// What a slow bounce loses of each tone: the square of its pitch over
    /// [`Rattle::soft`].
    high: [[f32; TONES]; PARTS],
    /// The settings each part is tuned to.
    tuned: [Option<[f32; 3]>; PARTS],
    /// Which part is looked at next.
    turn: usize,
    /// Whether anything rings in a part.
    rings_on: [bool; PARTS],
    /// The speed the hand still has to lose, and the share it loses in a sample.
    thrown: f32,
    throw: f32,
    rate: f32,
}

/// 1, more or less `spread`.
#[inline]
fn around(seed: &mut u32, spread: f32) -> f32 {
    1.0 + spread * next_white(seed)
}

impl Loose {
    /// The parts of `kind`, at rest.
    pub(super) fn new(kind: &Rattle, rate: f32) -> Self {
        let mut seed = MADE_FROM;
        let mut between = |from: f32, to: f32| from + (to - from) * (0.5 + 0.5 * next_white(&mut seed));
        let mut parts = [Part {
            gap: kind.gap,
            keeps: kind.keeps,
            feels: 1.0,
            pull: WEIGHT,
            tones: [(0.0, 1.0, 0.0); TONES],
        }; PARTS];
        for (b, part) in parts.iter_mut().enumerate() {
            part.gap = kind.gap * between(1.0 - kind.gaps_differ, 1.0 + kind.gaps_differ);
            part.keeps = kind.keeps * between(0.8, 1.2);
            // The slots stand round the ring, so each pair feels its own share
            // of the stroke and of its weight.
            part.feels = between(0.85, 1.0);
            part.pull = WEIGHT * between(0.3, 1.0);
            // Two discs in a slot, each with a lowest tone of its own. Each
            // sounds some of a plate's tones, and no two discs the same ones.
            let mut at = 0;
            for disc in 0..2 {
                let low = kind.low * between(1.0 - kind.lows_differ, 1.0 + kind.lows_differ);
                let takes = (TONES + 1 - disc) / 2;
                let picked =
                    (2..PLATE.len()).filter(|k| (k + b + 2 * disc) % 4 == 0 || (k * 7 + b * 3 + disc) % 5 == 0);
                for k in picked.take(takes) {
                    let hz = low * PLATE[k] * between(0.99, 1.01);
                    let seconds = kind.long * (MIDDLE_HZ / hz).sqrt() * between(0.8, 1.2);
                    let sends = (hz / SENDS_HZ).powi(2);
                    let level = sends / (1.0 + sends) / (1.0 + (hz / TOP_HZ).powi(2));
                    part.tones[at] = (hz, seconds, level);
                    at += 1;
                }
            }
        }
        Self {
            parts,
            place: [0.0; PARTS],
            speed: [0.0; PARTS],
            rings: [Ring::new(rate); PARTS],
            high: [[0.0; TONES]; PARTS],
            tuned: [None; PARTS],
            turn: 0,
            rings_on: [false; PARTS],
            thrown: 0.0,
            throw: 1.0,
            rate,
        }
    }

    /// Tunes one part, if a setting is new for it: `[size, ring, hardness]`, and
    /// the level of the whole. A bigger one is lower. One part at a time, so a
    /// setting that moves costs no more than one that stands. New parts are all
    /// tuned at once.
    pub(super) fn look(&mut self, kind: &Rattle, wanted: [f32; 3], level: f32, colours: impl Fn(f32, f32) -> f32) {
        if self.tuned.contains(&None) {
            (0..PARTS).for_each(|b| self.tune(b, kind, wanted, level, &colours));
            return;
        }
        let b = self.turn;
        self.turn = (b + 1) % PARTS;
        self.rings[b].rest();
        self.rings_on[b] = !self.rings[b].is_still();
        if self.tuned[b] != Some(wanted) {
            self.tune(b, kind, wanted, level, &colours);
        }
    }

    /// Tunes part `b`.
    fn tune(&mut self, b: usize, kind: &Rattle, wanted: [f32; 3], level: f32, colours: &impl Fn(f32, f32) -> f32) {
        self.tuned[b] = Some(wanted);
        let [size, ring, hardness] = wanted;
        let tones = self.parts[b].tones;
        let (mut before, mut after) = (0.0, 0.0);
        for &(hz, _, loud) in &tones {
            before += loud * loud;
            after += (loud * colours(hardness, hz / size)).powi(2);
        }
        // As loud as the usual ones, so that the hardness changes the colour alone.
        let even = if after > 0.0 { (before / after).sqrt() } else { 1.0 };
        for (k, &(hz, seconds, loud)) in tones.iter().enumerate() {
            let hz = hz / size;
            self.rings[b].set(k, hz, seconds * ring, loud * level * even * colours(hardness, hz));
            self.high[b][k] = (hz / kind.soft).powi(2);
        }
    }

    /// A stroke of the hand that stops now: `strength` from 0 to 1, of which
    /// `sharp`, from 0 to 1, says how suddenly. The parts fly on.
    #[inline]
    pub(super) fn stroke(&mut self, kind: &Rattle, strength: f32, sharp: f32) {
        self.thrown += FULL * strength;
        let [palm, air] = kind.stops;
        self.throw = per_sample(air + (palm - air) * sharp, self.rate);
    }

    /// The next sample. The frame's speed changed by `moved` metres a second,
    /// `count` parts play, and a bounce keeps `lasting` times its usual share of
    /// what it loses.
    #[inline]
    pub(super) fn tick(&mut self, kind: &Rattle, moved: f32, count: usize, lasting: f32, seed: &mut u32) -> f32 {
        let gives = self.throw * self.thrown;
        self.thrown = if (self.thrown - gives).abs() < 1e-6 {
            0.0
        } else {
            self.thrown - gives
        };
        // The hand stops, so the parts go on: that is a change the other way.
        let moved = moved - gives;
        let dt = 1.0 / self.rate;
        let mut sound = 0.0;
        for b in 0..PARTS {
            // A part that is taken away rings out, and does not move.
            if b >= count {
                if self.rings_on[b] {
                    sound += self.rings[b].tick(0.0, 1.0);
                }
                continue;
            }
            let part = &self.parts[b];
            let mut speed = self.speed[b] - moved * part.feels - part.pull * dt;
            speed -= speed * kind.drag * dt;
            let mut place = self.place[b] + speed * dt;
            let mut hit = 0.0;
            if place <= 0.0 && speed < 0.0 {
                hit = -speed;
                place = 0.0;
                speed = hit;
            } else if place >= part.gap && speed > 0.0 {
                hit = speed;
                place = part.gap;
                speed = -hit;
            }
            let mut keep = 1.0;
            if hit > 0.0 {
                if hit < kind.least {
                    speed = 0.0;
                } else {
                    // What it loses at a bounce, made longer or shorter.
                    let loses = ((1.0 - part.keeps) / lasting).clamp(0.05, 1.0);
                    speed *= (1.0 - loses) * around(seed, kind.rough);
                    // No bounce is harder than the hardest stroke.
                    let strength = (hit / FULL).min(HARDEST);
                    let slow = 1.0 - strength.min(1.0);
                    // The wall takes from what rang before, and not from this bounce.
                    let fresh = strength / kind.left;
                    for k in 0..TONES {
                        let wake = 1.0 / (1.0 + slow * self.high[b][k]);
                        self.rings[b].hit(k, fresh * wake * around(seed, 0.5));
                    }
                    keep = kind.left;
                    self.rings_on[b] = true;
                }
            }
            self.place[b] = place;
            self.speed[b] = speed;
            if self.rings_on[b] {
                sound += self.rings[b].tick(0.0, keep);
            }
        }
        sound
    }
}

#[cfg(test)]
mod tests;
