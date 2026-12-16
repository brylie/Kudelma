//! `loom.acoustic.drum` (MT-ACOUS-07): a round skin that is struck. Spec:
//! `docs/design/drum.md`. The algorithm is [`loom_dsp::skins`]; this module adds
//! ports, parameters, and guards.

use loom_core::signal::EdgeDetector;
use loom_core::{
    BodyShape, BodyWords, Channels, DisplayFormat, DisplayKind, DisplayRange, DisplaySpec, FaceDraw, FaceKind,
    FaceSpec, Handle, Module, ModuleConfig, ModuleDescriptor, ModuleRole, Panel, ParamOptions, ParamSpec, PortDefault,
    PortIo, PortRange, PortSpec, ProcessContext, SignalType, Widget, input_index, param_index,
};
use loom_dsp::skins::{Instrument, Settings, Skin};
use loom_rt::Smoothed;

use super::{GLIDE, STILL, bounded, note, strength};
use crate::osc::stream_channel;
use crate::rand::{Streams, seed_from, seed_param};

/// The snare drum's place in the list, whose wires have controls.
const SNARE: u32 = 3;

/// The choice of Instrument in `value`.
#[inline]
fn instrument_of(value: f32) -> Instrument {
    Instrument::ALL[(value.round() as usize).min(Instrument::ALL.len() - 1)]
}

/// Where the skin is struck, as a share of it from its left rim, for the module's
/// parameters. The middle of the skin is at a half.
fn place(params: &[f32]) -> f32 {
    0.5 * instrument_of(params[Drum::INSTRUMENT]).place_at(params[Drum::POSITION])
}

/// The skin, how far it swings, where it is struck, and the wires below it
/// (drum.md, Face).
static FACE: FaceSpec = FaceSpec {
    kind: FaceKind::Body,
    handles: &[Handle::along("position")],
    reads: &["swing", "rings", "rattle"],
    mode: Some("instrument"),
    draws: FaceDraw::Body {
        shape: |params| BodyShape::Skin {
            wires: instrument_of(params[Drum::INSTRUMENT]).has_snares(),
        },
        place,
        glow: None,
        swing: "swing",
        rings: "rings",
        rattle: Some("rattle"),
        moves: None,
        words: |_| BodyWords::Time("Rings"),
    },
};

