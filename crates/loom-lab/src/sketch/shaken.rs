//! Shaken and scraped instruments: maracas, shaker, tambourine, sleigh bells,
//! and güiro. Many small hits, each waking a few short modes.
//!
//! **Shaken.** Nobody follows the beads one by one. They hold some energy,
//! which dies away, and each hit comes at a random moment and is as strong as
//! the energy left (P. R. Cook, "Physically Informed Sonic Modeling", *Computer
//! Music Journal* 21(3), 1997, and as told in P. R. Cook and S. Lakatos, *Proc.
//! WASPAA*, 2003). The waits between hits are drawn in seconds, not as a chance
//! for each sample, so the same hits come at any sample rate. Cook shapes a
//! burst of noise for the hits. Here each hit is one push on the modes, and
//! thousands of them make the noise.
//!
//! **Scraped.** A stick runs over notches, and each gives two pushes, one up
//! the slope and one off the top (K. Iwatsuki and H. Morikawa, *Journal of
//! System Design and Dynamics* 2(2), 2008, measured on wooden güiros). So the
//! ticks come as fast as the stick moves.
//!
//! **The hand.** One control is where the hand is. Moving it shakes the
//! instrument, by how sharply it turns, or scrapes it, by how far it goes. A
//! note does the same by itself: the key down is one stroke, and the key up is
//! the lighter one back.

use super::ring::{Mallet, Ring};
use super::{per_sample, share};
use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use loom_dsp::noise::next_white;

/// One mode: its pitch in hertz, its time to fall 60 dB in seconds, and its
/// level.
type Mode = (f32, f32, f32);

/// How many modes an instrument can have.
const MODES: usize = 16;

/// The numbers of one instrument.
struct Kind {
    modes: &'static [Mode],
    /// Whether each hit wakes one mode, as a bell among many, or all of them,
    /// as a shell.
    one_each: bool,
    /// Hits in a second for the fewest and the most beads.
    hits: [f32; 2],
    /// How many beads it usually has, from 0 to 100.
    beads: f32,
    /// How long the beads take to settle by 60 dB at a middle setting, in
    /// seconds.
    settle: f32,
    /// How long one stroke takes to throw the beads, in seconds.
    throw: f32,
    /// A hand or stick that also strikes the frame or the skin.
    thump: f32,
    /// The stroke back, as a share of the first.
    back: f32,
    /// The level of the whole instrument.
    level: f32,
}

// No measured table was found for the modes below, except where one is named.
// They are round numbers for the regions the sources name, to be judged by ear.

/// A gourd with seeds. Most of its sound is from 3 to 10 kHz.
const MARACAS: Kind = Kind {
    modes: &[
        (3200.0, 0.006, 1.0),
        (5200.0, 0.004, 0.5),
        (8800.0, 0.0025, 0.45),
        (1500.0, 0.005, 0.12),
    ],
    one_each: false,
    hits: [600.0, 14_000.0],
    beads: 50.0,
    settle: 0.14,
    throw: 0.006,
    thump: 0.0,
    back: 0.45,
    level: 0.29,
};

/// A metal tube with steel shot. Most of its sound is above 6 kHz.
const SHAKER: Kind = Kind {
    modes: &[
        (6400.0, 0.004, 0.8),
        (9200.0, 0.003, 1.0),
        (12_500.0, 0.002, 0.8),
        (3900.0, 0.003, 0.15),
    ],
    one_each: false,
    hits: [1500.0, 20_000.0],
    beads: 60.0,
    settle: 0.16,
    throw: 0.02,
    thump: 0.0,
    back: 0.6,
    level: 0.25,
};

