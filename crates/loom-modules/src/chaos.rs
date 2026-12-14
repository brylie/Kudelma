//! Chaotic systems as modulation sources: a point on a strange attractor
//! (docs/design/living-systems.md). The algorithms are in
//! `loom_dsp::systems`; these modules add ports, parameters, and guards.

use loom_core::signal::{EdgeDetector, trigger};
use loom_core::{
    Channels, DisplayKind, DisplayRange, DisplaySpec, Module, ModuleConfig, ModuleDescriptor, ModuleRole, Panel,
    ParamOptions, ParamSpec, PortDefault, PortIo, PortRange, PortSpec, ProcessContext, SignalType, TriggerFlag, Widget,
    input_index, param_index,
};
use loom_dsp::phase::Phasor;
use loom_dsp::systems::attractor::{Attractor as Systems, LORENZ_STEP, Point};

/// Lorenz steps per cycle of the phase: 128 steps of 1/128 is one unit of
/// Lorenz's time, about one turn round a lobe.
const LORENZ_STEPS_PER_CYCLE: f64 = 1.0 / LORENZ_STEP;

/// How many cycles of the phase the scope shows: about 16 turns round
/// Lorenz's lobes, or 16 of Hénon's steps, enough for the shape to build
/// up (living-systems.md, Attractor, rule 5).
const TRAIL_CYCLES: u16 = 16;

/// The System choice for Hénon's map.
const HENON: u32 = 1;

/// A coordinate port of Attractor's.
const fn coordinate(name: &'static str, label: &'static str, description: &'static str) -> PortSpec {
    PortSpec {
        name,
        label,
        signal: SignalType::Modulation,
        description,
        default: PortDefault::Value(0.0),
        range: PortRange::Span(-1.0, 1.0),
        channels: Channels::PerChannel,
    }
}

