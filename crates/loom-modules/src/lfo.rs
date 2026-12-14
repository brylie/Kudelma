//! The LFO (MT-MOD-01, FR-LIB-01).
//!
//! Spec: `docs/design/p1-modules.md`, LFO, and `docs/design/wavetables.md`,
//! The LFO's Wavetable shape.
//!
//! [`LFO_WAVETABLE`] is the LFO with that shape, a `table` slot, and a
//! `position` knob. It is one of the test modules until each audio file can
//! state its rights (module-data.md, Status), as `loom.osc.wavetable` is.
//! Both run the one `Lfo`.

use loom_core::signal::{EdgeDetector, pitch};
use loom_core::{
    BufferSpec, Channels, DataDefault, DataKind, DataSlotSpec, Module, ModuleConfig, ModuleDescriptor, ModuleRole,
    Panel, ParamOptions, ParamSpec, PortDefault, PortIo, PortSpec, ProcessContext, SignalType, Widget, data_index,
    input_index, param_index,
};
use loom_core::{FillsRole, roles};
use loom_dsp::oscillator::SlowWave;
use loom_dsp::phase::Phasor;
use loom_dsp::wavetable::reader::Reader;
use loom_rt::Smoothed;

/// `loom.mod.lfo`: a slow periodic signal, free-running or locked to the
/// transport.
pub static LFO: ModuleDescriptor = ModuleDescriptor {
    id: "loom.mod.lfo",
    version: 1,
    name: "LFO",
    category: "Modulation source",
    family: loom_core::Family::Modulation,
    description: "A slow wave. Free mode runs at a rate in Hz, synced mode follows the bar phase, and a cable in the phase input drives it in either mode.",
    inputs: INPUTS,
    outputs: OUTPUTS,
    params: &[
        SYNC_PARAM,
        RATE_PARAM,
        CYCLES_PARAM,
        SHAPE_PARAM,
        AMOUNT_PARAM,
        OFFSET_PARAM,
    ],
    role: ModuleRole::Dsp(|config| Box::new(Lfo::new(config, false))),
    panel: Panel::new(15, 10, WIDGETS),
    displays: &[],
    data: &[],
    roles: &[FillsRole::of(&roles::MODULATOR)],
};

/// The inputs of both LFOs.
const INPUTS: &[PortSpec] = &[
    PortSpec {
        name: "phase",
        label: "Phase",
        signal: SignalType::Phase,
        description: "The phase to follow. A cable here drives the LFO in either mode. With no cable, synced mode follows the bar phase. \
                      For a different phase per voice, take a free LFO's Phase through Phase Shift, with \
                      Voice Spread on its Offset.",
        default: PortDefault::BarPhase,
        range: loom_core::PortRange::Signal,
        channels: Channels::Downmix,
    },
    PortSpec {
        name: "reset",
        label: "Reset",
        signal: SignalType::Gate,
        description: "A rising gate restarts the wave from phase 0. It acts only in Free mode, with no cable on Phase.",
        default: PortDefault::Value(0.0),
        range: loom_core::PortRange::Signal,
        channels: Channels::Downmix,
    },
];

/// The outputs of both LFOs.
const OUTPUTS: &[PortSpec] = &[
    PortSpec {
        name: "out",
        label: "Out",
        signal: SignalType::Modulation,
        description: "The wave, from -1 to 1.",
        default: PortDefault::Value(0.0),
        range: loom_core::PortRange::Signal,
        channels: Channels::PerChannel,
    },
    PortSpec {
        name: "out90",
        label: "Out +90°",
        signal: SignalType::Modulation,
        description: "The same wave a quarter cycle ahead. With Out on an XY scope, a sine draws a circle.",
        default: PortDefault::Value(0.0),
        range: loom_core::PortRange::Signal,
        channels: Channels::PerChannel,
    },
    PortSpec {
        name: "out180",
        label: "Out +180°",
        signal: SignalType::Modulation,
        description: "The same wave half a cycle ahead. For the sine, the triangle, and the square it is Out inverted.",
        default: PortDefault::Value(0.0),
        range: loom_core::PortRange::Signal,
        channels: Channels::PerChannel,
    },
    PortSpec {
        name: "out270",
        label: "Out +270°",
        signal: SignalType::Modulation,
        description: "The same wave three quarters of a cycle ahead. With Out, Out +90°, and Out +180° it gives four evenly spaced \
                      copies, for a four-voice chorus.",
        default: PortDefault::Value(0.0),
        range: loom_core::PortRange::Signal,
        channels: Channels::PerChannel,
    },
    PortSpec {
        name: "phase",
        label: "Phase",
        signal: SignalType::Phase,
        description: "The phase, from 0 to 1, that the wave is using.",
        default: PortDefault::Value(0.0),
        range: loom_core::PortRange::Signal,
        channels: Channels::PerChannel,
    },
];

