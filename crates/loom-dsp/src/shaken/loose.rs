//! The loose parts of a rattle: pairs of jingles on their pins, bells on a
//! strap, or peas in a gourd, each a thing of its own.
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
//!   longer, and wakes less of what is high. Peas have no tones of their own:
//!   they all wake the one shell they are in.
//! - **A jingle is a small plate.** Its tones stand in the ratios of a thin round
//!   plate with a free edge (A. W. Leissa, *Vibration of Plates*, 1969), which no
//!   two of are in tune.
//! - **A strap bends.** A bell on a strap follows the hand late, each by its own
//!   time, so one stroke is many bounces spread over a moment.
//! - **A stroke lands on the beat.** The parts need a moment to cross their
//!   gaps, and a player starts early by that much. So a stroke of the gate is a
//!   hand that stopped a moment ago: every part is where it would then be now,
//!   and the first of them lands at once.
//!
//! Where the tones lie, and how long they ring, follows recordings of full-size
//! instruments that are free to use: three tambourines (University of Iowa
//! Electronic Music Studios, Musical Instrument Samples), and sleigh bells and
//! maracas (Wikimedia Commons, "Sleigh bells.wav" and "Maracas.ogg"). The
//! research note of 2026-12-18 has the measurements.
//!
//! The parts move in every sample, with sums, products, and comparisons alone,
//! so the same strokes give the same bounces at any block size and on any
//! machine.

use crate::noise::next_white;
use crate::ring::Ring;
use crate::share::per_sample;

/// How many loose parts a rattle can have.
pub(super) const PARTS: usize = 70;

/// How many of them can have tones of their own.
pub(super) const SETS: usize = 18;

/// How many tones each has, and how many a part with few has.
pub(super) const TONES: usize = 16;
const FEW: usize = 6;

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

/// The first of a plate's tones that a jingle sounds. The lower ones are too
/// low for so small a disc to send out.
const PLATE_FROM: usize = 4;

/// One tone: its pitch in hertz, its time to fall 60 dB in seconds, and its
/// level.
type Tone = (f32, f32, f32);

/// What rings in a rattle.
#[derive(Debug)]
pub(super) enum Tones {
    /// Two round plates on each part. The lowest tone of a plate in hertz, how
    /// much the plates differ, and how long a tone at [`PLATE_LONG_HZ`] takes to
    /// fall 60 dB, in seconds.
    Plates { low: f32, differ: f32, long: f32 },
    /// One bell on each part. The lowest tone of the middle bell in hertz, how
    /// long a tone at [`BELL_LONG_HZ`] takes to fall 60 dB, in seconds, and each
    /// tone of a bell as a ratio to its lowest, with its level.
    Bells {
        low: f32,
        long: f32,
        tones: &'static [(f32, f32)],
    },
    /// One shell that every part wakes.
    Shell(&'static [Tone]),
}

/// The numbers of one kind of rattle. All of them are our own, but the plate's
/// ratios.
#[derive(Debug)]
pub(super) struct Rattle {
    /// How far a part can go, in metres, and how much that differs among them.
    pub gap: f32,
    pub gaps_differ: f32,
    /// The share of its speed a part keeps at a bounce, how much that differs
    /// among them, and how uneven it is from one bounce to the next.
    pub keeps: f32,
    pub keeps_differ: f32,
    pub rough: f32,
    /// What holds a part back as it flies, in 1/s, and how much that differs.
    pub drag: f32,
    pub drags_differ: f32,
    /// The speed below which a part rests, in metres a second.
    pub least: f32,
    /// The least share of the frame's movement a part feels along its own line,
    /// and the least share of its weight that pulls it along that line.
    pub feels: f32,
    pub pull: f32,
    /// How late a part follows the hand, from the soonest to the latest, in
    /// seconds. 0 for parts in a stiff frame.
    pub lag: [f32; 2],
    pub tones: Tones,
    /// Where a bounce at half the full speed has lost half of a tone, in hertz.
    pub soft: f32,
    /// What a bounce leaves of what rang in the part: the wall touches it.
    pub left: f32,
    /// The fewest and the most parts that play.
    pub count: [usize; 2],
}

impl Rattle {
    /// How many sets of tones it has.
    const fn sets(&self) -> usize {
        match self.tones {
            Tones::Shell(_) => 1,
            _ => self.count[1],
        }
    }

