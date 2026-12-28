//! Phase Warp and Phase Mirror (MT-PHASE-05): bend a phase inside its cycle
//! (docs/design/p2-modules.md, Phase warp and Phase mirror).

use super::cycle::{CycleStart, FIRED, fired_light, trigger_port};
use kudelma_core::{
    Channels, Curve, CurvePoint, CurveSpec, CurveWidget, DataDefault, DataKind, DataSlotSpec, DisplayKind,
    DisplayRange, DisplaySpec, FaceDraw, FaceKind, FaceSpec, Handle, Module, ModuleConfig, ModuleDescriptor,
    ModuleRole, Panel, PanelRead, ParamOptions, ParamSpec, PortDefault, PortIo, PortSpec, ProcessContext, SignalType,
    WaveCycle, WaveformDraw, Widget, data_index, display_index, input_index, param_index,
};
use kudelma_dsp::phase::{LAST, warp, wrap};
use kudelma_rt::Smoothed;

/// A phase input that follows the bar with no cable.
const fn phase_input(description: &'static str) -> PortSpec {
    PortSpec {
        name: "phase",
        label: "Phase",
        signal: SignalType::Phase,
        description,
        default: PortDefault::BarPhase,
        range: kudelma_core::PortRange::Signal,
        channels: Channels::Downmix,
    }
}

/// A phase output.
const fn phase_output(description: &'static str) -> PortSpec {
    PortSpec {
        name: "phase",
        label: "Phase",
        signal: SignalType::Phase,
        description,
        default: PortDefault::Value(0.0),
        range: kudelma_core::PortRange::Signal,
        channels: Channels::PerChannel,
    }
}

/// `core.phase.warp` (MT-PHASE-05): moves time inside the cycle along a drawn
/// curve, and keeps the cycle's length.
pub static WARP: ModuleDescriptor = ModuleDescriptor {
    id: "core.phase.warp",
    version: 1,
    name: "Phase Warp",
    category: "Phase",
    family: kudelma_core::Family::TimeAndRhythm,
    description: "Speeds a phase up and slows it down inside its cycle, along a curve you draw. The cycles still line up.",
    inputs: &[phase_input("The phase to bend. With no cable, it follows the bar.")],
    outputs: &[
        phase_output("The bent phase, from 0 to 1."),
        trigger_port("Fires at the start of each cycle of the input."),
    ],
    params: &[ParamSpec {
        name: "amount",
        label: "Amount",
        description: "How much of the curve plays. At 1 it plays as drawn, and at 0 the phase does not change. Below 0 the curve is turned half round, so a slow start becomes a fast one.",
        min: -1.0,
        max: 1.0,
        default: 1.0,
        unit: "",
        options: ParamOptions::DEFAULT,
    }
    .signed()
    .smooth(0.005)],
    role: ModuleRole::Dsp(|config| Box::new(PhaseWarp::new(config))),
    panel: Panel::new(15, 10, &[Widget::curve(0, 0, "curve", &DRAWN), Widget::knob(6, 7, "amount"), fired_light()])
        .spoken(spoken_line),
    displays: &[
        DisplaySpec {
            name: "phase_now",
            label: "Phase now",
            description: "Where the phase that comes in is in its cycle now, from 0 to 1: the line on the curve.",
            kind: DisplayKind::Level,
            range: DisplayRange::UNIT,
            text: None,
        },
        DisplaySpec {
            name: "output_now",
            label: "Output now",
            description: "The phase that goes out now, from 0 to 1: the ring on that line.",
            kind: DisplayKind::Level,
            range: DisplayRange::UNIT,
            text: None,
        },
        DisplaySpec {
            name: "amount_now",
            label: "Amount now",
            description: "How much of the curve plays now, from \u{2212}1 to 1: away from 1, the dashed line.",
            kind: DisplayKind::Level,
            range: DisplayRange {
                min: -1.0,
                ..DisplayRange::UNIT
            },
            text: None,
        },
        FIRED,
    ],
    data: &[DataSlotSpec {
        name: "curve",
        label: "Curve",
        description: "The phase that goes out, up, for the phase that comes in, across. Steep is fast, and flat is slow.",
        kind: DataKind::Curve(CurveSpec {
            wrap: false,
            odd: false,
            pins: Some([0.0, 1.0]),
            markers: &[],
        }),
        saved: true,
        default: DataDefault::Curve(&DEFAULT_CURVE),
        shown_when: None,
    }],
    roles: &[],
};