/// Pairs of small plates in a frame with a skin.
const TAMBOURINE: Kind = Kind {
    modes: &[
        // The skin and the frame, which only a stroke wakes.
        (210.0, 0.16, 1.0),
        (395.0, 0.09, 0.5),
        (4150.0, 0.16, 0.5),
        (4870.0, 0.14, 0.6),
        (5620.0, 0.17, 0.8),
        (6480.0, 0.15, 0.9),
        (7350.0, 0.13, 1.0),
        (8240.0, 0.14, 1.0),
        (9160.0, 0.12, 0.9),
        (10_300.0, 0.11, 0.8),
        (11_600.0, 0.1, 0.7),
        (13_100.0, 0.08, 0.5),
    ],
    one_each: true,
    hits: [60.0, 500.0],
    beads: 60.0,
    settle: 0.32,
    throw: 0.004,
    thump: 0.5,
    back: 0.4,
    level: 0.3,
};

/// Two dozen small round bells with a ball in each, no two alike.
const SLEIGH_BELLS: Kind = Kind {
    modes: &[
        (2410.0, 0.5, 0.5),
        (2690.0, 0.45, 0.6),
        (2980.0, 0.5, 0.7),
        (3270.0, 0.42, 0.7),
        (3590.0, 0.4, 0.8),
        (3880.0, 0.4, 0.8),
        (4230.0, 0.36, 0.8),
        (4610.0, 0.34, 0.7),
        (5350.0, 0.25, 0.5),
        (5980.0, 0.24, 0.5),
        (6640.0, 0.22, 0.5),
        (7310.0, 0.2, 0.4),
        (8020.0, 0.18, 0.4),
        (8830.0, 0.16, 0.35),
        (9710.0, 0.14, 0.3),
        (10_700.0, 0.12, 0.25),
    ],
    one_each: true,
    hits: [40.0, 400.0],
    beads: 60.0,
    settle: 0.45,
    throw: 0.01,
    thump: 0.0,
    back: 0.6,
    level: 0.22,
};

/// A long gourd with notches. Modes near the two regions a listening test used
/// for a güiro, 2.1 and 4.2 to 4.5 kHz (S. Lakatos and others, *Acoustics
/// Research Letters Online*, 2000), and a low one for the hollow body.
const GUIRO: Kind = Kind {
    modes: &[
        (2100.0, 0.02, 1.0),
        (4350.0, 0.01, 0.6),
        (1150.0, 0.03, 0.3),
        (6900.0, 0.005, 0.25),
    ],
    one_each: false,
    hits: [0.0, 0.0],
    beads: 0.0,
    settle: 0.1,
    throw: 0.005,
    thump: 0.0,
    back: 0.0,
    level: 0.2,
};

/// Where the skin's modes end in [`TAMBOURINE`].
const SKIN: usize = 2;

/// The method behind the shaken ones.
const SHAKEN_SOURCE: &str = "Random hits on a few modes: P. R. Cook, Physically Informed Sonic Modeling, Computer Music Journal 21(3), 1997; P. R. Cook and S. Lakatos, WASPAA 2003";

/// The settings a shaken instrument has.
const fn shaken(beads: f32) -> [Control; 6] {
    [
        Control::new("hand", "Where the hand is", "%", [-100.0, 100.0], 0.0),
        Control::new("beads", "How many beads", "%", [0.0, 100.0], beads),
        Control::new("settling", "Settling", "x", [0.3, 4.0], 1.0).ratio(),
        Control::new("size", "Size", "x", [0.6, 1.6], 1.0).ratio(),
        Control::new("ring", "Ring", "x", [0.3, 3.0], 1.0).ratio(),
        Control::new("softness", "Softness", "%", [0.0, 100.0], 0.0),
    ]
}

const MARACAS_CONTROLS: [Control; 6] = shaken(MARACAS.beads);
const SHAKER_CONTROLS: [Control; 6] = shaken(SHAKER.beads);
const TAMBOURINE_CONTROLS: [Control; 6] = shaken(TAMBOURINE.beads);
const SLEIGH_BELLS_CONTROLS: [Control; 6] = shaken(SLEIGH_BELLS.beads);
const GUIRO_CONTROLS: [Control; 6] = [
    Control::new("hand", "Where the stick is", "%", [-100.0, 100.0], 0.0),
    Control::new("notches", "Distance between notches", "mm", [2.0, 12.0], 5.0).ratio(),
    Control::new("stroke", "Speed of a stroke", "m/s", [0.1, 2.0], 0.6).ratio(),
    Control::new("size", "Size", "x", [0.6, 1.6], 1.0).ratio(),
    Control::new("ring", "Ring", "x", [0.3, 3.0], 1.0).ratio(),
    Control::new("softness", "Softness", "%", [0.0, 100.0], 0.0),
];