/// `sync`: Free or Synced.
const SYNC_PARAM: ParamSpec = ParamSpec {
    name: "sync",
    label: "Sync",
    description: "Free: run at the rate while the phase input has no cable. Synced: follow the phase input.",
    min: 0.0,
    max: 1.0,
    default: 0.0,
    unit: "",
    options: ParamOptions::DEFAULT,
}
.integer()
.choices(&["Free", "Synced"])
.unplugged("phase", &["runs at its own rate", ""], &["rate"]);

/// `rate`: the rate in free mode.
const RATE_PARAM: ParamSpec = ParamSpec {
    name: "rate",
    label: "Rate",
    description: "How many waves per second in free mode, while the phase input has no cable. An assignment on it speeds the wave up and slows it down.",
    min: 0.01,
    max: 50.0,
    default: 1.0,
    unit: "Hz",
    options: ParamOptions::DEFAULT,
}
.logarithmic()
.smooth(0.005)
.shown_when("sync", &[0]);

/// `cycles`: waves per cycle of the phase input.
const CYCLES_PARAM: ParamSpec = ParamSpec {
    name: "cycles",
    label: "Cycles",
    description: "How many waves fit in one cycle of the phase input, in synced mode or with a cable in it.",
    min: 1.0,
    max: 16.0,
    default: 1.0,
    unit: "",
    options: ParamOptions::DEFAULT,
}
.integer()
.shown_when("sync", &[1]);

/// `shape`: the wave, of five.
const SHAPE_PARAM: ParamSpec = ParamSpec {
    name: "shape",
    label: "Shape",
    description: "The wave: sine, triangle, ramp up, ramp down, or square.",
    min: 0.0,
    max: 4.0,
    default: 0.0,
    unit: "",
    options: ParamOptions::DEFAULT,
}
.integer()
.choices(&["Sine", "Triangle", "Ramp up", "Ramp down", "Square"]);

/// `amount`: how much of the wave the outputs give.
const AMOUNT_PARAM: ParamSpec = ParamSpec {
    name: "amount",
    label: "Amount",
    description: "How much of the wave the four wave outputs give. Below 0 turns it upside down; 0 leaves a flat line at Offset.",
    min: -1.0,
    max: 1.0,
    default: 1.0,
    unit: "",
    options: ParamOptions::DEFAULT,
}
.smooth(0.005);

/// `offset`: added after Amount.
const OFFSET_PARAM: ParamSpec = ParamSpec {
    name: "offset",
    label: "Offset",
    description: "Added to the four wave outputs after Amount. Amount 0.5 and Offset 0.5 give a wave from 0 to 1. Nothing is clipped.",
    min: -1.0,
    max: 1.0,
    default: 0.0,
    unit: "",
    options: ParamOptions::DEFAULT,
}
.smooth(0.005);

/// `shape` with the sixth choice, Wavetable.
const SHAPE_WAVETABLE_PARAM: ParamSpec = ParamSpec {
    description: "The wave: sine, triangle, ramp up, ramp down, square, or the table, read at Position.",
    max: 5.0,
    ..SHAPE_PARAM
}
.choices(&["Sine", "Triangle", "Ramp up", "Ramp down", "Square", "Wavetable"]);

/// The shape of the LFO that reads its table.
const WAVETABLE_SHAPE: u32 = 5;

/// `position`: which frame of the table plays, on the Wavetable shape only.
const POSITION_PARAM: ParamSpec = ParamSpec {
    name: "position",
    label: "Position",
    description: "Which frame of the table plays: 0 is the first, 1 the last, and between them two neighbours are mixed.",
    min: 0.0,
    max: 1.0,
    default: 0.0,
    unit: "",
    options: ParamOptions::DEFAULT,
}
.smooth(0.005)
.shown_when("shape", &[WAVETABLE_SHAPE]);

