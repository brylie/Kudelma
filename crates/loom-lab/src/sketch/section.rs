//! Sections of bowed strings: players of the same instrument who play one part.
//!
//! - **Every player is a whole instrument** from `fiddles`. Nothing is copied,
//!   delayed, or blurred to sound like more.
//! - **They differ** as people do: how big the instrument is, how it is tuned,
//!   how soon the player is at the note, how hard and how fast the bow goes, and
//!   how the hand rocks for vibrato. The differences are numbers of our own.
//!   One control makes all of them smaller or larger.
//! - **They differ around the middle,** spread evenly but not in mirrored pairs,
//!   so the section stays in tune. Two players who are as far above the pitch as
//!   below it would beat in step with every other such pair, and the whole
//!   section would swell and sink.

use super::fiddles::{self, Fiddle, Kind, SOURCE};
use super::share;
use crate::instrument::{Control, Entry, Instrument, Play, Tuned};
use std::f32::consts::TAU;

/// How many may play, by the choice in the list.
const PLAYERS: [usize; 6] = [2, 3, 4, 6, 8, 12];

/// The most that can play.
const MOST: usize = 12;

/// The settings of one player, then the section's own. Eight play unless told
/// otherwise.
const CONTROLS: [Control; OWN + 3] = [
    fiddles::CONTROLS[0],
    fiddles::CONTROLS[1],
    fiddles::CONTROLS[2],
    fiddles::CONTROLS[3],
    fiddles::CONTROLS[4],
    fiddles::CONTROLS[5],
    fiddles::CONTROLS[6],
    fiddles::CONTROLS[7],
    fiddles::CONTROLS[8],
    Control {
        default: 4.0,
        ..Control::choice(
            "players",
            "Players",
            &["Two", "Three", "Four", "Six", "Eight", "Twelve"],
        )
    },
    Control::new("differ", "How much the players differ", "%", [0.0, 100.0], 50.0),
    Control::new("vibrato", "Vibrato", "cents", [0.0, 50.0], 12.0),
];

/// How many settings one player has.
const OWN: usize = fiddles::CONTROLS.len();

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
/// time stay under the lab's limit.
const LEVEL: f32 = 0.4;

/// Samples between two looks at what moves slowly.
const LOOK: u32 = 32;

/// One line of the catalogue.
macro_rules! entry {
    ($id:literal, $name:literal, $one:ident, $kind:ident) => {
        Entry {
            id: $id,
            name: $name,
            sketch: true,
            source: SOURCE,
            struck: false,
            pitches: fiddles::$one.pitches,
            tuned: Tuned::Repeats,
            controls: &CONTROLS,
            make: |rate| Box::new(Section::new(&fiddles::$kind, rate)),
        }
    };
}

/// The violins' line in the catalogue.
pub const VIOLINS_ENTRY: Entry = entry!("violins", "Violin section", VIOLIN_ENTRY, VIOLIN);
/// The violas'.
pub const VIOLAS_ENTRY: Entry = entry!("violas", "Viola section", VIOLA_ENTRY, VIOLA);
/// The cellos'.
pub const CELLOS_ENTRY: Entry = entry!("cellos", "Cello section", CELLO_ENTRY, CELLO);
/// The double basses'.
pub const BASSES_ENTRY: Entry = entry!("double-basses", "Double bass section", BASS_ENTRY, BASS);

/// What the section is told at one sample.
#[derive(Clone, Copy, Default)]
struct Told {
    hz: f32,
    gate: bool,
    strike: bool,
}

/// One player and how they differ, each from -1 to 1.
struct Player {
    fiddle: Fiddle,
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
}

/// The players, and what they were told of late.
struct Section {
    players: Vec<Player>,
    told: Box<[Told]>,
    write: usize,
    /// The most samples a player is late.
    latest: f32,
    wait: u32,
    /// How much of the section each player is, so that it stays as loud.
    part: f32,
}

/// A number from -1 to 1 for player `number` and trait `what`, spread evenly over
/// the players: the fractional parts of multiples of irrational numbers.
fn apart(number: usize, what: usize) -> f32 {
    let root = [0.618_034, 0.414_214, 0.732_051, 0.236_068, 0.645_751, 0.316_625][what];
    2.0 * ((number + 1) as f32 * root).fract() - 1.0
}

impl Section {
    /// A silent section of `kind`.
    fn new(kind: &Kind, rate: f32) -> Self {
        let players = (0..MOST)
            .map(|number| {
                let own = |what: usize| apart(number, what);
                Player {
                    fiddle: Fiddle::one_of(kind, rate, number as u32, 1.0 + SIZED * own(0)),
                    tuning: own(1),
                    speed: own(2),
                    weight: own(3),
                    late: 0.5 + 0.5 * own(4),
                    turn: (number as f32 * 0.618_034).fract(),
                    wide: own(5),
                    rocks: (ROCKS + ROCKS_APART * own(3)) * LOOK as f32 / rate,
                    bend: 1.0,
                    step: 0.0,
                }
            })
            .collect();
        Self {
            players,
            told: vec![Told::default(); ((LATEST * rate) as usize + 2).next_power_of_two()].into(),
            write: 0,
            latest: LATEST * rate,
            wait: 0,
            part: 0.0,
        }
    }
}

impl Instrument for Section {
    #[inline]
    fn tick(&mut self, play: &Play<'_>) -> f32 {
        let Some((own, &[count, differ, vibrato])) = play.controls.split_first_chunk::<OWN>() else {
            return 0.0;
        };
        let count = PLAYERS[(count as usize).min(PLAYERS.len() - 1)];
        let differ = share(differ);
        self.told[self.write] = Told {
            hz: play.hz,
            gate: play.gate,
            strike: play.strike,
        };
        let look = self.wait == 0;
        if look {
            self.wait = LOOK;
            // Players who differ add up as noises do, and players who hardly do
            // add up as one louder player.
            // Hands that rock apart make them differ too.
            let apart = differ + vibrato / ROCKED_APART;
            let alike = 1.0 - 0.5 * apart / (apart + ALIKE);
            self.part = LEVEL * (count as f32).powf(-alike);
        }
        self.wait -= 1;
        let mut sum = 0.0;
        for player in self.players.iter_mut().take(count) {
            if look {
                player.turn = (player.turn + player.rocks).fract();
                let rocks = vibrato * (1.0 + ROCKED * differ * player.wide) * (TAU * player.turn).sin();
                let cents = TUNED * differ * player.tuning + rocks;
                player.step = ((cents / 1200.0).exp2() - player.bend) / LOOK as f32;
            }
            player.bend += player.step;
            let late = (self.latest * differ * player.late) as usize;
            let told = self.told[self.write.wrapping_sub(late) & (self.told.len() - 1)];
            let mut controls = *own;
            controls[0] *= 1.0 + BOWED * differ * player.speed;
            controls[1] *= 1.0 + BOWED * differ * player.weight;
            sum += player.fiddle.tick(&Play {
                hz: told.hz * player.bend,
                gate: told.gate,
                strike: told.strike,
                velocity: play.velocity,
                controls: &controls,
            });
        }
        self.write = (self.write + 1) & (self.told.len() - 1);
        self.part * sum
    }

    fn voices(&self) -> usize {
        MOST
    }

    fn bytes(&self) -> usize {
        let players: usize = self.players.iter().map(|player| player.fiddle.bytes()).sum();
        let apart = self.players.len() * (size_of::<Player>() - size_of::<Fiddle>());
        size_of::<Self>() + players + apart + size_of_val(&*self.told)
    }
}

#[cfg(test)]
mod tests;
