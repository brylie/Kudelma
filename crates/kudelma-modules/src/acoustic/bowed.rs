//! `core.acoustic.bowed-string` (MT-ACOUS-03): a string, its bow, and its body.
//! Spec: `docs/design/bowed-string.md`. The algorithm is [`kudelma_dsp::bowed`]; this
//! module adds ports, parameters, and guards.

use kudelma_core::signal::trigger;
use kudelma_core::{
    Channels, FaceDraw, FaceKind, FaceSpec, Module, ModuleConfig, ModuleDescriptor, ModuleRole, Panel, ParamOptions,
    ParamSpec, PortDefault, PortIo, PortRange, PortSpec, ProcessContext, SignalType, Widget, param_index,
};
use kudelma_dsp::bowed::Bowed;

use super::bowing::{self, CONTROLS, DISPLAYS, INPUTS, OUT, PLAYER, Player, starts};
use super::{OCTAVE, Rest, StringLayout, bounded};
use crate::osc::stream_channel;
use crate::rand::{Streams, seed_from, seed_param};

/// The string, and the bow across it (bowed-string.md, Face).
static FACE: FaceSpec = FaceSpec {
    kind: FaceKind::Body,
    handles: &[],
    shows: &["position"],
    reads: &["swing", "lasts", "bow_used"],
    mode: Some("instrument"),
    draws: FaceDraw::Body {
        shape: |params| bowing::shape(params, 1),
        place: |params| params[bowing::POSITION],
        glow: None,
        swing: "swing",
        rings: "lasts",
        rattle: None,
        moves: Some("bow_used"),
        hardness: None,
        words: bowing::words,
        tones: None,
    },
};

/// How far the hand swings the pitch either way at first, in cents: inside the
/// 10 to 17.5 cents that string players use (J. Meyer, *Acustica* 76, 1992), and
/// the same as a String Section's, so one can take the other's place.
const NATURAL_VIBRATO: f32 = 12.0;

/// The controls: the player's, the seed of the hair's noise, and the hand's
/// vibrato.
const PARAMS: [ParamSpec; CONTROLS + 3] = {
    let [a, b, c, d, e, f, g, h, i] = PLAYER;
    let seed = seed_param(
        "Picks the noise of the hair and how the hand drifts. The same seed gives the same noise. A new one starts with the next note, or the arm's next stroke.",
    );
    let vibrato = ParamSpec {
        name: "vibrato",
        label: "Vibrato",
        description: "How far the hand rocks the pitch up and down, about six times a second. It starts a moment \
                      after each note and drifts as a player's does. At 0 the hand is still. Harmonics have none. A \
                      patched pitch moves the note as well.",
        min: 0.0,
        max: 50.0,
        default: NATURAL_VIBRATO,
        unit: "cents",
        options: ParamOptions::DEFAULT,
    };
    [a, b, c, d, e, f, g, h, i, seed, vibrato, OCTAVE]
};

/// `core.acoustic.bowed-string` (MT-ACOUS-03): one player for each voice.
pub static BOWED_STRING: ModuleDescriptor = ModuleDescriptor {
    id: "core.acoustic.bowed-string",
    version: 1,
    name: "Bowed String",
    category: "Acoustic",
    family: kudelma_core::Family::Sources,
    description: "A bowed string and the body it is tied to, calculated as you play: violin, viola, cello, double \
                  bass, viola da gamba, and erhu. A moving arm plays it.",
    inputs: &INPUTS,
    outputs: &[
        OUT,
        PortSpec {
            name: "bow",
            label: "Bow",
            signal: SignalType::Modulation,
            description: "Where on the bow the string is, from 0 at its start to 1 at its end. It goes up with one \
                          stroke and down with the next. An Endless bow goes up, or down when Speed is below 0 or the arm \
                          moves back, and goes on from the other end.",
            default: PortDefault::Value(0.0),
            range: PortRange::Span(0.0, 1.0),
            channels: Channels::PerChannel,
        },
        PortSpec {
            name: "turn",
            label: "Turn",
            signal: SignalType::Gate,
            description: "A trigger each time the bow begins to go the other way.",
            default: PortDefault::Value(0.0),
            range: PortRange::Signal,
            channels: Channels::PerChannel,
        },
    ],
    params: &PARAMS,
    role: ModuleRole::Dsp(|config| Box::new(BowedString::new(config, &BOWED_STREAMS, None))),
    panel: Panel::new(
        26,
        12,
        &[
            Widget::face(0, 0, 26, 6, &FACE),
            Widget::select(0, 6, "instrument").wide(9),
            Widget::select(9, 6, "technique").wide(9),
            Widget::two_way(18, 6, "bow_length").wide(8),
            Widget::knob(0, 9, "speed"),
            Widget::knob(3, 9, "weight"),
            Widget::knob(6, 9, "position"),
            Widget::knob(9, 9, "hair"),
            Widget::knob(12, 9, "body"),
            Widget::knob(15, 9, "mute"),
            Widget::knob(18, 9, "vibrato"),
            Widget::number(21, 9, "seed").wide(5),
        ],
    ),
    displays: &DISPLAYS,
    data: &[],
    roles: &[],
};