/// The curve of a new module: one line that starts slow, so the module is
/// heard to work at once.
static DEFAULT_CURVE: [CurvePoint; 2] = [
    CurvePoint {
        bend: -0.4,
        ..CurvePoint::new(0.0, 0.0)
    },
    CurvePoint::new(1.0, 1.0),
];

/// The curve widget of [`WARP`], coloured as its phase output.
static DRAWN: CurveWidget = CurveWidget::new(15, 7, "input", "output")
    .position("phase_now")
    .played("amount_now", |drawn, x, amount| share_of(drawn, x, amount))
    .signal_of("phase");

/// "Phase Warp. Amount 1.00. Input 0.25, output 0.16." The curve's own text
/// names its points.
fn spoken_line(read: &PanelRead<'_>) -> String {
    let [input, output] = [PhaseWarp::PHASE_NOW, PhaseWarp::OUTPUT_NOW].map(|index| read.displays[index]);
    let amount = read.params[PhaseWarp::AMOUNT];
    format!("Phase Warp. Amount {amount:.2}. Input {input:.2}, output {output:.2}.")
}

/// Where `phase` goes, for `amount` of `curve`.
fn warped(curve: &Curve, phase: f32, amount: f32) -> f32 {
    share_of(|x| curve.value_at(x), phase, amount)
}

/// `amount` as it plays: from -1 to 1, and 0 for one that is no number.
fn kept(amount: f32) -> f32 {
    if amount.is_nan() { 0.0 } else { amount.clamp(-1.0, 1.0) }
}

/// Where `phase` goes, for `amount` of the curve `drawn`: a mix of the phase as it is
/// and the curve, turned half round where the amount is below 0. A phase that
/// is not finite counts as 0, and so does an amount that is no number. Never
/// 1, which is the place 0. The picture draws the curve that plays with it too.
fn share_of(drawn: impl Fn(f32) -> f32, phase: f32, amount: f32) -> f32 {
    let x = if phase.is_finite() { wrap(phase) } else { 0.0 };
    let share = kept(amount);
    let drawn = if share < 0.0 { 1.0 - drawn(1.0 - x) } else { drawn(x) };
    // The two products give the phase at 0 and the curve at 1, bit for bit.
    let share = share.abs();
    (x * (1.0 - share) + drawn * share).clamp(0.0, LAST)
}

/// State for `core.phase.warp`: the glide of its amount, the trigger, and
/// what the picture and the spoken line show.
#[derive(Clone)]
struct PhaseWarp {
    amount: Smoothed,
    start: CycleStart,
    /// The last finite input and its output.
    now: [f32; 2],
    /// The amount that played last.
    amount_now: f32,
}

impl PhaseWarp {
    const PHASE_IN: usize = input_index!(WARP, "phase");
    const AMOUNT: usize = param_index!(WARP, "amount");
    const CURVE: usize = data_index!(WARP, "curve");
    const PHASE_NOW: usize = display_index!(WARP, "phase_now");
    const OUTPUT_NOW: usize = display_index!(WARP, "output_now");
    const AMOUNT_NOW: usize = display_index!(WARP, "amount_now");
    const FIRED: usize = display_index!(WARP, "fired");

    /// At the default setting.
    fn new(config: &ModuleConfig) -> Self {
        let amount = &WARP.params[Self::AMOUNT];
        Self {
            amount: Smoothed::new(amount.default, config.sample_rate, amount.options.smooth_seconds),
            start: CycleStart::default(),
            now: [0.0; 2],
            amount_now: amount.default,
        }
    }
}