/// The LFO with the Wavetable shape (wavetables.md, The LFO's Wavetable
/// shape): `loom.mod.lfo` with one more shape, a `position` knob, and a
/// `table` slot, all after the LFO's own, so the indices they share agree.
/// A test module until each audio file can state its rights.
pub static LFO_WAVETABLE: ModuleDescriptor = ModuleDescriptor {
    id: "test.lfo.wavetable",
    name: "Test Wavetable LFO",
    description: "A slow wave. Free mode runs at a rate in Hz, synced mode follows the bar phase, and a cable in the phase input drives it in either mode. \
                  The Wavetable shape reads a table, with Position choosing the frame.",
    params: &[
        SYNC_PARAM,
        RATE_PARAM,
        CYCLES_PARAM,
        SHAPE_WAVETABLE_PARAM,
        AMOUNT_PARAM,
        OFFSET_PARAM,
        POSITION_PARAM,
    ],
    role: ModuleRole::Dsp(|config| Box::new(Lfo::new(config, true))),
    panel: Panel::new(15, 10, WAVETABLE_WIDGETS),
    data: &[DataSlotSpec {
        name: "table",
        label: "Table",
        description: "The wavetable the Wavetable shape reads. With nothing loaded, it is the built-in table Basic.",
        kind: DataKind::Buffer(BufferSpec {
            channels: 1,
            max_seconds: 1.0,
            frame_length: Some(loom_core::WAVETABLE_FRAME),
            wavetable: true,
        }),
        saved: true,
        default: DataDefault::Builtin(loom_core::Builtin::Basic),
        shown_when: None,
    }
    .shown_when("shape", &[WAVETABLE_SHAPE])],
    ..LFO
};

/// The panel of `test.lfo.wavetable`: the LFO's, with row 7 spaced to fit
/// Position beside Offset. Position shows on the Wavetable shape only, and
/// the Wave preview on the other shapes, as it cannot draw the table: the
/// frames view (#288) takes its place there. Where Position goes on the
/// LFO's own panel waits for the module designer.
const WAVETABLE_WIDGETS: &[Widget] = &[
    Widget::shape(0, 0, 15, "out", "Wave", |params, x, _| lfo_preview(params, x)).shown_when("shape", &[0, 1, 2, 3, 4]),
    Widget::select(1, 5, "sync"),
    Widget::select(8, 5, "shape"),
    Widget::knob(0, 7, "amount"),
    // One of these shows, by the sync mode (ADR-0030).
    Widget::knob(4, 7, "rate"),
    Widget::number(3, 7, "cycles"),
    Widget::knob(8, 7, "offset"),
    Widget::knob(12, 7, "position"),
];

/// The panel of `loom.mod.lfo`.
const WIDGETS: &[Widget] = &[
    Widget::shape(0, 0, 15, "out", "Wave", |params, x, _| lfo_preview(params, x)),
    Widget::select(1, 5, "sync"),
    Widget::select(8, 5, "shape"),
    Widget::knob(1, 7, "amount"),
    // One of these shows, by the sync mode (ADR-0030).
    Widget::knob(6, 7, "rate"),
    Widget::number(5, 7, "cycles"),
    Widget::knob(11, 7, "offset"),
];

/// One cycle of the wave the outputs give, with Amount and Offset, for the
/// read-only tile preview. The box holds −1 to 1, so a part past ±1 is drawn
/// at its edge.
fn lfo_preview(params: &[f32], x: f32) -> f32 {
    let at = |index: usize| params.get(index).copied().unwrap_or(LFO.params[index].default);
    let shape = at(Lfo::SHAPE).round() as u8;
    let wave = Lfo::wave(shape, f64::from(loom_dsp::phase::wrap(x)));
    ((at(Lfo::AMOUNT) * wave + at(Lfo::OFFSET) + 1.0) * 0.5).clamp(0.0, 1.0)
}

#[cfg(test)]
mod preview_tests;

#[derive(Clone)]
struct Lfo {
    sample_rate: f64,
    synced: bool,
    cycles: f64,
    shape: u8,
    /// The rate in pitch units, so a glide spends equal time per octave, as the
    /// engine's does when the rate is modulated (modulation spec, rule 7).
    rate: Smoothed,
    /// The knob's exact rate. A settled LFO runs at this, not at a value that
    /// went through pitch and back, so depth 0 adds nothing (rule 9).
    rate_hz: f32,
    /// How much of the wave the four wave outputs give.
    amount: Smoothed,
    /// Added to the four wave outputs after `amount`.
    offset: Smoothed,
    /// The free-running phase. While the LFO follows a phase, it holds the
    /// last phase used, so free running goes on from there (ADR-0066).
    phasor: Phasor,
    /// Rising edges on `reset`, read on every frame in every mode, so a
    /// gate held across a switch to Free mode does not restart the wave.
    reset: EdgeDetector,
    /// The highest shape: 5 with the Wavetable shape, else 4. A modulated
    /// shape above it plays it.
    top_shape: u8,
    /// One reader of the table for each wave output, each with its own
    /// level pick and ramp (wavetables.md, rule 14).
    readers: [Reader; 4],
    /// The base position, smoothed over 5 ms.
    position: Smoothed,
    /// Whether the last frame read the table. The readers start again on the
    /// frame the shape becomes Wavetable.
    reading: bool,
}

