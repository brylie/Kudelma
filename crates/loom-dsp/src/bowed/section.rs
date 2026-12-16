//! Sections of bowed strings: players of the same instrument who play one part.
//!
//! - **Every player is a whole instrument,** a [`Bowed`]. Nothing is copied,
//!   delayed, or blurred to sound like more.
//! - **They differ** as people do: how big the instrument is, how it is tuned,
//!   how soon the player is at the note, how hard and how fast the bow goes, and
//!   how the hand rocks for vibrato. The differences are numbers of our own.
//!   One control makes all of them smaller or larger.
//! - **They differ around the middle,** spread evenly but not in mirrored pairs,
//!   so the section stays in tune. Two players who are as far above the pitch as
//!   below it would beat in step with every other such pair, and the whole
//!   section would swell and sink.
//! - **A player who joins or leaves** fades in or out, so the change is no click.

use super::{Bowed, Play};
use std::f32::consts::TAU;

/// The most that can play.
pub const MOST: usize = 12;

/// The most that players differ, each way: in tuning (cents), in the size of the
/// instrument, in the bow's speed and weight, and in vibrato's width, as shares.
const TUNED: f32 = 12.0;
const SIZED: f32 = 0.05;
const BOWED: f32 = 0.2;
const ROCKED: f32 = 0.4;

/// The latest that a player is at a note, in seconds.
const LATEST: f32 = 0.06;

/// How often a hand rocks in a second, and how far players are from it.
const ROCKS: f32 = 5.6;
const ROCKS_APART: f32 = 0.7;

/// How much players differ when they are halfway between one louder player and
/// many.
const ALIKE: f32 = 0.1;

/// The vibrato, in cents, that sets players as far apart as all of the other
/// differences do.
const ROCKED_APART: f32 = 25.0;

/// The level of the section beside one player's, so that a dozen players at one
/// time do not go past full scale.
const LEVEL: f32 = 0.4;

/// How long a player takes to join or to leave, in seconds.
const JOINS: f32 = 0.02;

/// Samples between two looks at what moves slowly.
const LOOK: u32 = 32;

/// What the section is told.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Settings {
    /// What every player is told.
    pub each: super::Settings,
    /// How many play, from 1 to [`MOST`].
    pub players: usize,
    /// How much they differ in tuning, time, bow, and body, from 0 to 1.
    pub difference: f32,
    /// How far each hand rocks, in cents.
    pub vibrato: f32,
}

impl Settings {
    /// Eight players, as they usually play.
    #[inline]
    #[must_use]
    pub const fn usual(instrument: super::Instrument) -> Self {
        Self {
            each: super::Settings::usual(instrument),
            players: 8,
            difference: 0.5,
            vibrato: 12.0,
        }
    }
}

/// What the section is told at one sample, which a late player hears later.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Told {
    hz: f32,
    gate: bool,
    /// How many notes have started, and how hard the last one is. Counted, so that
    /// a player whose lateness changes never misses a note.
    notes: u32,
    pull: f32,
}

/// How one player differs, each from -1 to 1, and what moves for them.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Own {
    tuning: f32,
    speed: f32,
    weight: f32,
    /// How late, from 0 to 1.
    late: f32,
    /// Where the hand is in its rocking, from 0 to 1, how far it rocks beside
    /// the others, and how much of a turn it makes between two looks.
    turn: f32,
    wide: f32,
    rocks: f32,
    /// What the pitch is multiplied with now, and what it changes by at a sample.
    bend: f32,
    step: f32,
    /// How much of them is heard, from 0 to 1.
    here: f32,
    /// How many notes they have started.
    notes: u32,
}

/// One player.
#[derive(Debug, Clone, PartialEq)]
struct Player {
    string: Bowed,
    own: Own,
}

/// Everything else that moves.
#[derive(Debug, Clone, Copy, PartialEq)]
struct State {
    write: usize,
    /// The most samples a player is late.
    latest: f32,
    wait: u32,
    /// How much of the section each player is, so that it stays as loud, and what
    /// it changes by at a sample.
    part: f32,
    part_step: f32,
    /// How fast players join, in each sample.
    joins: f32,
    /// What was told last.
    now: Told,
    /// Whether nothing was told yet.
    new: bool,
}

