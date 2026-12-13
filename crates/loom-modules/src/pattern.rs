//! Pattern modules: patterns found in numbers, read as they unfold
//! (docs/design/living-systems.md). The algorithms are in
//! `loom_dsp::systems`; these modules add ports, parameters, and guards.

use loom_core::signal::trigger;
use loom_core::{
    Channels, DisplayKind, DisplayRange, DisplaySpec, Module, ModuleConfig, ModuleDescriptor, ModuleRole, Panel,
    ParamOptions, ParamSpec, PortDefault, PortIo, PortRange, PortSpec, ProcessContext, SignalType, TriggerFlag, Widget,
    param_index,
};
use loom_dsp::systems::escape_time::{EscapeTime as Orbit, Set};

/// `loom.pattern.escape-time` (MT-MOD-12): a point on the Mandelbrot set or
/// a Julia set, and how many steps its orbit takes to escape.
pub static ESCAPE_TIME: ModuleDescriptor = ModuleDescriptor {
    id: "loom.pattern.escape-time",
    version: 1,
    name: "Escape-Time Fractal",
    category: "Pattern",
    family: loom_core::Family::Modulation,
    description: "Moves a point over the Mandelbrot set or a Julia set and steps its orbit. Gives how many steps \
                  the orbit takes to escape, a trigger when it does, and where the orbit is.",
    inputs: &[
        PortSpec {
            name: "x",
            label: "X",
            signal: SignalType::Modulation,
            description: "Moves the point left and right of Centre. -1 to 1 spans the view at Zoom.",
            default: PortDefault::Value(0.0),
            range: PortRange::Span(-1.0, 1.0),
            channels: Channels::PerChannel,
        },
        PortSpec {
            name: "y",
            label: "Y",
            signal: SignalType::Modulation,
            description: "Moves the point down and up from Centre. -1 to 1 spans the view at Zoom.",
            default: PortDefault::Value(0.0),
            range: PortRange::Span(-1.0, 1.0),
            channels: Channels::PerChannel,
        },
    ],
    outputs: &[
        PortSpec {
            name: "count",
            label: "Count",
            signal: SignalType::Modulation,
            description: "How many steps the last orbit took to escape, as a share of Limit: near 0 far outside the \
                          set, near 1 close to its edge, and 1 inside it. Held until the next orbit ends.",
            default: PortDefault::Value(0.0),
            range: PortRange::Span(0.0, 1.0),
            channels: Channels::PerChannel,
        },
        PortSpec {
            name: "escape",
            label: "Escape",
            signal: SignalType::Gate,
            description: "Fires when an orbit escapes. A point inside the set never fires it.",
            default: PortDefault::Value(0.0),
            range: PortRange::Signal,
            channels: Channels::PerChannel,
        },
        PortSpec {
            name: "orbit_x",
            label: "Orbit X",
            signal: SignalType::Modulation,
            description: "Where the orbit is, left and right: 1 is 2 units right of 0, the escape circle's edge.",
            default: PortDefault::Value(0.0),
            range: PortRange::Signal,
            channels: Channels::PerChannel,
        },
        PortSpec {
            name: "orbit_y",
            label: "Orbit Y",
            signal: SignalType::Modulation,
            description: "Where the orbit is, down and up: 1 is 2 units above 0, the escape circle's edge.",
            default: PortDefault::Value(0.0),
            range: PortRange::Signal,
            channels: Channels::PerChannel,
        },
    ],
    params: &[
        ParamSpec {
            name: "set",
            label: "Set",
            description: "Mandelbrot: the orbit starts at 0 and adds the point each step. Julia: the orbit starts at \
                          the point and adds Julia X and Y each step.",
            min: 0.0,
            max: 1.0,
            default: 0.0,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .integer()
        .choices(&["Mandelbrot", "Julia"]),
        ParamSpec {
            name: "centre_x",
            label: "Centre X",
            description: "The middle of the view, left and right.",
            min: -2.0,
            max: 2.0,
            default: -0.5,
            unit: "",
            options: ParamOptions::DEFAULT,
        },
        ParamSpec {
            name: "centre_y",
            label: "Centre Y",
            description: "The middle of the view, down and up.",
            min: -2.0,
            max: 2.0,
            default: 0.0,
            unit: "",
            options: ParamOptions::DEFAULT,
        },
        ParamSpec {
            name: "zoom",
            label: "Zoom",
            description: "How close the view is. At 1 the inputs span 4 units, the whole Mandelbrot set; at 100 \
                          they span 0.04.",
            min: 0.5,
            max: 10_000.0,
            default: 1.0,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .logarithmic(),
        ParamSpec {
            name: "julia_x",
            label: "Julia X",
            description: "The number a Julia orbit adds each step, left and right. Each choice is a different set.",
            min: -2.0,
            max: 2.0,
            default: -0.8,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .shown_when("set", &[1]),
        ParamSpec {
            name: "julia_y",
            label: "Julia Y",
            description: "The number a Julia orbit adds each step, down and up.",
            min: -2.0,
            max: 2.0,
            default: 0.156,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .shown_when("set", &[1]),
        ParamSpec {
            name: "limit",
            label: "Limit",
            description: "The most steps an orbit takes. An orbit that has not escaped by then counts as inside the \
                          set, and a new one starts.",
            min: 8.0,
            max: 256.0,
            default: 64.0,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .integer(),
        ParamSpec {
            name: "rate",
            label: "Rate",
            description: "How many steps the orbit takes per second.",
            min: 1.0,
            max: 2_000.0,
            default: 20.0,
            unit: "Hz",
            options: ParamOptions::DEFAULT,
        }
        .logarithmic(),
    ],
    role: ModuleRole::Dsp(|config| Box::new(EscapeTimeFractal::new(config))),
    panel: Panel::new(
        11,
        5,
        &[
            Widget::select(0, 0, "set"),
            Widget::light(8, 0, "escaped"),
            Widget::knob(0, 2, "zoom"),
            Widget::knob(3, 2, "rate"),
            Widget::number(6, 3, "limit"),
        ],
    ),
    displays: &[DisplaySpec {
        name: "escaped",
        label: "Escaped",
        description: "Flashes each time an orbit escapes.",
        kind: DisplayKind::Trigger,
        range: DisplayRange::UNIT,
        text: None,
    }],
    data: &[],
    roles: &[],
};

/// State for `loom.pattern.escape-time`.
#[derive(Clone)]
struct EscapeTimeFractal {
    orbit: Orbit,
    /// The parameters as set, in descriptor order.
    params: [f32; 8],
    sample_rate: f32,
    /// Whether an orbit escaped since the light last read it.
    escaped: TriggerFlag,
}

impl EscapeTimeFractal {
    const SET: usize = param_index!(ESCAPE_TIME, "set");
    const CENTRE_X: usize = param_index!(ESCAPE_TIME, "centre_x");
    const CENTRE_Y: usize = param_index!(ESCAPE_TIME, "centre_y");
    const ZOOM: usize = param_index!(ESCAPE_TIME, "zoom");
    const JULIA_X: usize = param_index!(ESCAPE_TIME, "julia_x");
    const JULIA_Y: usize = param_index!(ESCAPE_TIME, "julia_y");
    const LIMIT: usize = param_index!(ESCAPE_TIME, "limit");
    const RATE: usize = param_index!(ESCAPE_TIME, "rate");

    /// An orbit not yet started, with every parameter at its default.
    fn new(config: &ModuleConfig) -> Self {
        Self {
            orbit: Orbit::new(),
            params: core::array::from_fn(|i| ESCAPE_TIME.params[i].default),
            sample_rate: config.sample_rate,
            escaped: TriggerFlag::default(),
        }
    }
}

/// `value` in `min..=max`, or `fallback` when it is not a finite number.
fn guarded(value: f32, min: f32, max: f32, fallback: f32) -> f64 {
    f64::from(if value.is_finite() {
        value.clamp(min, max)
    } else {
        fallback
    })
}

/// `value` in -1 to 1, or 0 when it is not a finite number.
fn probe(value: f32) -> f64 {
    guarded(value, -1.0, 1.0, 0.0)
}

impl Module for EscapeTimeFractal {
    /// Takes the running state of another instance (ADR-0022).
    fn copy_state_from(&mut self, other: &dyn Module) -> bool {
        loom_core::copy_state(self, other)
    }

    fn process(&mut self, _ctx: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        let readers: [_; 8] = core::array::from_fn(|k| io.param(k));
        let ([x, y], [count, escape, orbit_x, orbit_y]) = io.split::<2, 4>();
        let rate = f64::from(self.sample_rate);
        let spec = |k: usize| &ESCAPE_TIME.params[k];
        for i in 0..x.len() {
            let at = |k: usize| readers[k].at_or(i, self.params[k]);
            let value = |k: usize| guarded(at(k), spec(k).min, spec(k).max, spec(k).default);
            let set = if at(Self::SET) >= 0.5 {
                Set::Julia(value(Self::JULIA_X), value(Self::JULIA_Y))
            } else {
                Set::Mandelbrot
            };
            let span = 2.0 / value(Self::ZOOM);
            let point = (
                value(Self::CENTRE_X) + probe(x[i]) * span,
                value(Self::CENTRE_Y) + probe(y[i]) * span,
            );
            let limit = value(Self::LIMIT).round() as u32;
            let tick = self.orbit.tick(value(Self::RATE) / rate, set, point, limit);
            self.escaped.record(tick.escaped);
            count[i] = tick.count as f32;
            escape[i] = trigger(tick.escaped);
            orbit_x[i] = (tick.z.0 * 0.5).clamp(-1.0, 1.0) as f32;
            orbit_y[i] = (tick.z.1 * 0.5).clamp(-1.0, 1.0) as f32;
        }
    }

    fn displays(&self, values: &mut [f32]) {
        values[0] = self.escaped.take();
    }

    fn set_param(&mut self, index: usize, value: f32) {
        if let Some(slot) = self.params.get_mut(index) {
            *slot = value;
        }
    }

    /// No orbit yet: the next frame starts one at the point (live patching
    /// spec, rule 7).
    fn reset(&mut self) {
        self.orbit.reset();
        self.escaped.clear();
    }
}

/// The modules of this set, in the order the registry lists them
/// ([`crate::MODULE_SETS`]). A new module of the set goes here, and
/// nowhere else in the crate's lists. One per line, so two new modules
/// merge (CONTRIBUTING.md, Lists Git can merge).
#[rustfmt::skip]
pub(crate) static MODULES: &[&loom_core::ModuleDescriptor] = &[
    &ESCAPE_TIME,
];

#[cfg(test)]
mod tests;