impl Lfo {
    const SYNC: usize = param_index!(LFO, "sync");
    const RATE: usize = param_index!(LFO, "rate");
    const CYCLES: usize = param_index!(LFO, "cycles");
    const SHAPE: usize = param_index!(LFO, "shape");
    const AMOUNT: usize = param_index!(LFO, "amount");
    const OFFSET: usize = param_index!(LFO, "offset");
    const PHASE_IN: usize = input_index!(LFO, "phase");
    const POSITION: usize = param_index!(LFO_WAVETABLE, "position");
    const TABLE: usize = data_index!(LFO_WAVETABLE, "table");
    /// Where each output reads the wave, ahead of the phase: `out`, `out90`,
    /// `out180`, and `out270`.
    const OFFSETS: [f64; 4] = [0.0, 0.25, 0.5, 0.75];

    /// An LFO, with the Wavetable shape when `wavetable` is true.
    fn new(config: &ModuleConfig, wavetable: bool) -> Self {
        let rate = &LFO.params[Self::RATE];
        let position = &LFO_WAVETABLE.params[Self::POSITION];
        Self {
            sample_rate: f64::from(config.sample_rate),
            synced: false,
            cycles: 1.0,
            shape: 0,
            rate: Smoothed::new(
                pitch::from_hz(rate.default),
                config.sample_rate,
                rate.options.smooth_seconds,
            ),
            rate_hz: rate.default,
            amount: Self::smoothed(Self::AMOUNT, config),
            offset: Self::smoothed(Self::OFFSET, config),
            phasor: Phasor::new(),
            reset: EdgeDetector::new(),
            top_shape: if wavetable { WAVETABLE_SHAPE as u8 } else { 4 },
            readers: std::array::from_fn(|_| Reader::new(config.sample_rate)),
            position: Smoothed::new(position.default, config.sample_rate, position.options.smooth_seconds),
            reading: false,
        }
    }

    /// A smoother for the level parameter at `index`, at its default.
    fn smoothed(index: usize, config: &ModuleConfig) -> Smoothed {
        let spec = &LFO.params[index];
        Smoothed::new(spec.default, config.sample_rate, spec.options.smooth_seconds)
    }

    /// The wave at phase `p` in `[0, 1)`.
    #[inline]
    fn wave(shape: u8, p: f64) -> f32 {
        let wave = match shape {
            0 => SlowWave::Sine,
            1 => SlowWave::Triangle,
            2 => SlowWave::RampUp,
            3 => SlowWave::RampDown,
            _ => SlowWave::Square,
        };
        wave.value(p)
    }
}

impl Module for Lfo {
    /// Takes the running state of another instance (ADR-0022).
    fn copy_state_from(&mut self, other: &dyn Module) -> bool {
        loom_core::copy_state(self, other)
    }

