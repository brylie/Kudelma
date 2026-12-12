//! Rhythm patterns as gates and triggers (FR-LIB-08). Spec:
//! `docs/design/p2-modules.md`. Background: `docs/learn/euclidean-rhythms.md`.

use loom_core::signal::{EdgeDetector, trigger};
use loom_core::{
    Channels, DisplayKind, DisplayRange, DisplaySpec, Module, ModuleDescriptor, ModuleRole, Panel, ParamOptions,
    ParamSpec, PortDefault, PortIo, PortSpec, ProcessContext, SignalType, Widget,
};
use loom_dsp::euclid::Pattern;

/// A gate input of Euclidean rhythm.
pub(crate) const fn gate_input(name: &'static str, label: &'static str, description: &'static str) -> PortSpec {
    PortSpec {
        name,
        label,
        signal: SignalType::Gate,
        description,
        default: PortDefault::Value(0.0),
        range: loom_core::PortRange::Signal,
        channels: Channels::Downmix,
    }
}

/// A gate output of a gate module.
pub(crate) const fn gate_output(name: &'static str, label: &'static str, description: &'static str) -> PortSpec {
    PortSpec {
        name,
        label,
        signal: SignalType::Gate,
        description,
        default: PortDefault::Value(0.0),
        range: loom_core::PortRange::Signal,
        channels: Channels::PerChannel,
    }
}

mod repeater;
mod shaper;
pub(crate) mod step_follower;

use step_follower::{StepFollower, StepFrame, StepSource};

pub use repeater::REPEATER;
pub use shaper::SHAPER;