impl Module for PhaseWarp {
    /// Takes the running state of another instance (ADR-0022).
    fn copy_state_from(&mut self, other: &dyn Module) -> bool {
        kudelma_core::copy_state(self, other)
    }

    fn process(&mut self, ctx: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        self.start.begin(ctx, io.uses_default(Self::PHASE_IN));
        let curve = io.curve(Self::CURVE);
        let amount = io.param(Self::AMOUNT);
        let ([phase], [out, trigger_out]) = io.split::<1, 2>();
        for (i, (out, trigger_out)) in out.iter_mut().zip(trigger_out).enumerate() {
            // Tick even when modulated, so removing the assignment continues
            // the glide from here.
            let amount = amount.at_or(i, self.amount.tick());
            *out = warped(curve, phase[i], amount);
            self.amount_now = kept(amount);
            // A drawn curve may fall or jump in the middle of the cycle. Only
            // the input says where the cycle starts.
            *trigger_out = self.start.tick(phase[i], wrap(phase[i]), wrap);
        }
        // The last finite phase of the block, so the picture shows the same
        // whatever the block's size.
        if let Some((&phase, &out)) = phase.iter().zip(&*out).rfind(|(phase, _)| phase.is_finite()) {
            self.now = [wrap(phase), out];
        }
    }

    fn displays(&self, values: &mut [f32]) {
        values[Self::PHASE_NOW] = self.now[0];
        values[Self::OUTPUT_NOW] = self.now[1];
        values[Self::AMOUNT_NOW] = self.amount_now;
        values[Self::FIRED] = self.start.shown();
    }

    fn set_param(&mut self, index: usize, value: f32) {
        if index == Self::AMOUNT {
            self.amount.set_target(value);
        }
    }

    fn param_glide(&self, index: usize) -> Option<f32> {
        if index == Self::AMOUNT {
            self.amount.gliding()
        } else {
            None
        }
    }

    fn reset(&mut self) {
        self.amount.reset(self.amount.target());
        self.amount_now = kept(self.amount.target());
        self.start.reset();
        self.now = [0.0; 2];
    }
}

/// `core.phase.mirror` (MT-PHASE-05, mirror): runs a phase up and back.
pub static MIRROR: ModuleDescriptor = ModuleDescriptor {
    id: "core.phase.mirror",
    version: 1,
    name: "Phase Mirror",
    category: "Phase",
    family: kudelma_core::Family::TimeAndRhythm,
    description: "Runs a phase to its end and back within one cycle. Turn sets where it turns back, and at 0% it only runs backward.",
    inputs: &[phase_input("The phase to mirror. With no cable, it follows the bar.")],
    outputs: &[
        phase_output("The phase, up from 0 to almost 1 and back down."),
        trigger_port("Fires at the start of each cycle of the input, where the way out begins."),
    ],
    params: &[ParamSpec {
        name: "turn",
        label: "Turn",
        description: "Where in the cycle the phase turns back. At 100% it only runs forward, and at 0% it only runs backward.",
        min: 0.0,
        max: 1.0,
        default: 0.5,
        unit: "",
        options: ParamOptions::DEFAULT,
    }
    .percent()
    .smooth(0.005)],
    role: ModuleRole::Dsp(|config| Box::new(PhaseMirror::new(config))),
    panel: Panel::new(11, 8, &[Widget::face(0, 0, 11, 5, &MIRROR_FACE), Widget::knob(4, 5, "turn"), fired_light()]),
    displays: &[
        DisplaySpec {
            name: "phase_now",
            label: "Phase now",
            description: "Where the phase that comes in is in its cycle now, from 0 to 1: the dot on the face.",
            kind: DisplayKind::Level,
            range: DisplayRange::UNIT,
            text: None,
        },
        DisplaySpec {
            name: "output_now",
            label: "Output now",
            description: "The phase that goes out now, from 0 to 1.",
            kind: DisplayKind::Level,
            range: DisplayRange::UNIT,
            text: None,
        },
        FIRED,
    ],
    data: &[],
    roles: &[],
};