/// A number from -1 to 1 for player `number` and trait `what`, spread evenly over
/// the players: the fractional parts of multiples of irrational numbers.
fn apart(number: usize, what: usize) -> f32 {
    let root = [0.618_034, 0.414_214, 0.732_051, 0.236_068, 0.645_751, 0.316_625][what];
    2.0 * ((number + 1) as f32 * root).fract() - 1.0
}

impl Own {
    /// How player `number` differs.
    fn new(number: usize, rate: f32) -> Self {
        Self {
            tuning: apart(number, 1),
            speed: apart(number, 2),
            weight: apart(number, 3),
            late: 0.5 + 0.5 * apart(number, 4),
            turn: (number as f32 * 0.618_034).fract(),
            wide: apart(number, 5),
            rocks: (ROCKS + ROCKS_APART * apart(number, 3)) * LOOK as f32 / rate,
            bend: 1.0,
            step: 0.0,
            here: 0.0,
            notes: 0,
        }
    }

    /// Rocks the hand on, and tunes towards where it is by the next look.
    #[inline]
    fn look(&mut self, difference: f32, vibrato: f32) {
        self.turn = (self.turn + self.rocks).fract();
        let rocks = vibrato * (1.0 + ROCKED * difference * self.wide) * (TAU * self.turn).sin();
        let cents = TUNED * difference * self.tuning + rocks;
        self.step = ((cents / 1200.0).exp2() - self.bend) / LOOK as f32;
    }
}

impl State {
    /// A section that waits for its first note.
    fn new(rate: f32) -> Self {
        Self {
            write: 0,
            latest: LATEST * rate,
            wait: 0,
            part: 0.0,
            part_step: 0.0,
            joins: 1.0 / (JOINS * rate),
            now: Told::default(),
            new: true,
        }
    }
}

/// A section of up to [`MOST`] players.
///
/// ```
/// use loom_dsp::bowed::section::{Section, Settings};
/// use loom_dsp::bowed::{Instrument, Play};
///
/// let mut cellos = Section::new(48_000.0, 1);
/// let settings = Settings::usual(Instrument::Cello);
/// let start = Play { hz: 110.0, gate: true, strike: Some(1.0), arm: 0.0 };
/// let _ = cellos.tick(&settings, start);
/// let held = Play { strike: None, ..start };
/// let loudest = (0..48_000).map(|_| cellos.tick(&settings, held).abs()).fold(0.0, f32::max);
/// assert!(loudest > 0.05);
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Section {
    players: Vec<Player>,
    told: Box<[Told]>,
    state: State,
    rate: f32,
}

impl Section {
    /// A silent section of violas, at a sample rate above 0. `seed` picks the
    /// noise of each player's hair. Allocates, as [`Bowed::new`] does for every
    /// player.
    #[inline]
    #[must_use]
    pub fn new(rate: f32, seed: u32) -> Self {
        Self {
            players: (0..MOST)
                .map(|number| Player {
                    string: Bowed::sized(rate, seeded(seed, number), 1.0 + SIZED * apart(number, 0)),
                    own: Own::new(number, rate),
                })
                .collect(),
            told: vec![Told::default(); ((LATEST * rate) as usize + 2).next_power_of_two()].into(),
            state: State::new(rate),
            rate,
        }
    }

    /// Back to the state of [`new`](Self::new) with `seed`, with no allocation.
    #[inline]
    pub fn reset(&mut self, seed: u32) {
        for (number, player) in self.players.iter_mut().enumerate() {
            player.string.reset(seeded(seed, number));
            player.own = Own::new(number, self.rate);
        }
        self.told.fill(Told::default());
        self.state = State::new(self.rate);
    }

    /// Draws the noise of the hair from `seed` on. What sounds goes on.
    #[inline]
    pub fn reseed(&mut self, seed: u32) {
        for (number, player) in self.players.iter_mut().enumerate() {
            player.string.reseed(seeded(seed, number));
        }
    }

    /// Takes over `other`'s state, with no allocation. False, with nothing
    /// changed, when the two were made for other sample rates.
    #[inline]
    pub fn copy_from(&mut self, other: &Self) -> bool {
        if self.rate != other.rate {
            return false;
        }
        for (player, from) in self.players.iter_mut().zip(&other.players) {
            // The rate is the same, so this always copies.
            let _ = player.string.copy_from(&from.string);
            player.own = from.own;
        }
        self.told.copy_from_slice(&other.told);
        self.state = other.state;
        true
    }

