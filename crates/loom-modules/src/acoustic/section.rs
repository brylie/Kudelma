//! `loom.acoustic.string-section` (MT-ACOUS-03): up to twelve bowed strings that
//! play one part. Spec: `docs/design/bowed-string.md`. The algorithm is
//! [`loom_dsp::bowed::section`]; this module adds ports, parameters, and guards.

use loom_core::{
    BodyWords, FaceDraw, FaceKind, FaceSpec, Handle, Module, ModuleConfig, ModuleDescriptor, ModuleRole, Panel,
    ParamOptions, ParamSpec, PortIo, ProcessContext, Widget, param_index,
};
use loom_dsp::bowed::section::{Section, Settings};
use loom_rt::Smoothed;

use super::bowing::{self, CONTROLS, DISPLAYS, INPUTS, OUT, PLAYER, Player, share};
use super::{GLIDE, bounded};
use crate::osc::stream_channel;
use crate::rand::{Streams, seed_from, seed_param};

/// How many play, by the choice of Players.
const COUNTS: [u8; 6] = [2, 3, 4, 6, 8, 12];

/// How many play in choice `value` of Players.
#[inline]
fn count_of(value: f32) -> u8 {
    COUNTS[(value.round() as usize).min(COUNTS.len() - 1)]
}

/// The corner's words: what a player most needs to know now, or how many play.
fn words(params: &[f32]) -> BodyWords {
    match bowing::words(params) {
        BodyWords::Time("Bow") => BodyWords::Counts(count_of(params[StringSection::PLAYERS]), "players"),
        words => words,
    }
}

/// The string, and a bow across it for each player (bowed-string.md, Face).
static FACE: FaceSpec = FaceSpec {
    kind: FaceKind::Body,
    handles: &[Handle::along("position")],
    reads: &["swing", "lasts", "bow_used"],
    mode: Some("instrument"),
    draws: FaceDraw::Body {
        shape: |params| bowing::shape(params, count_of(params[StringSection::PLAYERS])),
        place: |params| params[bowing::POSITION],
        glow: None,
        swing: "swing",
        rings: "lasts",
        rattle: None,
        moves: Some("bow_used"),
        words,
    },
};

/// The controls: each player's, and the section's.
const PARAMS: [ParamSpec; CONTROLS + 4] = {
    let [a, b, c, d, e, f, g, h, i] = PLAYER;
    let players = ParamSpec {
        name: "players",
        label: "Players",
        description: "How many play. Each one costs as much as a Bowed String.",
        min: 0.0,
        max: 5.0,
        default: 4.0,
        unit: "",
        options: ParamOptions::DEFAULT,
    }
    .integer()
    .choices(&["2", "3", "4", "6", "8", "12"]);
    let difference = share(
        "difference",
        "Difference",
        "How much the players differ in tuning, time, bow, and body.",
        0.5,
    );
    let vibrato = ParamSpec {
        name: "vibrato",
        label: "Vibrato",
        description: "How far each player's hand rocks, at a speed of their own.",
        min: 0.0,
        max: 50.0,
        default: 12.0,
        unit: "cents",
        options: ParamOptions::DEFAULT,
    };
    let seed = seed_param("Picks the hands and the hair of the players. The same seed gives the same players.");
    [a, b, c, d, e, f, g, h, i, players, difference, vibrato, seed]
};

/// `loom.acoustic.string-section` (MT-ACOUS-03): two to twelve players for each
/// voice.
pub static STRING_SECTION: ModuleDescriptor = ModuleDescriptor {
    id: "loom.acoustic.string-section",
    version: 1,
    name: "String Section",
    category: "Acoustic",
    family: loom_core::Family::Sources,
    description: "Two to twelve bowed strings that play one part, each a whole instrument with a player of its own. \
                  It costs as much as that many Bowed Strings.",
    inputs: &INPUTS,
    outputs: &[OUT],
    params: &PARAMS,
    role: ModuleRole::Dsp(|config| Box::new(StringSection::new(config))),
    panel: Panel::new(
        19,
        19,
        &[
            Widget::face(0, 0, 19, 7, &FACE),
            Widget::select(0, 7, "instrument").wide(7),
            Widget::select(7, 7, "technique").wide(6),
            Widget::select(13, 7, "bow_length").wide(6),
            Widget::select(0, 10, "players").wide(7),
            Widget::number(14, 10, "seed"),
            Widget::knob(1, 13, "speed"),
            Widget::knob(6, 13, "weight"),
            Widget::knob(11, 13, "position"),
            Widget::knob(16, 13, "hair"),
            Widget::knob(1, 16, "body"),
            Widget::knob(6, 16, "mute"),
            // Its value has a long unit, so it stands inside the row.
            Widget::knob(11, 16, "vibrato"),
            Widget::knob(16, 16, "difference"),
        ],
    ),
    displays: &DISPLAYS,
    data: &[],
    roles: &[],
};

/// String Section's streams: one lane, the hands and the hair of its players.
pub(crate) const SECTION_STREAMS: Streams = Streams::of(&STRING_SECTION, 1);