/// Phase Mirror's face: the phase that goes out over the one that comes in,
/// Turn's handle on its peak, and a dot at the phase now (module-faces.md,
/// The Waveform face).
static MIRROR_FACE: FaceSpec = FaceSpec {
    kind: FaceKind::Waveform,
    handles: &[Handle::along("turn")],
    reads: &["phase_now", "output_now"],
    mode: None,
    draws: FaceDraw::Waveform(WaveformDraw {
        wave: WaveCycle::Params(|params, _, x| warp::turn(x, turn_at(params))),
        handle: |params, _| [turn_at(params), 1.0],
        start: |_| 0.0,
        range: [0.0, 1.0],
        phase: Some("phase_now"),
        out: Some("output_now"),
        notes: None,
        row: |_| false,
        words: None,
        words_left: false,
        under: None,
        note: None,
        place: None,
        said: &["turn"],
        copies: None,
        capture: None,
        stack: None,
    }),
};

/// Turn at `params`, or its default.
fn turn_at(params: &[f32]) -> f32 {
    let index = PhaseMirror::TURN;
    params.get(index).copied().unwrap_or(MIRROR.params[index].default)
}

/// State for `core.phase.mirror`: the knob's glide, and the trigger.
#[derive(Clone)]
struct PhaseMirror {
    turn: Smoothed,
    start: CycleStart,
    /// The last finite input and its output, for the face.
    now: [f32; 2],
}

impl PhaseMirror {
    const PHASE_IN: usize = input_index!(MIRROR, "phase");
    const TURN: usize = param_index!(MIRROR, "turn");

    /// At the default setting.
    fn new(config: &ModuleConfig) -> Self {
        let turn = &MIRROR.params[Self::TURN];
        Self {
            turn: Smoothed::new(turn.default, config.sample_rate, turn.options.smooth_seconds),
            start: CycleStart::default(),
            now: [0.0; 2],
        }
    }
}

impl Module for PhaseMirror {
    /// Takes the running state of another instance (ADR-0022).
    fn copy_state_from(&mut self, other: &dyn Module) -> bool {
        kudelma_core::copy_state(self, other)
    }

    fn process(&mut self, ctx: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        self.start.begin(ctx, io.uses_default(Self::PHASE_IN));
        let turn = io.param(Self::TURN);
        let ([phase], [out, trigger_out]) = io.split::<1, 2>();
        for (i, (out, trigger_out)) in out.iter_mut().zip(trigger_out).enumerate() {
            // Tick even when modulated, so removing the assignment continues
            // the glide from here.
            let turn = turn.at_or(i, self.turn.tick());
            *out = warp::turn(phase[i], turn);
            // The output comes back to where it began, so it never wraps.
            // The input's wrap is where the way out starts, at any Turn.
            *trigger_out = self.start.tick(phase[i], wrap(phase[i]), wrap);
        }
        // The last finite phase of the block, so the face shows the same
        // whatever the block's size.
        if let Some((&phase, &out)) = phase.iter().zip(&*out).rfind(|(phase, _)| phase.is_finite()) {
            self.now = [wrap(phase), out];
        }
    }

    fn displays(&self, values: &mut [f32]) {
        values[..2].copy_from_slice(&self.now);
        values[2] = self.start.shown();
    }

    fn set_param(&mut self, index: usize, value: f32) {
        if index == Self::TURN {
            self.turn.set_target(value);
        }
    }

    fn param_glide(&self, index: usize) -> Option<f32> {
        if index == Self::TURN { self.turn.gliding() } else { None }
    }

    fn reset(&mut self) {
        self.turn.reset(self.turn.target());
        self.start.reset();
        self.now = [0.0; 2];
    }
}

#[cfg(test)]
mod tests;