/// One line of the catalogue.
macro_rules! entry {
    ($id:literal, $name:literal, $source:expr, $controls:ident, $make:expr) => {
        Entry {
            id: $id,
            name: $name,
            sketch: true,
            source: $source,
            struck: true,
            pitches: &[],
            tuned: Tuned::Repeats,
            controls: &$controls,
            make: $make,
        }
    };
}

/// The maracas' line in the catalogue.
pub const MARACAS_ENTRY: Entry = entry!("maracas", "Maracas", SHAKEN_SOURCE, MARACAS_CONTROLS, |rate| {
    Box::new(Shaken::new(&MARACAS, rate))
});
/// The shaker's.
pub const SHAKER_ENTRY: Entry = entry!("shaker", "Shaker", SHAKEN_SOURCE, SHAKER_CONTROLS, |rate| {
    Box::new(Shaken::new(&SHAKER, rate))
});
/// The tambourine's.
pub const TAMBOURINE_ENTRY: Entry = entry!("tambourine", "Tambourine", SHAKEN_SOURCE, TAMBOURINE_CONTROLS, |rate| {
    Box::new(Shaken::new(&TAMBOURINE, rate))
});
/// The sleigh bells'.
pub const SLEIGH_BELLS_ENTRY: Entry = entry!(
    "sleigh-bells",
    "Sleigh bells",
    SHAKEN_SOURCE,
    SLEIGH_BELLS_CONTROLS,
    |rate| Box::new(Shaken::new(&SLEIGH_BELLS, rate))
);
/// The güiro's.
pub const GUIRO_ENTRY: Entry = entry!(
    "guiro",
    "Güiro",
    "A stick over notches, two pushes for each: K. Iwatsuki and H. Morikawa, J. System Design and Dynamics 2(2), 2008; regions of its modes from S. Lakatos et al., ARLO, 2000",
    GUIRO_CONTROLS,
    |rate| Box::new(Scraped::new(&GUIRO, rate))
);

/// Samples between two looks at what has changed.
const LOOK: u32 = 32;

/// The modes of one instrument, tuned to its settings.
struct Shell {
    kind: &'static Kind,
    ring: Ring<MODES>,
    made: [f32; 3],
    wait: u32,
}

impl Shell {
    /// A silent shell.
    fn new(kind: &'static Kind, rate: f32) -> Self {
        Self {
            kind,
            ring: Ring::new(rate),
            made: [f32::NAN; 3],
            wait: 0,
        }
    }

    /// Tunes the modes now and then, when a setting is new. A bigger shell is
    /// lower, and a soft one is duller.
    #[inline]
    fn look(&mut self, wanted: [f32; 3]) {
        if self.wait > 0 {
            self.wait -= 1;
            return;
        }
        self.wait = LOOK - 1;
        self.ring.rest();
        if self.made == wanted {
            return;
        }
        self.made = wanted;
        let [size, ring, softness] = wanted;
        for (k, &(hz, seconds, level)) in self.kind.modes.iter().enumerate() {
            let hz = hz / size;
            let dull = 1.0 / (1.0 + share(softness) * (hz / 3000.0).powi(2));
            self.ring.set(k, hz, seconds * ring, level * dull * self.kind.level);
        }
    }
}

/// How the hand moves: its speed, from where it is.
struct Hand {
    last: Option<f32>,
    speed: f32,
    share: f32,
    rate: f32,
}