/// `loom.acoustic.drum` (MT-ACOUS-07): a struck skin, one for each voice.
pub static DRUM: ModuleDescriptor = ModuleDescriptor {
    id: "loom.acoustic.drum",
    version: 1,
    name: "Drum",
    category: "Acoustic",
    family: loom_core::Family::Sources,
    description: "A struck skin, calculated as you play: timpani, tom, bass drum, snare drum, frame drum, and hand \
                  drum.",
    inputs: &[
        PortSpec {
            name: "pitch",
            label: "Pitch",
            signal: SignalType::Pitch,
            description: "The note the skin settles on, followed while it rings, as a pedal tunes a timpani. 0 is \
                          middle C, and +0.1 is one octave up. With no cable, the drum plays its own usual note.",
            default: PortDefault::Value(0.0),
            range: PortRange::Signal,
            channels: Channels::Downmix,
        },
        PortSpec {
            name: "gate",
            label: "Gate",
            signal: SignalType::Gate,
            description: "A rising edge strikes. The end of the gate does nothing.",
            default: PortDefault::Value(0.0),
            range: PortRange::Signal,
            channels: Channels::Downmix,
        },
        PortSpec {
            name: "velocity",
            label: "Velocity",
            signal: SignalType::Modulation,
            description: "How hard the stroke is, from 0 to 1, read when it lands. Harder is louder and brighter, and \
                          falls farther in pitch.",
            default: PortDefault::Value(1.0),
            range: PortRange::Span(0.0, 1.0),
            channels: Channels::Downmix,
        },
    ],
    outputs: &[PortSpec {
        name: "out",
        label: "Out",
        signal: SignalType::Audio,
        description: "The sound, one channel for each voice.",
        default: PortDefault::Value(0.0),
        range: PortRange::Signal,
        channels: Channels::PerChannel,
    }],
    params: &[
        ParamSpec {
            name: "instrument",
            label: "Instrument",
            description: "Which drum plays. A new one plays from the next stroke, and moves no other control.",
            min: 0.0,
            max: 5.0,
            default: 1.0,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .integer()
        .choices(&["Timpani", "Tom", "Bass drum", "Snare drum", "Frame drum", "Hand drum"]),
        ParamSpec {
            name: "hardness",
            label: "Hardness",
            description: "What strikes next, from felt to wood, or from the palm to the fingers. 50% is the drum's usual one.",
            min: 0.0,
            max: 1.0,
            default: 0.5,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .percent(),
        ParamSpec {
            name: "position",
            label: "Position",
            description: "Where the next stroke lands: 0% at the rim, and 100% in the middle of the skin. 50% is the drum's usual place.",
            min: 0.0,
            max: 1.0,
            default: 0.5,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .percent(),
        ParamSpec {
            name: "pitch_drop",
            label: "Pitch drop",
            description: "How far a hard stroke falls to its note, beside the real drum: 0 is not at all, and 1 is the real one.",
            min: 0.0,
            max: 3.0,
            default: 1.0,
            unit: "",
            options: ParamOptions::DEFAULT,
        },
        ParamSpec {
            name: "ring",
            label: "Ring",
            description: "How long it rings beside the real drum: 1 is the real one, and 2 twice as long.",
            min: 0.2,
            max: 3.0,
            default: 1.0,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .logarithmic(),
        ParamSpec {
            name: "damp",
            label: "Damp",
            description: "A hand on the skin, which stops it sooner.",
            min: 0.0,
            max: 1.0,
            default: 0.0,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .percent(),
        ParamSpec {
            name: "snares",
            label: "Snares",
            description: "How loud the wires under the skin are.",
            min: 0.0,
            max: 1.0,
            default: 0.6,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .percent()
        .shown_when("instrument", &[SNARE]),
        ParamSpec {
            name: "snare_tension",
            label: "Snare tension",
            description: "How tight the wires are. Tighter ones need a harder stroke, and stop sooner.",
            min: 0.0,
            max: 1.0,
            default: 0.4,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .percent()
        .shown_when("instrument", &[SNARE]),
        seed_param("Picks the noise of the wires. The same seed gives the same noise.")
            .shown_when("instrument", &[SNARE]),
    ],
    role: ModuleRole::Dsp(|config| Box::new(Drum::new(config))),
    panel: Panel::new(
        18,
        13,
        &[
            Widget::face(0, 0, 18, 7, &FACE),
            Widget::select(0, 7, "instrument"),
            Widget::number(13, 7, "seed"),
            Widget::knob(7, 7, "snares"),
            Widget::knob(10, 7, "snare_tension"),
            Widget::knob(1, 10, "hardness"),
            Widget::knob(4, 10, "position"),
            Widget::knob(7, 10, "pitch_drop").captioned("Drop"),
            Widget::knob(10, 10, "ring"),
            Widget::knob(13, 10, "damp"),
        ],
    ),
    displays: &[
        DisplaySpec {
            name: "swing",
            label: "Swing",
            description: "How far the skin swings now, from 0 at rest to 1 for a hard stroke.",
            kind: DisplayKind::Level,
            range: DisplayRange::UNIT,
            text: None,
        },
        DisplaySpec {
            name: "rings",
            label: "Rings",
            description: "How long this note takes to fall 60 dB.",
            kind: DisplayKind::Level,
            range: DisplayRange {
                min: 0.0,
                max: 120.0,
                unit: "s",
                format: DisplayFormat::Number { decimals: 1 },
            },
            text: None,
        },
        DisplaySpec {
            name: "rattle",
            label: "Rattle",
            description: "How far the wires of a snare drum are thrown now, from 0 at rest to 1 for a hard stroke.",
            kind: DisplayKind::Level,
            range: DisplayRange::UNIT,
            text: None,
        },
    ],
    data: &[],
    roles: &[],
};

/// Drum's streams: one lane, the noise of the wires.
pub(crate) const DRUM_STREAMS: Streams = Streams::of(&DRUM, 1);

/// The wires' seed word for `seed` on the copy at `channel`. The algorithm takes
/// no 0.
fn word(seed: u32, channel: usize) -> u32 {
    DRUM_STREAMS.word(seed, channel, 0).max(1)
}

/// State for `loom.acoustic.drum`.
struct Drum {
    skin: Skin,
    gate: EdgeDetector,
    /// The controls that wait for a stroke.
    instrument: f32,
    hardness: f32,
    position: f32,
    /// The controls that act at once.
    pitch_drop: Smoothed,
    ring: Smoothed,
    damp: Smoothed,
    snares: Smoothed,
    snare_tension: Smoothed,
    /// The knob's seed, the seed in use, and the copy it was taken for.
    seed: u32,
    active: u32,
    channel: usize,
    /// The last pitch read, and its note in hertz.
    pitch: f32,
    hz: f32,
    /// How long the note rings, in seconds, for the face: worked out once a
    /// block.
    rings: f32,
}

impl Drum {
    const PITCH: usize = input_index!(DRUM, "pitch");

    const INSTRUMENT: usize = param_index!(DRUM, "instrument");
    const HARDNESS: usize = param_index!(DRUM, "hardness");
    const POSITION: usize = param_index!(DRUM, "position");
    const PITCH_DROP: usize = param_index!(DRUM, "pitch_drop");
    const RING: usize = param_index!(DRUM, "ring");
    const DAMP: usize = param_index!(DRUM, "damp");
    const SNARES: usize = param_index!(DRUM, "snares");
    const SNARE_TENSION: usize = param_index!(DRUM, "snare_tension");
    const SEED: usize = param_index!(DRUM, "seed");

    /// A drum at rest, with every parameter at its default.
    fn new(config: &ModuleConfig) -> Self {
        let default = |i: usize| DRUM.params[i].default;
        let smoothed = |i: usize| Smoothed::new(default(i), config.sample_rate, GLIDE);
        let seed = default(Self::SEED) as u32;
        Self {
            skin: Skin::new(config.sample_rate, word(seed, 0)),
            gate: EdgeDetector::new(),
            instrument: default(Self::INSTRUMENT),
            hardness: default(Self::HARDNESS),
            position: default(Self::POSITION),
            pitch_drop: smoothed(Self::PITCH_DROP),
            ring: smoothed(Self::RING),
            damp: smoothed(Self::DAMP),
            snares: smoothed(Self::SNARES),
            snare_tension: smoothed(Self::SNARE_TENSION),
            seed,
            active: seed,
            channel: 0,
            pitch: 0.0,
            hz: note(0.0, 0.0),
            rings: 0.0,
        }
    }

    /// Starts the wires' noise again from `seed`. The skin rings on.
    fn reseed(&mut self, seed: u32) {
        self.active = seed;
        self.skin.reseed(word(seed, self.channel));
    }

    /// The parameter at `index` that glides, if it is one.
    fn gliding(&mut self, index: usize) -> Option<&mut Smoothed> {
        match index {
            Self::PITCH_DROP => Some(&mut self.pitch_drop),
            Self::RING => Some(&mut self.ring),
            Self::DAMP => Some(&mut self.damp),
            Self::SNARES => Some(&mut self.snares),
            Self::SNARE_TENSION => Some(&mut self.snare_tension),
            _ => None,
        }
    }
}

impl Module for Drum {
    /// Takes the running state of another instance (ADR-0022). A copy for
    /// another voice or side starts its own noise when it runs.
    fn copy_state_from(&mut self, other: &dyn Module) -> bool {
        let Some(other) = other.as_any().downcast_ref::<Self>() else {
            return false;
        };
        self.skin = other.skin;
        self.gate = other.gate;
        self.instrument = other.instrument;
        self.hardness = other.hardness;
        self.position = other.position;
        self.pitch_drop = other.pitch_drop;
        self.ring = other.ring;
        self.damp = other.damp;
        self.snares = other.snares;
        self.snare_tension = other.snare_tension;
        self.seed = other.seed;
        self.active = other.active;
        self.channel = other.channel;
        self.pitch = other.pitch;
        self.hz = other.hz;
        self.rings = other.rings;
        true
    }

    fn process(&mut self, ctx: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        const INDICES: [usize; 8] = [
            Drum::INSTRUMENT,
            Drum::HARDNESS,
            Drum::POSITION,
            Drum::PITCH_DROP,
            Drum::RING,
            Drum::DAMP,
            Drum::SNARES,
            Drum::SNARE_TENSION,
        ];
        if self.channel != stream_channel(ctx) {
            self.channel = stream_channel(ctx);
            self.reseed(self.active);
        }
        let params = INDICES.map(|index| io.param(index));
        let seed = io.param(Self::SEED);
        // With nothing in Pitch, each drum plays its own note (drum.md, Ports).
        let own_note = io.uses_default(Self::PITCH);
        let ([pitch_in, gate, velocity], [out]) = io.split::<3, 1>();
        let mut rings = 1.0;
        for i in 0..out.len() {
            let own = [
                self.instrument,
                self.hardness,
                self.position,
                self.pitch_drop.tick(),
                self.ring.tick(),
                self.damp.tick(),
                self.snares.tick(),
                self.snare_tension.tick(),
            ];
            let [instrument, hardness, position, drop, ring, damp, snares, tension] =
                core::array::from_fn(|k| bounded(&DRUM.params[INDICES[k]], params[k].at_or(i, own[k])));
            let next = seed.map_or(i, self.seed, seed_from);
            if next != self.active {
                self.reseed(next);
            }
            // A pitch that holds still is worked out once.
            if pitch_in[i] != self.pitch {
                self.pitch = pitch_in[i];
                self.hz = note(self.pitch, self.hz);
            }
            let stroke = self.gate.rising(gate[i]).then(|| strength(velocity[i]));
            let instrument = instrument_of(instrument);
            let hz = if own_note {
                // What rings keeps its note until the next stroke.
                let plays = if stroke.is_some() {
                    instrument
                } else {
                    self.skin.instrument()
                };
                plays.usual_hz()
            } else {
                self.hz
            };
            let settings = Settings {
                instrument,
                hz,
                hardness: instrument.hardness_at(hardness),
                place: instrument.place_at(position),
                drop,
                ring,
                damp,
                snares,
                tension,
            };
            out[i] = self.skin.tick(&settings, stroke);
            rings = ring;
        }
        // At rest the face tells of the drum that the next stroke plays.
        let instrument = if self.skin.swing() < STILL {
            instrument_of(self.instrument)
        } else {
            self.skin.instrument()
        };
        let hz = if own_note { instrument.usual_hz() } else { self.hz };
        self.rings = instrument.rings_for(hz) * rings;
    }

    fn set_param(&mut self, index: usize, value: f32) {
        let value = bounded(&DRUM.params[index], value);
        match index {
            Self::INSTRUMENT => self.instrument = value,
            Self::HARDNESS => self.hardness = value,
            Self::POSITION => self.position = value,
            Self::SEED => {
                self.seed = seed_from(value);
                self.reseed(self.seed);
            }
            _ => {
                if let Some(smoothed) = self.gliding(index) {
                    smoothed.set_target(value);
                }
            }
        }
    }

    /// The controls that act at once report their glide.
    fn param_glide(&self, index: usize) -> Option<f32> {
        match index {
            Self::PITCH_DROP => self.pitch_drop.gliding(),
            Self::RING => self.ring.gliding(),
            Self::DAMP => self.damp.gliding(),
            Self::SNARES => self.snares.gliding(),
            Self::SNARE_TENSION => self.snare_tension.gliding(),
            _ => None,
        }
    }

    /// How far it swings, how long it rings, and how far its wires are thrown.
    fn displays(&self, values: &mut [f32]) {
        if let [swing, rings, rattle] = values {
            *swing = self.skin.swing().min(1.0);
            *rings = self.rings;
            *rattle = self.skin.rattles().min(1.0);
        }
    }

    /// At rest, with every control at its target, and the noise from its start
    /// (live patching spec, rule 7).
    fn reset(&mut self) {
        self.skin.reset(word(self.active, self.channel));
        self.gate.reset();
        for index in 0..DRUM.params.len() {
            if let Some(smoothed) = self.gliding(index) {
                let target = smoothed.target();
                smoothed.reset(target);
            }
        }
    }
}

#[cfg(test)]
mod tests;