    fn process(&mut self, _ctx: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        let (sync_mod, rate_mod, cycles_mod, shape_mod) = (
            io.param(Self::SYNC),
            io.param(Self::RATE),
            io.param(Self::CYCLES),
            io.param(Self::SHAPE),
        );
        let (amount_mod, offset_mod) = (io.param(Self::AMOUNT), io.param(Self::OFFSET));
        // A cable in `phase` drives the LFO in either mode (ADR-0066). A
        // voice past a narrower cable counts as unplugged.
        let cabled = !io.uses_default(Self::PHASE_IN);
        let wavetable = self.top_shape == WAVETABLE_SHAPE as u8;
        let position_mod = wavetable.then(|| io.param(Self::POSITION));
        let table = if wavetable { io.wavetable(Self::TABLE) } else { None };
        let ([phase_in, reset_in], [out, out90, out180, out270, phase_out]) = io.split::<2, 5>();
        for i in 0..out.len() {
            let reset = self.reset.rising(reset_in[i]);
            // Modulated values count for this frame only, so removing an
            // assignment returns to the base value in the field.
            let synced = sync_mod.map_or(i, self.synced, |v| v >= 0.5);
            let cycles = cycles_mod.map_or(i, self.cycles, |v| f64::from(v.round().max(1.0)));
            let shape = shape_mod
                .map_or(i, self.shape, |v| v.round().max(0.0) as u8)
                .min(self.top_shape);
            let gliding = self.rate.tick();
            let base = if self.rate.current() == self.rate.target() {
                self.rate_hz
            } else {
                pitch::to_hz(gliding)
            };
            let rate = f64::from(rate_mod.at_or(i, base));
            let amount = amount_mod.at_or(i, self.amount.tick());
            let offset = offset_mod.at_or(i, self.offset.tick());
            let p = if synced || cabled {
                // `cycles` waves per input cycle. A whole number keeps the
                // wave continuous where the input wraps.
                let x = f64::from(phase_in[i]) * cycles;
                let p = if x.is_finite() { x - x.floor() } else { 0.0 };
                // Free running goes on from the last phase used, with no jump.
                self.phasor.set(p);
                self.phasor.phase()
            } else {
                // The wave starts at phase 0, then the phase moves on. A
                // reset starts it at 0 again, on its own frame.
                if reset {
                    self.phasor.reset();
                }
                let p = self.phasor.phase();
                self.phasor.advance(rate / self.sample_rate);
                p
            };
            // The position glides on every shape, so it is where it would be
            // when the shape becomes Wavetable.
            let base = self.position.tick();
            let reads = shape == WAVETABLE_SHAPE as u8;
            if reads && !self.reading {
                // Off the Wavetable shape the readers rest. They start again
                // with no ramp and a first step of 0 (wavetables.md, rules
                // 11 and 14).
                self.readers.iter_mut().for_each(Reader::reset);
            }
            self.reading = reads;
            let waves: [f32; 4] = if reads {
                let position = position_mod.as_ref().map_or(base, |m| m.at_or(i, base));
                let mut at = 0;
                Self::OFFSETS.map(|quarter| {
                    let ahead = p + quarter;
                    let reader = &mut self.readers[at];
                    at += 1;
                    // A slot whose levels are not built yet plays nothing.
                    table.as_ref().map_or(0.0, |table| {
                        reader.tick(table, (ahead - ahead.floor()) as f32, position)
                    })
                })
            } else {
                Self::OFFSETS.map(|quarter| {
                    let ahead = p + quarter;
                    Self::wave(shape, ahead - ahead.floor())
                })
            };
            // Nothing is clamped: a cable carries any value (ADR-0007).
            let [at0, at90, at180, at270] = waves.map(|wave| amount * wave + offset);
            (out[i], out90[i], out180[i], out270[i]) = (at0, at90, at180, at270);
            phase_out[i] = p as f32;
        }
    }

    fn set_param(&mut self, index: usize, value: f32) {
        match index {
            Self::SYNC => self.synced = value >= 0.5,
            Self::RATE => {
                self.rate.set_target(pitch::from_hz(value));
                self.rate_hz = value;
            }
            Self::CYCLES => self.cycles = f64::from(value.round().max(1.0)),
            Self::SHAPE => self.shape = value as u8,
            Self::AMOUNT => self.amount.set_target(value),
            Self::OFFSET => self.offset.set_target(value),
            Self::POSITION => self.position.set_target(value),
            _ => {}
        }
    }

    fn param_glide(&self, index: usize) -> Option<f32> {
        // The rate glides in pitch. The engine glides in the knob's position,
        // which is also logarithmic, so the paths match.
        match index {
            Self::RATE => self.rate.gliding().map(pitch::to_hz),
            Self::AMOUNT => self.amount.gliding(),
            Self::OFFSET => self.offset.gliding(),
            Self::POSITION => self.position.gliding(),
            _ => None,
        }
    }

    fn reset(&mut self) {
        self.phasor.reset();
        self.reset.reset();
        let target = self.rate.target();
        self.rate.reset(target);
        self.amount.reset(self.amount.target());
        self.offset.reset(self.offset.target());
        self.position.reset(self.position.target());
        self.readers.iter_mut().for_each(Reader::reset);
        self.reading = false;
    }
}

/// The modules of this set, in the order the registry lists them
/// ([`crate::MODULE_SETS`]). A new module of the set goes here, and
/// nowhere else in the crate's lists. One per line, so two new modules
/// merge (CONTRIBUTING.md, Lists Git can merge).
#[rustfmt::skip]
pub(crate) static MODULES: &[&loom_core::ModuleDescriptor] = &[
    &LFO,
];

#[cfg(test)]
mod tests;
#[cfg(test)]
mod wavetable_tests;