/// Bowed String's streams: one lane, the noise of the hair.
pub(crate) const BOWED_STREAMS: Streams = Streams::of(&BOWED_STRING, 1);

/// Adapt the named soloist's controls for the shared face. Instrument
/// never affects the bow drawing, only the time the player reports.
fn player_controls(params: &[f32]) -> [f32; CONTROLS] {
    let mut player = [0.0; CONTROLS];
    player[1..].copy_from_slice(&params[..CONTROLS - 1]);
    player
}

/// A soloist shows the technique on the same face without a selector.
static SOLO_FACE: FaceSpec = {
    let mut face = FACE;
    face.mode = None;
    if let FaceDraw::Body {
        ref mut shape,
        ref mut words,
        ref mut place,
        ..
    } = face.draws
    {
        *shape = |params| bowing::shape(&player_controls(params), 1);
        *words = |params| bowing::words(&player_controls(params));
        *place = |params| params[bowing::POSITION - 1];
    }
    face
};

/// All soloists use the same bow controls and outputs.
static SOLO_PANEL: Panel = Panel::new(
    26,
    12,
    &[
        Widget::face(0, 0, 26, 6, &SOLO_FACE),
        Widget::select(0, 6, "technique").wide(18),
        Widget::two_way(18, 6, "bow_length").wide(8),
        Widget::knob(0, 9, "speed"),
        Widget::knob(3, 9, "weight"),
        Widget::knob(6, 9, "position"),
        Widget::knob(9, 9, "hair"),
        Widget::knob(12, 9, "body"),
        Widget::knob(15, 9, "mute"),
        Widget::knob(18, 9, "vibrato"),
        Widget::number(21, 9, "seed").wide(5),
    ],
);

/// The soloist's own body and its own stream of hair noise and hand movement.
macro_rules! solo {
    ($module:ident, $streams:ident, $kind:ident, $id:literal, $name:literal, $description:literal) => {
        #[doc = $description]
        pub static $module: ModuleDescriptor = ModuleDescriptor {
            id: concat!("core.acoustic.", $id),
            name: $name,
            description: $description,
            params: {
                assert!(bowing::INSTRUMENT == 0);
                PARAMS.split_at(1).1
            },
            role: ModuleRole::Dsp(|config| {
                Box::new(BowedString::new(
                    config,
                    &$streams,
                    Some(kudelma_dsp::bowed::Instrument::$kind),
                ))
            }),
            panel: SOLO_PANEL,
            ..BOWED_STRING
        };
        pub(crate) const $streams: Streams = Streams::of(&$module, 1);
    };
}

solo!(
    VIOLIN,
    VIOLIN_STREAMS,
    Violin,
    "violin",
    "Violin",
    "A high solo string. Draw the bow near the bridge for a bright edge."
);
solo!(
    VIOLA,
    VIOLA_STREAMS,
    Viola,
    "viola",
    "Viola",
    "A lower solo string with a dark middle register. Ease the bow into a long note."
);
solo!(
    CELLO,
    CELLO_STREAMS,
    Cello,
    "cello",
    "Cello",
    "A low solo string. Draw the bow slowly or pluck a short bass line."
);
solo!(
    DOUBLE_BASS,
    DOUBLE_BASS_STREAMS,
    DoubleBass,
    "double-bass",
    "Double Bass",
    "A deep solo string. Give the lowest notes time to speak."
);
solo!(
    VIOLA_DA_GAMBA,
    VIOLA_DA_GAMBA_STREAMS,
    ViolaDaGamba,
    "viola-da-gamba",
    "Viola da Gamba",
    "A bass viol with gut strings. Play a bowed line or pluck each note."
);
solo!(
    ERHU,
    ERHU_STREAMS,
    Erhu,
    "erhu",
    "Erhu",
    "A high bowed string with a skin over the sound box. Slide between notes with Pitch."
);

/// A fixed or selectable solo instrument.
struct BowedString {
    layout: StringLayout,
    streams: &'static Streams,
    string: Bowed,
    player: Player,
    /// The knob's seed, the seed in use, and the copy it was taken for.
    seed: u32,
    active: u32,
    channel: usize,
    /// How far the hand swings, in cents, as last set.
    vibrato: f32,
    rest: Rest,
}