impl Hand {
    /// A hand at rest.
    fn new(rate: f32) -> Self {
        Self {
            last: None,
            speed: 0.0,
            share: per_sample(0.004, rate),
            rate,
        }
    }

    /// The hand's speed now, in ranges a second, and how much it changed, from
    /// its place, from -1 to 1.
    #[inline]
    fn tick(&mut self, place: f32) -> (f32, f32) {
        let moved = (place - self.last.unwrap_or(place)) * self.rate;
        self.last = Some(place);
        let change = self.share * (moved - self.speed);
        self.speed += change;
        (self.speed, change.abs())
    }
}

/// The change of speed that throws the beads as hard as a full note, in ranges
/// a second: half a turn of a shake at 4 Hz over half the range.
const FULL_SHAKE: f32 = 25.0;

/// The most energy the beads can hold. A full note gives 1.
const MOST_ENERGY: f32 = 1.0;

/// How much of the difference in loudness is taken away when there are more hits
/// or longer modes, as a power of either. Random hits add up as the root of how
/// many ring at once, so 0.5 would take away all of it.
const EVENED: f32 = 0.25;

/// How loud each hit is when `often` come in a second, where `usual` is the
/// usual number, and the modes ring `ring` times as long.
fn evens(usual: f32, often: f32, ring: f32) -> f32 {
    (usual / (often.max(1.0) * ring)).powf(EVENED)
}

/// One shaken instrument.
struct Shaken {
    rate: f32,
    shell: Shell,
    hand: Hand,
    /// What a stroke still has to give the beads.
    thrown: f32,
    throw: f32,
    energy: f32,
    /// Hits in a second, and how loud each is, for the settings they were worked
    /// out from.
    often: f32,
    even: f32,
    made: [f32; 2],
    /// Seconds until the next hit.
    next: f32,
    seed: u32,
    gate: bool,
    velocity: f32,
    skin: Mallet,
}

impl Shaken {
    /// An instrument whose beads lie still.
    fn new(kind: &'static Kind, rate: f32) -> Self {
        Self {
            rate,
            shell: Shell::new(kind, rate),
            hand: Hand::new(rate),
            thrown: 0.0,
            throw: per_sample(kind.throw, rate),
            energy: 0.0,
            often: 0.0,
            even: 1.0,
            made: [f32::NAN; 2],
            next: 0.0,
            seed: 88_172_645,
            gate: false,
            velocity: 0.0,
            skin: Mallet::new(),
        }
    }

    /// One bead hits.
    #[inline]
    fn hit(&mut self) {
        let kind = self.shell.kind;
        let strength = self.energy * self.even * next_white(&mut self.seed);
        if kind.one_each {
            let first = if kind.thump > 0.0 { SKIN } else { 0 };
            let place = next_white(&mut self.seed) * 0.5 + 0.5;
            let bells = kind.modes.len() - first;
            let k = first + ((place * bells as f32) as usize).min(bells - 1);
            self.shell.ring.hit(k, strength);
        } else {
            (0..kind.modes.len()).for_each(|k| self.shell.ring.hit(k, strength));
        }
    }
}