    /// How many parts play for a setting from 0, the fewest, to 1, the most.
    #[inline]
    pub(super) fn parts(&self, setting: f32) -> usize {
        let [few, many] = self.count;
        few + ((many - few) as f32 * setting.clamp(0.0, 1.0) + 0.5) as usize
    }
}

/// A concert tambourine's jingles: pairs of hammered discs of about 5 cm, each
/// pair on a pin in a slot of the wooden shell.
pub(super) const JINGLES: Rattle = Rattle {
    gap: 0.006,
    gaps_differ: 0.3,
    keeps: 0.45,
    keeps_differ: 0.2,
    rough: 0.3,
    drag: 3.0,
    drags_differ: 0.0,
    least: 0.03,
    feels: 0.85,
    pull: 0.3,
    lag: [0.0, 0.0],
    tones: Tones::Plates {
        low: 950.0,
        differ: 0.12,
        long: 0.6,
    },
    soft: 12_000.0,
    left: 0.7,
    count: [2, 12],
};

/// Harness bells: cast bells of about 4 cm with a pellet of iron in each, pinned
/// to a leather strap that bends. Each bell's tones stand in groups like those
/// of the recording: our own ratios, and no measured bell.
pub(super) const BELLS: Rattle = Rattle {
    gap: 0.022,
    gaps_differ: 0.2,
    keeps: 0.55,
    keeps_differ: 0.15,
    rough: 0.4,
    drag: 1.0,
    drags_differ: 0.0,
    least: 0.04,
    feels: 0.7,
    pull: 0.4,
    lag: [0.004, 0.034],
    tones: Tones::Bells {
        low: 2400.0,
        long: 1.3,
        tones: &[(1.0, 0.5), (2.25, 0.6), (2.9, 0.8), (4.2, 1.0), (6.6, 0.7), (3.4, 0.5)],
    },
    soft: 14_000.0,
    left: 0.8,
    count: [2, SETS],
};

/// Dried peas in a gourd as large as a fist. They land on each other as often
/// as on the wall, so no two bounces are alike, and all wake the same few short
/// tones of the wall.
pub(super) const PEAS: Rattle = Rattle {
    gap: 0.045,
    gaps_differ: 0.35,
    keeps: 0.2,
    keeps_differ: 0.0,
    rough: 0.9,
    drag: 2.0,
    drags_differ: 0.5,
    least: 0.06,
    feels: 0.55,
    pull: 0.3,
    lag: [0.0, 0.0],
    tones: Tones::Shell(&[
        (3300.0, 0.014, 0.25),
        (4600.0, 0.012, 0.6),
        (6000.0, 0.01, 1.0),
        (7600.0, 0.009, 1.0),
        (9500.0, 0.008, 0.8),
        (12_500.0, 0.006, 0.5),
    ]),
    soft: 5000.0,
    left: 1.0,
    count: [10, PARTS],
};

/// The tones whose times to fall are the `long` of [`Tones`], in hertz. Higher
/// ones fall sooner, as [`FALLS`] says.
const PLATE_LONG_HZ: f32 = 8000.0;
const BELL_LONG_HZ: f32 = 6000.0;

/// How much sooner a higher tone falls, as a power of how much higher.
const FALLS: f32 = 0.3;

/// Where a jingle sends out half of a tone, in hertz. It sends out less of what
/// is lower.
const SENDS_HZ: f32 = 7000.0;

/// How far apart in pitch the lowest and the highest bell are, as shares of
/// the middle one.
const BELLS_SPAN: [f32; 2] = [0.82, 1.22];

/// The speed of a full stroke, in metres a second.
pub(super) const FULL: f32 = 2.2;

/// How hard a bounce can be, as a multiple of a full stroke's. A hand that
/// shakes as fast as it can throws no harder than this.
const HARDEST: f32 = 1.0;

/// How far the hand goes from the middle to one end of its range, in metres.
pub(super) const REACH: f32 = 0.15;

/// The longest a stroke is taken to have begun before its gate, in seconds.
const LONGEST_FLIGHT: f32 = 0.25;

/// The pull of the earth, in metres a second squared.
const WEIGHT: f32 = 9.8;

/// The seed the parts are made from: every rattle of a kind is the same one.
const MADE_FROM: u32 = 0x9E37_79B9;

/// One loose part.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Part {
    gap: f32,
    keeps: f32,
    /// The share of the frame's movement it feels along its own line.
    feels: f32,
    /// The share of its weight that pulls it along that line.
    pull: f32,
    drag: f32,
    /// The share of what it is behind the hand that it catches up in a sample,
    /// or 0 when it is never behind.
    catches: f32,
}