impl BowedString {
    const SEED: usize = param_index!(BOWED_STRING, "seed");
    const VIBRATO: usize = param_index!(BOWED_STRING, "vibrato");
    const OCTAVE: usize = param_index!(BOWED_STRING, "octave");

    /// A string at rest, with every parameter at its default.
    fn new(
        config: &ModuleConfig,
        streams: &'static Streams,
        instrument: Option<kudelma_dsp::bowed::Instrument>,
    ) -> Self {
        let mut player = Player::new(config.sample_rate);
        let layout = if let Some(instrument) = instrument {
            player.set(bowing::INSTRUMENT, instrument as u8 as f32);
            StringLayout::NAMED
        } else {
            StringLayout::FAMILY
        };
        let seed = BOWED_STRING.params[Self::SEED].default as u32;
        Self {
            string: Bowed::new(config.sample_rate, streams.word(seed, 0, 0).max(1)),
            player,
            layout,
            streams,
            seed,
            active: seed,
            channel: 0,
            vibrato: NATURAL_VIBRATO,
            rest: Rest::new(config.sample_rate),
        }
    }

    /// Draws the noise again from `seed`, at the start of a note. What rings goes on.
    fn reseed(&mut self, seed: u32) {
        self.active = seed;
        self.string.reseed(self.streams.word(seed, self.channel, 0).max(1));
    }
}

impl Module for BowedString {
    /// Takes the running state of another instance, with the waves on its string
    /// (ADR-0022). They are copied into this one's, so nothing is allocated.
    fn copy_state_from(&mut self, other: &dyn Module) -> bool {
        let Some(other) = other.as_any().downcast_ref::<Self>() else {
            return false;
        };
        if self.streams.descriptor.id != other.streams.descriptor.id || !self.string.copy_from(&other.string) {
            return false;
        }
        self.player = other.player;
        self.seed = other.seed;
        self.active = other.active;
        self.channel = other.channel;
        self.vibrato = other.vibrato;
        self.rest = other.rest;
        true
    }

    fn process(&mut self, ctx: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        if self.channel != stream_channel(ctx) {
            self.channel = stream_channel(ctx);
            self.reseed(self.active);
        }
        let params = core::array::from_fn(|index| self.layout.read(io, index));
        let seed = self.layout.read(io, Self::SEED);
        let vibrato = self.layout.read(io, Self::VIBRATO);
        let octave = self.layout.read(io, Self::OCTAVE);
        let (inputs, [out, bow, turn]) = io.split::<{ INPUTS.len() }, 3>();
        let [_, gate, _, arm] = inputs;
        for i in 0..out.len() {
            if self.rest.is_on() {
                if self.player.rests(gate[i], arm[i]) {
                    out[i] = 0.0;
                    bow[i] = self.string.used();
                    turn[i] = trigger(false);
                    continue;
                }
                self.rest.wake();
            }
            let next = seed.map_or(i, self.seed, seed_from);
            let (mut settings, play) = self.player.tick(i, &params, &octave, &inputs);
            settings.vibrato = bounded(&PARAMS[Self::VIBRATO], vibrato.at_or(i, self.vibrato));
            if next != self.active && starts(&play, &self.string) {
                self.reseed(next);
            }
            out[i] = self.string.tick(&settings, play);
            self.rest.hear(out[i], play.gate);
            bow[i] = self.string.used();
            turn[i] = trigger(self.string.turned());
        }
    }

    fn set_param(&mut self, index: usize, value: f32) {
        let index = self.layout.player(index);
        let value = bounded(&BOWED_STRING.params[index], value);
        self.rest.wake();
        if index == Self::SEED {
            self.seed = seed_from(value);
        } else if index == Self::VIBRATO {
            self.vibrato = value;
        } else if index == Self::OCTAVE {
            self.player.set_octave(value);
        } else {
            self.player.set(index, value);
        }
    }

    /// The knobs report their glide.
    fn param_glide(&self, index: usize) -> Option<f32> {
        self.player.glide(self.layout.player(index))
    }

    /// How wide it swings, how long a bow lasts, and how much of it is used.
    fn displays(&self, values: &mut [f32]) {
        self.player.displays(self.string.swing(), self.string.used(), values);
    }

    /// At rest, with every control at its target, and the noise from its start (live
    /// patching spec, rule 7).
    fn reset(&mut self) {
        self.active = self.seed;
        self.string
            .reset(self.streams.word(self.active, self.channel, 0).max(1));
        self.player.reset();
        self.rest.wake();
    }
}

#[cfg(test)]
mod tests;