    /// The first player, who stands for the section on a face.
    #[inline]
    #[must_use]
    pub fn leader(&self) -> &Bowed {
        &self.players[0].string
    }

    /// The bytes that it holds on the heap.
    #[inline]
    #[must_use]
    pub fn heap_bytes(&self) -> usize {
        let strings: usize = self.players.iter().map(|player| player.string.heap_bytes()).sum();
        strings + self.players.len() * size_of::<Player>() + size_of_val(&*self.told)
    }

    /// The next sample. Every setting of a player works as it does for
    /// [`Bowed::tick`]. Each player hears a note as late as they are, and the arm
    /// at once.
    #[inline]
    pub fn tick(&mut self, settings: &Settings, play: Play) -> f32 {
        self.tick_each(settings, play, |_, _| ())
    }

    /// The next sample, as [`tick`](Self::tick) gives it. `hear` is told what each
    /// player who is heard plays, by their number from 0.
    #[inline]
    pub fn tick_each(&mut self, settings: &Settings, play: Play, mut hear: impl FnMut(usize, f32)) -> f32 {
        debug_assert!((1..=MOST).contains(&settings.players));
        let &Settings {
            each,
            players: count,
            difference,
            vibrato,
        } = settings;
        let state = &mut self.state;
        if let Some(pull) = play.strike {
            state.now.notes = state.now.notes.wrapping_add(1);
            state.now.pull = pull;
        }
        state.now.hz = play.hz;
        state.now.gate = play.gate;
        self.told[state.write] = state.now;
        let new = state.new;
        state.new = false;
        let look = state.wait == 0;
        if look {
            state.wait = LOOK;
            // Players who differ add up as noises do, and players who hardly do
            // add up as one louder player. Hands that rock apart make them differ
            // too.
            let apart = difference + vibrato / ROCKED_APART;
            let alike = 1.0 - 0.5 * apart / (apart + ALIKE);
            // Whoever still fades counts as much as they are heard.
            let heard = if new {
                count as f32
            } else {
                self.players.iter().map(|player| player.own.here).sum()
            };
            let part = LEVEL * heard.max(1.0).powf(-alike);
            if new {
                state.part = part;
            }
            state.part_step = (part - state.part) / LOOK as f32;
        }
        state.wait -= 1;
        state.part += state.part_step;
        let mask = self.told.len() - 1;
        let technique = self.players[0].string.state.technique;
        let mut sum = 0.0;
        for (number, player) in self.players.iter_mut().enumerate() {
            let Player { string, own } = player;
            let wanted = number < count;
            if !wanted && own.here == 0.0 {
                continue;
            }
            let late = (state.latest * difference * own.late) as usize;
            let told = self.told[state.write.wrapping_sub(late) & mask];
            if own.here == 0.0 && !new {
                // Whoever joins takes their seat with a still string, and hears
                // what is told from now on. Until a new note they play as
                // the first player does.
                string.sit(technique);
                own.notes = told.notes;
                own.step = 0.0;
            }
            own.here = if new {
                1.0
            } else if wanted {
                (own.here + state.joins).min(1.0)
            } else {
                (own.here - state.joins).max(0.0)
            };
            if look {
                own.look(difference, vibrato);
            }
            own.bend += own.step;
            let mut each = each;
            each.speed *= 1.0 + BOWED * difference * own.speed;
            each.weight *= 1.0 + BOWED * difference * own.weight;
            // A note is new if it is ahead of the last one they started.
            let ahead = told.notes.wrapping_sub(own.notes) as i32;
            let strike = (ahead > 0).then_some(told.pull);
            own.notes = own.notes.wrapping_add(ahead.max(0) as u32);
            let play = Play {
                hz: told.hz * own.bend,
                gate: told.gate,
                strike,
                arm: play.arm,
            };
            let sound = own.here * string.tick(&each, play);
            hear(number, sound);
            sum += sound;
        }
        state.write = (state.write + 1) & mask;
        state.part * sum
    }
}

/// How far player `number`, from 0, is tuned from the note, in cents.
#[inline]
#[must_use]
pub fn tuned(number: usize, difference: f32) -> f32 {
    TUNED * difference * apart(number, 1)
}

/// The seed of player `number`.
fn seeded(seed: u32, number: usize) -> u32 {
    seed.wrapping_add(number as u32)
}

#[cfg(test)]
mod tests;