/// `loom.gate.euclidean` (MT-GATE-02): spreads a number of hits as evenly as
/// possible over a number of steps, with rotation.
pub static EUCLID: ModuleDescriptor = ModuleDescriptor {
    id: "loom.gate.euclidean",
    version: 1,
    name: "Euclidean Rhythm",
    category: "Gate",
    family: loom_core::Family::TimeAndRhythm,
    description: "Spreads a number of hits as evenly as possible over a number of steps, driven by a phase or a clock. A cable in the phase input drives it in either mode.",
    inputs: &[
        PortSpec {
            name: "phase",
            label: "Phase",
            signal: SignalType::Phase,
            description: "One cycle plays the whole pattern. A cable here drives it in either mode. With no cable, Phase mode follows the bar and waits while the transport is stopped.",
            default: PortDefault::BarPhase,
            range: loom_core::PortRange::Signal,
            channels: Channels::Downmix,
        },
        gate_input(
            "clock",
            "Clock",
            "Each rising edge moves one step, in Clock mode while the phase input has no cable.",
        ),
        gate_input(
            "reset",
            "Reset",
            "A rising edge makes the next clock play the first step, in Clock mode while the phase input has no cable.",
        ),
    ],
    outputs: &[
        gate_output("trigger", "Trigger", "Fires once on entering each hit."),
        gate_output(
            "gate",
            "Gate",
            "Rises on each hit and falls after the length, or when the step ends.",
        ),
        gate_output("accent", "Accent", "Fires once on the pattern's first hit."),
    ],
    params: &[
        ParamSpec {
            name: "source",
            label: "Source",
            description: "Phase: the step comes from the phase. Clock: each clock moves one step, while the phase input has no cable.",
            min: 0.0,
            max: 1.0,
            default: 0.0,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .integer()
        .choices(&["Phase", "Clock"])
        .unplugged("phase", &["", "steps on each clock"], &["clock", "reset"]),
        ParamSpec {
            name: "steps",
            label: "Steps",
            description: "How many steps the pattern has.",
            min: 1.0,
            max: 32.0,
            default: 16.0,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .integer(),
        ParamSpec {
            name: "hits",
            label: "Hits",
            description: "How many of the steps are hits. Above the steps, every step is one.",
            min: 0.0,
            max: 32.0,
            default: 4.0,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .integer(),
        ParamSpec {
            name: "rotation",
            label: "Rotation",
            description: "How many steps later the pattern plays.",
            min: 0.0,
            max: 31.0,
            default: 0.0,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .integer(),
        ParamSpec {
            name: "length",
            label: "Length",
            description: "How much of each hit step the gate is high, read as the hit starts. At 100% hits next to each other join into one gate; lower it, or use Trigger, to start each hit again.",
            min: 0.01,
            max: 1.0,
            default: 1.0,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .percent(),
    ],
    role: ModuleRole::Dsp(|_| Box::new(Euclid::new())),
    panel: Panel::new(
        12,
        7 + crate::phase::RING_STEP_ROWS,
        &[
            Widget::face(0, 0, 12, crate::phase::RING_STEP_ROWS, &EUCLID_FACE),
            Widget::select(0, crate::phase::RING_STEP_ROWS, "source"),
            Widget::number(6, crate::phase::RING_STEP_ROWS, "steps").wide(6),
            Widget::number(0, crate::phase::RING_STEP_ROWS + 2, "hits").wide(6),
            Widget::number(6, crate::phase::RING_STEP_ROWS + 2, "rotation").wide(6),
            Widget::knob(4, crate::phase::RING_STEP_ROWS + 4, "length"),
        ],
    ),
    displays: &[DisplaySpec {
        name: "step",
        label: "Step",
        description: "The step it is on, counted from 1; 0 before the first.",
        kind: DisplayKind::Level,
        range: DisplayRange {
            min: 0.0,
            max: 32.0,
            unit: "",
            format: loom_core::DisplayFormat::Number { decimals: 0 },
        },
        text: None,
    }],
    data: &[],
    roles: &[],
};

/// Euclidean Rhythm's face: one ring of steps, hits filled, rests hollow,
/// and the step it is on, by its mode (G21; module-faces.md, Which phase
/// ring is which).
static EUCLID_FACE: loom_core::FaceSpec = loom_core::FaceSpec {
    reads: &["step"],
    mode: Some("source"),
    ..crate::phase::ring_face(
        &[],
        loom_core::RingForm::Euclid {
            input: "phase",
            source: "source",
            step: "step",
            pattern: euclid_pattern,
        },
    )
};

/// The pattern the face draws, from the module's own Euclidean function:
/// its steps, and a bit for each hit.
fn euclid_pattern(params: &[f32]) -> (u32, u32) {
    let at = |index: usize| params.get(index).copied().map_or(0, count);
    let steps = at(Euclid::STEPS).clamp(1, 32);
    let pattern = Pattern::new(steps, at(Euclid::HITS), at(Euclid::ROTATION));
    let hits = (0..steps)
        .filter(|&step| pattern.is_hit(step))
        .fold(0, |bits, step| bits | 1 << step);
    (steps, hits)
}

/// A whole-number parameter's value as a count.
fn count(value: f32) -> u32 {
    value.round().max(0.0) as u32
}

/// When the gate of the hit playing now falls, taken as the hit starts
/// (p2-modules.md, Euclidean rhythm, Length).
#[derive(Debug, Clone, Copy, PartialEq)]
enum Fall {
    /// It holds to the end of the step: a length that reads 100%, or a Clock mode hit
    /// with no measurement yet.
    AtStepEnd,
    /// It falls once the phase is this far from `entry`, both in steps.
    Phase {
        /// The phase times the steps, where the hit started.
        entry: f32,
        /// The steps the hit started with.
        steps: f32,
        /// The share of a step.
        length: f32,
    },
    /// It falls once this many frames have passed since the entering clock.
    /// It counts its own frames, so a clock that enters no step, after a
    /// change to Phase mode, does not restart it.
    Clock {
        /// Length times the time between the last two clocks, in frames.
        frames: f64,
        /// Frames since the hit started.
        elapsed: u64,
    },
}

/// State for `loom.gate.euclidean`.
#[derive(Clone)]
struct Euclid {
    source: bool,
    steps: u32,
    hits: u32,
    rotation: u32,
    /// The gate's share of a step, 0.01 to 1.
    length: f32,
    /// How the gate of the hit playing now falls.
    fall: Fall,
    /// Frames since the last rising edge on `clock`, or `None` before the
    /// first one since start.
    since_clock: Option<u64>,
    /// The frames between the last two clocks, or `None` before two clocks
    /// since start. A `reset` keeps it.
    clock_interval: Option<u64>,
    /// The steps, from the phase or the clock (shared with Quantise to Clock).
    follower: StepFollower,
    /// The gate's level, held for the whole step.
    gate: bool,
    clock: EdgeDetector,
    reset: EdgeDetector,
}

impl Euclid {
    const SOURCE: usize = EUCLID.param_index("source").unwrap();
    const STEPS: usize = EUCLID.param_index("steps").unwrap();
    const HITS: usize = EUCLID.param_index("hits").unwrap();
    const ROTATION: usize = EUCLID.param_index("rotation").unwrap();
    const LENGTH: usize = EUCLID.param_index("length").unwrap();
    const PHASE_IN: usize = EUCLID.input_index("phase").unwrap();

    /// A module with every parameter at its default, before its first step.
    fn new() -> Self {
        Self {
            source: false,
            steps: 16,
            hits: 4,
            rotation: 0,
            length: 1.0,
            fall: Fall::AtStepEnd,
            since_clock: None,
            clock_interval: None,
            follower: StepFollower::new(),
            gate: false,
            clock: EdgeDetector::new(),
            reset: EdgeDetector::new(),
        }
    }
}

impl Euclid {
    /// How a hit that starts on this frame falls, with `length` of a step.
    fn fall_for(&self, clocked: bool, phase: f32, steps: u32, length: f32) -> Fall {
        // Every value the knob reads as 100% holds the step, so the panel and
        // the help text agree with what plays.
        if loom_core::percent_points(length) >= 100.0 {
            Fall::AtStepEnd
        } else if clocked {
            self.clock_interval.map_or(Fall::AtStepEnd, |frames| Fall::Clock {
                frames: f64::from(length) * frames as f64,
                elapsed: 0,
            })
        } else {
            // The entry frame has a finite phase: a bad one enters no step.
            let steps = steps as f32;
            Fall::Phase {
                entry: loom_dsp::phase::wrap(phase) * steps,
                steps,
                length,
            }
        }
    }

    /// Whether the gate falls on this frame, inside its step. Called once
    /// for each frame after the hit's first while its gate is high.
    fn falls(&mut self, phase: f32) -> bool {
        match &mut self.fall {
            Fall::AtStepEnd => false,
            // A bad phase holds the step, and the gate with it.
            Fall::Phase { entry, steps, length } => {
                phase.is_finite() && (loom_dsp::phase::wrap(phase) * *steps - *entry).abs() >= *length
            }
            Fall::Clock { frames, elapsed } => {
                *elapsed = elapsed.saturating_add(1);
                *elapsed as f64 >= *frames
            }
        }
    }
}

impl Module for Euclid {
    /// Takes the running state of another instance (ADR-0022).
    fn copy_state_from(&mut self, other: &dyn Module) -> bool {
        loom_core::copy_state(self, other)
    }

    fn process(&mut self, ctx: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        let transport = ctx.transport();
        let source = io.param(Self::SOURCE);
        let steps = io.param(Self::STEPS);
        let hits = io.param(Self::HITS);
        let rotation = io.param(Self::ROTATION);
        let length = io.param(Self::LENGTH);
        // A cable in `phase` drives the module in either mode (ADR-0066). A
        // voice past a narrower cable counts as unplugged. Plugging and
        // pulling follow the rules for changing the source.
        let cabled = !io.uses_default(Self::PHASE_IN);
        let ([phase, clock, reset], [trigger_out, gate_out, accent_out]) = io.split::<3, 3>();
        for i in 0..phase.len() {
            let clocked = !cabled && source.map_or(i, self.source, |v| v >= 0.5);
            let steps = steps.map_or(i, self.steps, count).clamp(1, 32);
            // The detectors see every frame, so a change of source is no event.
            let clock_rose = self.clock.rising(clock[i]);
            let reset_rose = self.reset.rising(reset[i]);
            // Every clock is measured, in every mode, and a reset keeps the
            // measurement, so a reset on each bar does not lose it.
            if clock_rose {
                // `since` counts the frames after the last clock, so the
                // time from clock to clock is one more.
                if let Some(since) = self.since_clock {
                    self.clock_interval = Some(since.saturating_add(1));
                }
                self.since_clock = Some(0);
            } else if let Some(since) = self.since_clock.as_mut() {
                *since = since.saturating_add(1);
            }
            let step_source = if clocked {
                StepSource::Clock {
                    clock: clock_rose,
                    reset: reset_rose,
                }
            } else {
                StepSource::Phase { follows_bar: !cabled }
            };
            let StepFrame::Running { enter, silent, cleared } =
                self.follower.frame(phase[i], steps, step_source, transport, i)
            else {
                self.gate = false;
                trigger_out[i] = 0.0;
                gate_out[i] = 0.0;
                accent_out[i] = 0.0;
                continue;
            };
            if cleared {
                self.gate = false;
            }

            let (mut fired, mut accent) = (false, false);
            if let Some(step) = enter {
                let pattern = Pattern::new(
                    steps,
                    hits.map_or(i, self.hits, count),
                    rotation.map_or(i, self.rotation, count),
                );
                // The pattern is read only here, and the gate holds the result,
                // so a knob changes the next step and not this one.
                self.gate = pattern.is_hit(step) && !silent;
                fired = self.gate;
                accent = pattern.is_first_hit(step) && !silent;
                if self.gate {
                    let length = length.map_or(i, self.length, |v| v).clamp(0.01, 1.0);
                    self.fall = self.fall_for(clocked, phase[i], steps, length);
                }
            } else if self.gate && self.falls(phase[i]) {
                self.gate = false;
            }
            trigger_out[i] = trigger(fired);
            gate_out[i] = trigger(self.gate);
            accent_out[i] = trigger(accent);
        }
    }

    /// The step it is on, counted from 1, or 0 before the first: the face
    /// shows it in Clock mode, where no port carries it (module-faces.md,
    /// Which phase ring is which).
    fn displays(&self, values: &mut [f32]) {
        values[0] = self.follower.step().map_or(0.0, |step| (step + 1) as f32);
    }

    fn set_param(&mut self, index: usize, value: f32) {
        match index {
            Self::SOURCE => self.source = value >= 0.5,
            Self::STEPS => self.steps = count(value),
            Self::HITS => self.hits = count(value),
            Self::ROTATION => self.rotation = count(value),
            Self::LENGTH => self.length = value,
            _ => {}
        }
    }

    /// Back to before the first step.
    fn reset(&mut self) {
        self.follower.reset();
        self.gate = false;
        self.fall = Fall::AtStepEnd;
        self.since_clock = None;
        self.clock_interval = None;
        self.clock.reset();
        self.reset.reset();
    }
}

/// The modules of this set, in the order the registry lists them
/// ([`crate::MODULE_SETS`]). A new module of the set goes here, and
/// nowhere else in the crate's lists. One per line, so two new modules
/// merge (CONTRIBUTING.md, Lists Git can merge).
#[rustfmt::skip]
pub(crate) static MODULES: &[&loom_core::ModuleDescriptor] = &[
    &EUCLID,
    &SHAPER,
    &REPEATER,
];

#[cfg(test)]
mod tests;
