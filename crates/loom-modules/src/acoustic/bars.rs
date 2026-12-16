//! `loom.acoustic.bars-and-bells` (MT-ACOUS-01): struck bars, bells, bowls,
//! and tines. Spec: `docs/design/bars-and-bells.md`. The algorithm is
//! [`loom_dsp::solids`]; this module adds ports, parameters, and guards.

use loom_core::signal::{EdgeDetector, pitch};
use loom_core::{
    BodyShape, Channels, DisplayFormat, DisplayKind, DisplayRange, DisplaySpec, FaceDraw, FaceKind, FaceSpec, Handle,
    Module, ModuleConfig, ModuleDescriptor, ModuleRole, Panel, ParamOptions, ParamSpec, PortDefault, PortIo, PortRange,
    PortSpec, ProcessContext, SignalType, Widget, param_index,
};
use loom_dsp::solids::{Instrument, Settings, Solid};
use loom_rt::Smoothed;

/// The lowest and highest note, in hertz: a pitch beyond them plays at them.
const LOWEST_HZ: f32 = 8.0;
const HIGHEST_HZ: f32 = 20_000.0;

/// How long a knob that acts at once takes to arrive, in seconds.
const GLIDE: f32 = 0.02;

/// The choices of Instrument that are bars, free at both ends.
const BARS: &[u32] = &[0, 1, 2, 3];
/// The choices of Instrument with a tube under each bar.
const TUBES: &[u32] = &[0, 1, 2];
/// The choices of Instrument whose modes are pairs that beat.
const PAIRS: &[u32] = &[4, 5];

/// A swing this small is no longer seen.
const STILL: f32 = 1e-3;

/// The choice of Instrument in `value`.
#[inline]
fn instrument_of(value: f32) -> Instrument {
    Instrument::ALL[(value.round() as usize).min(Instrument::ALL.len() - 1)]
}

/// What the face draws for the module's parameters.
fn body(params: &[f32]) -> BodyShape {
    match instrument_of(params[Bars::INSTRUMENT]) {
        Instrument::TubularBells => BodyShape::Tube,
        Instrument::SingingBowl => BodyShape::Bowl,
        Instrument::Kalimba => BodyShape::Tine,
        Instrument::Marimba
        | Instrument::Xylophone
        | Instrument::Vibraphone
        | Instrument::Glockenspiel
        | Instrument::Celesta => BodyShape::Bar,
    }
}

/// What rings, how far it swings, and where it is struck (bars-and-bells.md,
/// Face).
static FACE: FaceSpec = FaceSpec {
    kind: FaceKind::Body,
    handles: &[Handle::along("position")],
    reads: &["swing", "rings"],
    mode: Some("instrument"),
    draws: FaceDraw::Body {
        shape: body,
        swing: "swing",
        rings: "rings",
    },
};