/// The loose parts of one rattle, and what rings in them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Loose {
    parts: [Part; PARTS],
    place: [f32; PARTS],
    speed: [f32; PARTS],
    /// How much of the hand's change of speed each part has still to feel.
    behind: [f32; PARTS],
    /// How late each part follows the hand, in seconds.
    late: [f32; PARTS],
    /// How many sets of tones there are, and how many tones each has.
    sets: usize,
    each: usize,
    tones: [[Tone; TONES]; SETS],
    rings: [Ring<TONES>; SETS],
    /// What a slow bounce loses of each tone: the square of its pitch over
    /// [`Rattle::soft`].
    high: [[f32; TONES]; SETS],
    /// The settings each set is tuned to.
    tuned: [Option<[f32; 3]>; SETS],
    /// Which set is looked at next.
    turn: usize,
    /// Whether anything rings in a set.
    rings_on: [bool; SETS],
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
        // From 0 to 1, and 1, more or less `by`.
        let mut any = || 0.5 + 0.5 * next_white(&mut seed);
        let mut differs = |by: f32| 1.0 + by * (2.0 * any() - 1.0);
        let mut parts = [Part {
            gap: kind.gap,
            keeps: kind.keeps,
            feels: 1.0,
            pull: WEIGHT,
            drag: kind.drag,
            catches: 0.0,
        }; PARTS];
        let mut late = [0.0; PARTS];
        let mut tones = [[(0.0, 1.0, 0.0); TONES]; SETS];
        let mut each = 0;
        for (b, part) in parts.iter_mut().enumerate().take(kind.count[1]) {
            part.gap = kind.gap * differs(kind.gaps_differ);
            part.keeps = kind.keeps * differs(kind.keeps_differ);
            part.drag = kind.drag * differs(kind.drags_differ);
            // Each part lies along a line of its own, so it feels its own share
            // of the stroke and of its weight.
            part.feels = kind.feels + (1.0 - kind.feels) * differs(1.0) * 0.5;
            part.pull = WEIGHT * (kind.pull + (1.0 - kind.pull) * differs(1.0) * 0.5);
            let [soon, latest] = kind.lag;
            if latest > 0.0 {
                late[b] = soon + (latest - soon) * differs(1.0) * 0.5;
                part.catches = per_sample(late[b], rate);
            }
            match kind.tones {
                Tones::Plates { low, differ, long } => {
                    // Two discs in a slot, each with a lowest tone of its own.
                    // Each sounds some of a plate's tones, and no two discs the
                    // same ones.
                    each = TONES;
                    let mut at = 0;
                    for disc in 0..2 {
                        let low = low * differs(differ);
                        let picked = (PLATE_FROM..PLATE.len())
                            .filter(|k| (k + b + disc) % 2 == 0 || (k * 7 + b * 3 + disc) % 5 == 0);
                        for k in picked.take(TONES / 2) {
                            let hz = low * PLATE[k] * differs(0.01);
                            let seconds = long * (PLATE_LONG_HZ / hz).powf(FALLS) * differs(0.2);
                            let sends = (hz / SENDS_HZ).powi(2);
                            tones[b][at] = (hz, seconds, sends / (1.0 + sends));
                            at += 1;
                        }
                    }
                }
                Tones::Bells {
                    low,
                    long,
                    tones: of_one,
                } => {
                    // No two bells are one size. They are strung in no order, so
                    // a few of them are spread as widely as all.
                    each = of_one.len();
                    let spot = (b as f32 * 0.618_034).fract();
                    let [lowest, highest] = BELLS_SPAN;
                    let low = low * (lowest + (highest - lowest) * spot) * differs(0.04);
                    for (tone, &(ratio, level)) in tones[b].iter_mut().zip(of_one) {
                        let hz = low * ratio * differs(0.015);
                        *tone = (hz, long * (BELL_LONG_HZ / hz).powf(FALLS) * differs(0.2), level);
                    }
                }
                Tones::Shell(shell) => {
                    each = shell.len();
                    tones[0][..each].copy_from_slice(shell);
                }
            }
        }
        debug_assert!(each <= TONES && kind.count[1] <= PARTS && kind.sets() <= SETS);
        Self {
            parts,
            place: [0.0; PARTS],
            speed: [0.0; PARTS],
            behind: [0.0; PARTS],
            late,
            sets: kind.sets(),
            each,
            tones,
            rings: [Ring::new(rate); SETS],
            high: [[0.0; TONES]; SETS],
            tuned: [None; SETS],
            turn: 0,
            rings_on: [false; SETS],
            rate,
        }
    }

    /// Tunes one set of tones, if a setting is new for it: `[size, ring,
    /// hardness]`, and the level of the whole. A bigger one is lower. One set at
    /// a time, so a setting that moves costs no more than one that stands. New
    /// sets are all tuned at once.
    pub(super) fn look(&mut self, kind: &Rattle, wanted: [f32; 3], level: f32, colours: impl Fn(f32, f32) -> f32) {
        if self.tuned[..self.sets].contains(&None) {
            (0..self.sets).for_each(|s| self.tune(s, kind, wanted, level, &colours));
            return;
        }
        let s = self.turn;
        self.turn = (s + 1) % self.sets;
        self.rings[s].rest();
        self.rings_on[s] = !self.rings[s].is_still();
        if self.tuned[s] != Some(wanted) {
            self.tune(s, kind, wanted, level, &colours);
        }
    }

    /// Tunes set `s`.
    fn tune(&mut self, s: usize, kind: &Rattle, wanted: [f32; 3], level: f32, colours: &impl Fn(f32, f32) -> f32) {
        self.tuned[s] = Some(wanted);
        let [size, ring, hardness] = wanted;
        let tones = &self.tones[s][..self.each];
        let (mut before, mut after) = (0.0, 0.0);
        for &(hz, _, loud) in tones {
            before += loud * loud;
            after += (loud * colours(hardness, hz / size)).powi(2);
        }
        // As loud as the usual ones, so that the hardness changes the colour alone.
        let even = if after > 0.0 { (before / after).sqrt() } else { 1.0 };
        for (k, &(hz, seconds, loud)) in tones.iter().enumerate() {
            let hz = hz / size;
            self.rings[s].set(k, hz, seconds * ring, loud * level * even * colours(hardness, hz));
            self.high[s][k] = (hz / kind.soft).powi(2);
        }
    }

    /// A stroke of the hand, of a `strength` from 0 to 1, on the `count` parts
    /// that play. The hand stopped a moment ago, so every part flies already,
    /// and the first lands now.
    pub(super) fn stroke(&mut self, strength: f32, count: usize) {
        let lost = FULL * strength;
        if lost <= 0.0 {
            return;
        }
        let count = count.min(PARTS);
        // When each part would land, if the hand stopped now.
        let mut first = f32::MAX;
        for b in 0..count {
            let part = &self.parts[b];
            let speed = self.speed[b] + lost * part.feels;
            let lands = if self.late[b] > 0.0 {
                // It has all of the stroke's speed by the time it is this late,
                // at the latest.
                let far = if speed > 0.0 {
                    part.gap - self.place[b]
                } else {
                    self.place[b]
                };
                self.late[b] + far / speed.abs().max(1e-3)
            } else {
                let up = speed * speed - 2.0 * part.pull * (part.gap - self.place[b]);
                if speed > 0.0 && up > 0.0 {
                    // It reaches the far wall against its weight.
                    (speed - up.sqrt()) / part.pull
                } else {
                    // It turns, and falls back to the wall it lay on.
                    (speed + (speed * speed + 2.0 * part.pull * self.place[b]).sqrt()) / part.pull
                }
            };
            first = first.min(lands);
        }
        let ago = (0.97 * first).clamp(0.0, LONGEST_FLIGHT);
        for b in 0..count {
            let part = &self.parts[b];
            let gains = lost * part.feels;
            // What a part on a strap has felt of the stroke by now, and how far
            // that took it.
            let (felt, went) = if self.late[b] > 0.0 {
                let still = (-ago / self.late[b]).exp();
                self.behind[b] -= lost * still;
                (1.0 - still, ago - self.late[b] * (1.0 - still))
            } else {
                (1.0, ago)
            };
            let place = self.place[b] + self.speed[b] * ago + gains * went - 0.5 * part.pull * ago * ago;
            self.place[b] = place.clamp(0.0, part.gap);
            self.speed[b] += gains * felt - part.pull * ago;
        }
    }

    /// The next sample. The frame's speed changed by `moved` metres a second,
    /// `count` parts play, and a bounce keeps `lasting` times its usual share of
    /// what it loses.
    #[inline]
    pub(super) fn tick(&mut self, kind: &Rattle, moved: f32, count: usize, lasting: f32, seed: &mut u32) -> f32 {
        let dt = 1.0 / self.rate;
        let shared = self.sets == 1;
        let mut keep = [1.0; SETS];
        // A part that is taken away stays where it is, and what rang in it
        // rings out.
        for b in 0..count.min(PARTS) {
            let part = &self.parts[b];
            let felt = if part.catches > 0.0 {
                let behind = self.behind[b] + moved;
                let felt = behind * part.catches;
                self.behind[b] = if (behind - felt).abs() < 1e-9 {
                    0.0
                } else {
                    behind - felt
                };
                felt
            } else {
                moved
            };
            // A part that lies on its wall under a still frame stays there.
            if felt == 0.0 && self.speed[b] == 0.0 && self.place[b] == 0.0 {
                continue;
            }
            let mut speed = self.speed[b] - felt * part.feels - part.pull * dt;
            speed -= speed * part.drag * dt;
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
                    let s = if shared { 0 } else { b };
                    for k in 0..self.each {
                        let wake = 1.0 / (1.0 + slow * self.high[s][k]);
                        self.rings[s].hit(k, fresh * wake * around(seed, 0.5));
                    }
                    keep[s] = kind.left;
                    self.rings_on[s] = true;
                }
            }
            self.place[b] = place;
            self.speed[b] = speed;
        }
        let mut sound = 0.0;
        for s in 0..self.sets {
            if self.rings_on[s] {
                sound += if self.each <= FEW {
                    self.rings[s].tick_first::<FEW>(0.0, keep[s])
                } else {
                    self.rings[s].tick(0.0, keep[s])
                };
            }
        }
        sound
    }
}

#[cfg(test)]
mod tests;