/// The players' seed word for `seed` on the copy at `channel`. The algorithm takes no
/// 0.
fn word(seed: u32, channel: usize) -> u32 {
    SECTION_STREAMS.word(seed, channel, 0).max(1)
}

/// State for `loom.acoustic.string-section`.
struct StringSection {
    section: Section,
    player: Player,
    players: f32,
    difference: Smoothed,
    vibrato: Smoothed,
    /// The knob's seed, the seed in use, and the copy it was taken for.
    seed: u32,
    active: u32,
    channel: usize,
}

impl StringSection {
    const PLAYERS: usize = param_index!(STRING_SECTION, "players");
    const DIFFERENCE: usize = param_index!(STRING_SECTION, "difference");
    const VIBRATO: usize = param_index!(STRING_SECTION, "vibrato");
    const SEED: usize = param_index!(STRING_SECTION, "seed");

    /// A section at rest, with every parameter at its default.
    fn new(config: &ModuleConfig) -> Self {
        let default = |i: usize| STRING_SECTION.params[i].default;
        let smoothed = |i: usize| Smoothed::new(default(i), config.sample_rate, GLIDE);
        let seed = default(Self::SEED) as u32;
        Self {
            section: Section::new(config.sample_rate, word(seed, 0)),
            player: Player::new(config.sample_rate),
            players: default(Self::PLAYERS),
            difference: smoothed(Self::DIFFERENCE),
            vibrato: smoothed(Self::VIBRATO),
            seed,
            active: seed,
            channel: 0,
        }
    }

    /// Draws the players again from `seed`. What rings goes on.
    fn reseed(&mut self, seed: u32) {
        self.active = seed;
        self.section.reseed(word(seed, self.channel));
    }
}

impl Module for StringSection {
    /// Takes the running state of another instance, with the waves on its strings
    /// (ADR-0022). They are copied into this one's, so nothing is allocated.
    fn copy_state_from(&mut self, other: &dyn Module) -> bool {
        let Some(other) = other.as_any().downcast_ref::<Self>() else {
            return false;
        };
        if !self.section.copy_from(&other.section) {
            return false;
        }
        self.player = other.player;
        self.players = other.players;
        self.difference = other.difference;
        self.vibrato = other.vibrato;
        self.seed = other.seed;
        self.active = other.active;
        self.channel = other.channel;
        true
    }

    fn process(&mut self, ctx: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        if self.channel != stream_channel(ctx) {
            self.channel = stream_channel(ctx);
            self.reseed(self.active);
        }
        let params = core::array::from_fn(|index| io.param(index));
        let [players, difference, vibrato] =
            [Self::PLAYERS, Self::DIFFERENCE, Self::VIBRATO].map(|index| io.param(index));
        let seed = io.param(Self::SEED);
        let (inputs, [out]) = io.split::<{ INPUTS.len() }, 1>();
        let read = |index: usize, value: f32| bounded(&STRING_SECTION.params[index], value);
        for (i, out) in out.iter_mut().enumerate() {
            let next = seed.map_or(i, self.seed, seed_from);
            if next != self.active {
                self.reseed(next);
            }
            let (each, play) = self.player.tick(i, &params, &inputs);
            let settings = Settings {
                each,
                players: usize::from(count_of(read(Self::PLAYERS, players.at_or(i, self.players)))),
                difference: read(Self::DIFFERENCE, difference.at_or(i, self.difference.tick())),
                vibrato: read(Self::VIBRATO, vibrato.at_or(i, self.vibrato.tick())),
            };
            *out = self.section.tick(&settings, play);
        }
    }

    fn set_param(&mut self, index: usize, value: f32) {
        let value = bounded(&STRING_SECTION.params[index], value);
        match index {
            Self::PLAYERS => self.players = value,
            Self::DIFFERENCE => self.difference.set_target(value),
            Self::VIBRATO => self.vibrato.set_target(value),
            Self::SEED => {
                self.seed = seed_from(value);
                self.reseed(self.seed);
            }
            _ => self.player.set(index, value),
        }
    }

    /// The knobs report their glide.
    fn param_glide(&self, index: usize) -> Option<f32> {
        match index {
            Self::DIFFERENCE => self.difference.gliding(),
            Self::VIBRATO => self.vibrato.gliding(),
            _ => self.player.glide(index),
        }
    }

    /// The first player stands for all: how wide the string swings, how long a bow
    /// lasts, and how much of it is used.
    fn displays(&self, values: &mut [f32]) {
        let first = self.section.leader();
        self.player.displays(first.swing(), first.used(), values);
    }

    /// At rest, with every control at its target, and the players from their start
    /// (live patching spec, rule 7).
    fn reset(&mut self) {
        self.section.reset(word(self.active, self.channel));
        self.player.reset();
        for smoothed in [&mut self.difference, &mut self.vibrato] {
            let target = smoothed.target();
            smoothed.reset(target);
        }
    }
}

#[cfg(test)]
mod tests;