/// `loom.acoustic.bars-and-bells` (MT-ACOUS-01): struck bars, bells, bowls,
/// and tines, one solid for each voice.
pub static BARS_AND_BELLS: ModuleDescriptor = ModuleDescriptor {
    id: "loom.acoustic.bars-and-bells",
    version: 1,
    name: "Bars and Bells",
    category: "Acoustic",
    family: loom_core::Family::Sources,
    description: "Struck bars, bells, bowls, and tines, calculated as you play: marimba, vibraphone, tubular bells, \
                  kalimba, and more.",
    inputs: &[
        PortSpec {
            name: "pitch",
            label: "Pitch",
            signal: SignalType::Pitch,
            description: "The note, read when it is struck. 0 is middle C, and +0.1 is one octave up.",
            default: PortDefault::Value(0.0),
            range: PortRange::Signal,
            channels: Channels::Downmix,
        },
        PortSpec {
            name: "gate",
            label: "Gate",
            signal: SignalType::Gate,
            description: "A rising edge strikes. With Let ring off, the note stops when the gate ends.",
            default: PortDefault::Value(0.0),
            range: PortRange::Signal,
            channels: Channels::Downmix,
        },
        PortSpec {
            name: "velocity",
            label: "Velocity",
            signal: SignalType::Modulation,
            description: "How fast the mallet lands, from 0 to 1, read when it strikes. Faster is louder and brighter.",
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
            description: "What rings. A new one plays from the next strike, and moves no other control.",
            min: 0.0,
            max: 7.0,
            default: 0.0,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .integer()
        .choices(&[
            "Marimba",
            "Xylophone",
            "Vibraphone",
            "Glockenspiel",
            "Tubular bells",
            "Singing bowl",
            "Kalimba",
            "Celesta",
        ]),
        ParamSpec {
            name: "hardness",
            label: "Hardness",
            description: "The mallet of the next strike, from soft yarn to hard plastic, or from the flesh of the \
                          thumb to the nail. 50% is the instrument's usual one.",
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
            description: "Where the next strike lands on a bar: 0% is its end, and 100% its middle.",
            min: 0.0,
            max: 1.0,
            default: 0.84,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .percent()
        .shown_when("instrument", BARS),
        ParamSpec {
            name: "ring",
            label: "Ring",
            description: "How long it rings beside the real instrument: 1 is the real one, and 2 twice as long.",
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
            description: "A mallet or a hand left on it. At 100% only a dead stroke is left.",
            min: 0.0,
            max: 1.0,
            default: 0.0,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .percent(),
        ParamSpec {
            name: "resonator",
            label: "Resonator",
            description: "How far the tube under the bar is open. An LFO here is a vibraphone's motor.",
            min: 0.0,
            max: 1.0,
            default: 1.0,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .percent()
        .shown_when("instrument", TUBES),
        ParamSpec {
            name: "beats",
            label: "Beats",
            description: "How fast the two modes of each pair beat, for the lowest pair. Higher pairs beat faster.",
            min: 0.0,
            max: 4.0,
            default: 1.0,
            unit: "Hz",
            options: ParamOptions::DEFAULT,
        }
        .shown_when("instrument", PAIRS),
        ParamSpec {
            name: "let_ring",
            label: "Let ring",
            description: "On: a note rings out. Off: it stops when the gate ends.",
            min: 0.0,
            max: 1.0,
            default: 1.0,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .integer()
        .choices(&["Off", "On"]),
    ],
    role: ModuleRole::Dsp(|config| Box::new(Bars::new(config))),
    panel: Panel::new(
        18,
        13,
        // A free unit on each side of Resonator, and one before Hardness, give
        // their captions room.
        &[
            Widget::face(0, 0, 18, 7, &FACE),
            Widget::select(1, 7, "instrument"),
            Widget::toggle(15, 7, "let_ring"),
            Widget::knob(1, 10, "hardness"),
            Widget::knob(4, 10, "ring"),
            Widget::knob(7, 10, "damp"),
            Widget::knob(10, 10, "position"),
            Widget::knob(14, 10, "resonator"),
            Widget::knob(10, 10, "beats"),
        ],
    ),
    displays: &[
        DisplaySpec {
            name: "swing",
            label: "Swing",
            description: "How far it swings now, from 0 at rest to 1 for a hard strike.",
            kind: DisplayKind::Level,
            range: DisplayRange::UNIT,
            text: None,
        },
        DisplaySpec {
            name: "rings",
            label: "Rings",
            description: "How long the lowest mode of this note takes to fall 60 dB.",
            kind: DisplayKind::Level,
            range: DisplayRange {
                min: 0.0,
                max: 60.0,
                unit: "s",
                format: DisplayFormat::Number { decimals: 1 },
            },
            text: None,
        },
    ],
    data: &[],
    roles: &[],
};

/// State for `loom.acoustic.bars-and-bells`.
#[derive(Clone)]
struct Bars {
    solid: Solid,
    gate: EdgeDetector,
    /// The controls that wait for a strike, and Let ring.
    instrument: f32,
    hardness: f32,
    position: f32,
    let_ring: f32,
    /// The controls that act at once.
    ring: Smoothed,
    damp: Smoothed,
    resonator: Smoothed,
    beats: Smoothed,
    /// The note of the last strike, in hertz.
    hz: f32,
    /// How long that note rings, in seconds, for the face: worked out once a
    /// block.
    rings: f32,
}

impl Bars {
    const INSTRUMENT: usize = param_index!(BARS_AND_BELLS, "instrument");
    const HARDNESS: usize = param_index!(BARS_AND_BELLS, "hardness");
    const POSITION: usize = param_index!(BARS_AND_BELLS, "position");
    const RING: usize = param_index!(BARS_AND_BELLS, "ring");
    const DAMP: usize = param_index!(BARS_AND_BELLS, "damp");
    const RESONATOR: usize = param_index!(BARS_AND_BELLS, "resonator");
    const BEATS: usize = param_index!(BARS_AND_BELLS, "beats");
    const LET_RING: usize = param_index!(BARS_AND_BELLS, "let_ring");

    /// A solid at rest, with every parameter at its default.
    fn new(config: &ModuleConfig) -> Self {
        let default = |i: usize| BARS_AND_BELLS.params[i].default;
        let smoothed = |i: usize| Smoothed::new(default(i), config.sample_rate, GLIDE);
        Self {
            solid: Solid::new(config.sample_rate),
            gate: EdgeDetector::new(),
            instrument: default(Self::INSTRUMENT),
            hardness: default(Self::HARDNESS),
            position: default(Self::POSITION),
            let_ring: default(Self::LET_RING),
            ring: smoothed(Self::RING),
            damp: smoothed(Self::DAMP),
            resonator: smoothed(Self::RESONATOR),
            beats: smoothed(Self::BEATS),
            hz: pitch::to_hz(0.0),
            rings: 0.0,
        }
    }

    /// The smoothed control at `index`, if it is one.
    fn smoothed(&mut self, index: usize) -> Option<&mut Smoothed> {
        match index {
            Self::RING => Some(&mut self.ring),
            Self::DAMP => Some(&mut self.damp),
            Self::RESONATOR => Some(&mut self.resonator),
            Self::BEATS => Some(&mut self.beats),
            _ => None,
        }
    }
}

/// `value` held in parameter `index`'s range, or its default when it is not a
/// finite number.
#[inline]
fn bounded(index: usize, value: f32) -> f32 {
    let spec = &BARS_AND_BELLS.params[index];
    if value.is_finite() {
        value.clamp(spec.min, spec.max)
    } else {
        spec.default
    }
}

impl Module for Bars {
    /// Takes the running state of another instance (ADR-0022).
    fn copy_state_from(&mut self, other: &dyn Module) -> bool {
        loom_core::copy_state(self, other)
    }

    fn process(&mut self, _ctx: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        const INDICES: [usize; 8] = [
            Bars::INSTRUMENT,
            Bars::HARDNESS,
            Bars::POSITION,
            Bars::RING,
            Bars::DAMP,
            Bars::RESONATOR,
            Bars::BEATS,
            Bars::LET_RING,
        ];
        let params = INDICES.map(|index| io.param(index));
        let ([pitch_in, gate, velocity], [out]) = io.split::<3, 1>();
        let mut rings = 1.0;
        for i in 0..out.len() {
            let own = [
                self.instrument,
                self.hardness,
                self.position,
                self.ring.tick(),
                self.damp.tick(),
                self.resonator.tick(),
                self.beats.tick(),
                self.let_ring,
            ];
            let [instrument, hardness, place, ring, damp, resonator, beats, let_ring] =
                core::array::from_fn(|k| bounded(INDICES[k], params[k].at_or(i, own[k])));
            let strike = self.gate.rising(gate[i]).then(|| {
                let hz = pitch::to_hz(pitch_in[i]);
                // A pitch that is no number keeps the last note.
                if hz.is_finite() {
                    self.hz = hz.clamp(LOWEST_HZ, HIGHEST_HZ);
                }
                let speed = velocity[i];
                if speed.is_finite() { speed.clamp(0.0, 1.0) } else { 0.0 }
            });
            let settings = Settings {
                instrument: instrument_of(instrument),
                hz: self.hz,
                hardness,
                place,
                ring,
                damp,
                resonator,
                beats,
            };
            let free = let_ring >= 0.5 || self.gate.is_high();
            out[i] = self.solid.tick(&settings, strike, free);
            rings = ring;
        }
        // At rest the face tells of the instrument that the next strike plays.
        let instrument = if self.solid.swing() < STILL {
            instrument_of(self.instrument)
        } else {
            self.solid.instrument()
        };
        self.rings = instrument.rings_for(self.hz) * rings;
    }

    fn set_param(&mut self, index: usize, value: f32) {
        let value = bounded(index, value);
        match index {
            Self::INSTRUMENT => self.instrument = value,
            Self::HARDNESS => self.hardness = value,
            Self::POSITION => self.position = value,
            Self::LET_RING => self.let_ring = value,
            _ => {
                if let Some(smoothed) = self.smoothed(index) {
                    smoothed.set_target(value);
                }
            }
        }
    }

    /// Ring, Damp, Resonator, and Beats report their glide.
    fn param_glide(&self, index: usize) -> Option<f32> {
        match index {
            Self::RING => self.ring.gliding(),
            Self::DAMP => self.damp.gliding(),
            Self::RESONATOR => self.resonator.gliding(),
            Self::BEATS => self.beats.gliding(),
            _ => None,
        }
    }

    /// How far it swings, and how long it rings.
    fn displays(&self, values: &mut [f32]) {
        if let [swing, rings] = values {
            *swing = (2.0 * self.solid.swing()).min(1.0);
            *rings = self.rings;
        }
    }

    /// At rest, with every control at its target (live patching spec, rule 7).
    fn reset(&mut self) {
        self.solid.reset();
        self.gate.reset();
        for index in [Self::RING, Self::DAMP, Self::RESONATOR, Self::BEATS] {
            if let Some(smoothed) = self.smoothed(index) {
                let target = smoothed.target();
                smoothed.reset(target);
            }
        }
    }
}

#[cfg(test)]
mod tests;