impl Instrument for Shaken {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        let [hand, beads, settling, size, ring, softness] = play.settings();
        self.shell.look([size, ring, softness]);
        let kind = self.shell.kind;
        if play.strike {
            self.velocity = play.velocity;
            self.thrown += play.velocity;
            if kind.thump > 0.0 {
                self.skin.strike(0.002, kind.thump * play.velocity, self.rate);
            }
        } else if self.gate && !play.gate {
            self.thrown += kind.back * self.velocity;
        }
        self.gate = play.gate;
        let (_, shaken) = self.hand.tick(share(hand));
        self.thrown += shaken / FULL_SHAKE;
        let gives = self.throw * self.thrown;
        self.thrown -= gives;
        self.energy += gives;
        self.energy -= self.energy * 6.9 / (kind.settle * settling * self.rate);
        self.energy = self.energy.min(MOST_ENERGY);
        if self.energy > 1e-4 {
            if self.made != [beads, ring] {
                self.made = [beads, ring];
                let [few, many] = kind.hits;
                let hits = |beads: f32| few * (many / few).powf(share(beads));
                self.often = hits(beads);
                self.even = evens(hits(kind.beads), self.often, ring);
            }
            self.next -= 1.0 / self.rate;
            // Several hits can fall in one sample, but never without end.
            for _ in 0..8 {
                if self.next > 0.0 {
                    break;
                }
                self.hit();
                let chance = (next_white(&mut self.seed) * 0.5 + 0.5).max(1e-6);
                self.next -= chance.ln() / self.often;
            }
        }
        if kind.thump > 0.0 {
            let (push, _) = self.skin.tick();
            (0..SKIN).for_each(|k| self.shell.ring.hit(k, push));
        }
        self.shell.ring.tick(0.0, 1.0)
    }

    fn bytes(&self) -> usize {
        size_of::<Self>()
    }
}

/// How long the notched part is, in metres: the way from one end of the hand's
/// range to the other.
const LENGTH: f32 = 0.25;

/// The fastest a hand can scrape, in metres a second.
const FASTEST: f32 = 2.5;

/// Pushes in a second at which a tick is as loud as set: a middle stroke over
/// middle notches.
const TICKS: f32 = 240.0;

/// One scraped instrument.
struct Scraped {
    rate: f32,
    shell: Shell,
    hand: Hand,
    /// How many half notches the stick has passed, with its place between two.
    passed: f32,
    /// How far the note's own stroke can still go, in metres.
    left: f32,
    /// The speed of that stroke now, in metres a second.
    speed: f32,
    start: f32,
    velocity: f32,
    seed: u32,
    /// Whether the next push is the one up the slope.
    slope: bool,
}

impl Scraped {
    /// A stick that rests on the notches.
    fn new(kind: &'static Kind, rate: f32) -> Self {
        Self {
            rate,
            shell: Shell::new(kind, rate),
            hand: Hand::new(rate),
            passed: 0.0,
            left: 0.0,
            speed: 0.0,
            start: per_sample(0.012, rate),
            velocity: 0.0,
            seed: 88_172_645,
            slope: true,
        }
    }
}

impl Instrument for Scraped {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        let [hand, notches, stroke, size, ring, softness] = play.settings();
        self.shell.look([size, ring, softness]);
        if play.strike {
            self.left = LENGTH;
            self.velocity = play.velocity;
        }
        // The stroke goes on while the key is down, to the end of the notches.
        let wanted = if play.gate && self.left > 0.0 { stroke } else { 0.0 };
        self.speed += self.start * (wanted - self.speed);
        self.left -= self.speed / self.rate;
        let (moved, _) = self.hand.tick(share(hand));
        // The range from -1 to 1 is the whole length.
        let moved = (moved.abs() * 0.5 * LENGTH).min(FASTEST);
        let speed = self.speed + moved;
        let often = 2.0 * speed / (notches * 0.001);
        self.passed += often / self.rate;
        if self.passed >= 1.0 {
            self.passed = self.passed.fract();
            // Loudness goes with the root of the speed times the force (K. van
            // den Doel and others, *Proc. SIGGRAPH*, 2001). The stick is
            // pressed as hard as the key, and the hand alone presses halfway.
            let force = if self.speed > moved { self.velocity } else { 0.5 };
            let size = if self.slope { 1.0 } else { 0.45 };
            self.slope = !self.slope;
            let rough = 1.0 + 0.3 * next_white(&mut self.seed);
            let strength = size * rough * force * speed.sqrt() * evens(TICKS, often, ring);
            (0..self.shell.kind.modes.len()).for_each(|k| self.shell.ring.hit(k, strength));
        }
        self.shell.ring.tick(0.0, 1.0)
    }

    fn bytes(&self) -> usize {
        size_of::<Self>()
    }
}

#[cfg(test)]
mod tests;