/// `loom.pattern.attractor` (MT-MOD-06): a point that moves on a strange
/// attractor, Lorenz's or Hénon's. It never repeats and never leaves the
/// shape.
pub static ATTRACTOR: ModuleDescriptor = ModuleDescriptor {
    id: "loom.pattern.attractor",
    version: 1,
    name: "Attractor",
    category: "Pattern",
    family: loom_core::Family::Modulation,
    description: "A point that moves on a strange attractor, Lorenz's or Hénon's, and never repeats or leaves the \
                  shape. Chaos moves it from still, through cycles, into chaos.",
    inputs: &[
        PortSpec {
            name: "phase",
            label: "Phase",
            signal: SignalType::Phase,
            description: "Drives the system: Lorenz moves on as the phase moves, and Hénon takes one step each \
                          time it wraps. With no cable, it runs its own phase at Rate. A cable replaces it.",
            default: PortDefault::OwnPhase,
            range: PortRange::Signal,
            channels: Channels::Downmix,
        },
        PortSpec {
            name: "reset",
            label: "Reset",
            signal: SignalType::Gate,
            description: "A rising edge puts the point back at its start, so the same path plays again. With no \
                          cable, the transport's return to bar 1 resets it.",
            default: PortDefault::TransportReset,
            range: PortRange::Signal,
            channels: Channels::Downmix,
        },
    ],
    outputs: &[
        coordinate("x", "X", "The first coordinate: which lobe Lorenz is on, or Hénon's x."),
        coordinate("y", "Y", "The second coordinate: Lorenz's y, or Hénon's y."),
        coordinate(
            "z",
            "Z",
            "Lorenz's height, which peaks once per turn. Hénon's map has two coordinates, so Z is 0 for it.",
        ),
        PortSpec {
            name: "side",
            label: "Side",
            signal: SignalType::Gate,
            description: "High while X is above 0: which lobe Lorenz is on, or which half Hénon is in.",
            default: PortDefault::Value(0.0),
            range: PortRange::Signal,
            channels: Channels::PerChannel,
        },
        PortSpec {
            name: "step",
            label: "Step",
            signal: SignalType::Gate,
            description: "Fires at each peak of Lorenz's Z, the sequence Lorenz studied, or at each step of \
                          Hénon's map.",
            default: PortDefault::Value(0.0),
            range: PortRange::Signal,
            channels: Channels::PerChannel,
        },
    ],
    params: &[
        ParamSpec {
            name: "system",
            label: "System",
            description: "Lorenz: a flow in three coordinates with two lobes. Hénon: a map in two coordinates that \
                          takes one step per cycle of the phase.",
            min: 0.0,
            max: 1.0,
            default: 0.0,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .integer()
        .choices(&["Lorenz", "Hénon"]),
        ParamSpec {
            name: "rate",
            label: "Rate",
            description: "The own phase's rate: about one turn round a Lorenz lobe, or one Hénon step, per cycle. \
                          Ignored while a phase cable is connected.",
            min: 0.01,
            max: 20.0,
            default: 0.5,
            unit: "Hz",
            options: ParamOptions::DEFAULT,
        }
        .logarithmic(),
        ParamSpec {
            name: "chaos",
            label: "Chaos",
            description: "From a still point, through cycles, into chaos. Lorenz's ρ runs from 14 to 28 and \
                          Hénon's a from 0.2 to 1.4; 100% is the setting each paper used.",
            min: 0.0,
            max: 1.0,
            default: 1.0,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .percent(),
    ],
    role: ModuleRole::Dsp(|config| Box::new(Attractor::new(config))),
    panel: Panel::new(
        9,
        11,
        &[
            Widget::xy_scope(1, 0, "x", "z")
                .trail_cycles("rate", TRAIL_CYCLES)
                .captioned("")
                .shown_when("system", &[0]),
            // Hénon's map is a set of points, not a path: dots.
            Widget::xy_scope(1, 0, "x", "y")
                .trail_cycles("rate", TRAIL_CYCLES)
                .dots()
                .captioned("")
                .shown_when("system", &[HENON]),
            Widget::select(1, 6, "system"),
            Widget::knob(0, 8, "rate"),
            Widget::knob(3, 8, "chaos"),
            Widget::light(6, 8, "step").beside_knobs(),
        ],
    ),
    displays: &[DisplaySpec {
        name: "step",
        label: "Step",
        description: "Flashes at each step event: a peak of Lorenz's Z, or a step of Hénon's map.",
        kind: DisplayKind::Trigger,
        range: DisplayRange::UNIT,
        text: None,
    }],
    data: &[],
    roles: &[],
};

/// State for `loom.pattern.attractor`.
#[derive(Clone)]
struct Attractor {
    systems: Systems,
    own: Phasor,
    /// The phase last read, to measure how far it moved.
    last_phase: f64,
    reset: EdgeDetector,
    system: f32,
    rate: f32,
    chaos: f32,
    sample_rate: f32,
    /// Whether a step event happened since the light last read it.
    stepped: TriggerFlag,
}

impl Attractor {
    const PHASE: usize = input_index!(ATTRACTOR, "phase");
    const SYSTEM: usize = param_index!(ATTRACTOR, "system");
    const RATE: usize = param_index!(ATTRACTOR, "rate");
    const CHAOS: usize = param_index!(ATTRACTOR, "chaos");

    /// At the start, with every parameter at its default.
    fn new(config: &ModuleConfig) -> Self {
        Self {
            systems: Systems::new(),
            own: Phasor::new(),
            last_phase: 0.0,
            reset: EdgeDetector::new(),
            system: ATTRACTOR.params[Self::SYSTEM].default,
            rate: ATTRACTOR.params[Self::RATE].default,
            chaos: ATTRACTOR.params[Self::CHAOS].default,
            sample_rate: config.sample_rate,
            stepped: TriggerFlag::default(),
        }
    }

    /// The point in fixed spans of -1 to 1 (living-systems.md, rule 7).
    fn scaled(point: Point, henon: bool) -> [f32; 3] {
        let [x, y, z] = if henon {
            [point.x / 1.5, point.y / 0.5, 0.0]
        } else {
            [point.x / 20.0, point.y / 30.0, (point.z - 25.0) / 25.0]
        };
        [x, y, z].map(|v| v.clamp(-1.0, 1.0) as f32)
    }
}

impl Module for Attractor {
    /// Takes the running state of another instance (ADR-0022).
    fn copy_state_from(&mut self, other: &dyn Module) -> bool {
        loom_core::copy_state(self, other)
    }

    fn process(&mut self, _ctx: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        let cabled = io.is_connected(Self::PHASE);
        let (system, rate, chaos) = (io.param(Self::SYSTEM), io.param(Self::RATE), io.param(Self::CHAOS));
        let ([phase, reset], [x, y, z, side, step]) = io.split::<2, 5>();
        for i in 0..phase.len() {
            if self.reset.rising(reset[i]) {
                self.systems.reset();
                self.own.reset();
                self.last_phase = 0.0;
            }
            let now = if cabled {
                let p = f64::from(phase[i]);
                if p.is_finite() { p - p.floor() } else { self.last_phase }
            } else {
                let hz = rate.at_or(i, self.rate).clamp(0.01, 20.0);
                self.own.advance(Phasor::step_for(hz, self.sample_rate));
                self.own.phase()
            };
            let mut moved = now - self.last_phase;
            let wrapped = moved < -0.5;
            if wrapped {
                moved += 1.0;
            }
            self.last_phase = now;
            let chaos = f64::from(chaos.at_or(i, self.chaos));
            let henon = system.at_or(i, self.system).round() as u32 == HENON;
            let point = if henon {
                if wrapped {
                    self.systems.henon(chaos)
                } else {
                    self.systems.henon_now()
                }
            } else if moved > 0.0 && moved < 0.5 {
                self.systems.lorenz(moved * LORENZ_STEPS_PER_CYCLE, chaos)
            } else {
                self.systems.lorenz_now()
            };
            let [px, py, pz] = Self::scaled(point, henon);
            self.stepped.record(point.step);
            x[i] = px;
            y[i] = py;
            z[i] = pz;
            side[i] = if point.x > 0.0 { 1.0 } else { 0.0 };
            step[i] = trigger(point.step);
        }
    }

    fn displays(&self, values: &mut [f32]) {
        values[0] = self.stepped.take();
    }

    fn set_param(&mut self, index: usize, value: f32) {
        match index {
            Self::SYSTEM => self.system = value,
            Self::RATE => self.rate = value,
            Self::CHAOS => self.chaos = value,
            _ => {}
        }
    }

    /// At the start (live patching spec, rule 7).
    fn reset(&mut self) {
        self.systems.reset();
        self.own.reset();
        self.last_phase = 0.0;
        self.reset.reset();
        self.stepped.clear();
    }
}

/// The modules of this set, in the order the registry lists them
/// ([`crate::MODULE_SETS`]). A new module of the set goes here, and
/// nowhere else in the crate's lists. One per line, so two new modules
/// merge (CONTRIBUTING.md, Lists Git can merge).
#[rustfmt::skip]
pub(crate) static MODULES: &[&loom_core::ModuleDescriptor] = &[
    &ATTRACTOR,
];

#[cfg(test)]
mod tests;
