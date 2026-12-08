//! `loom.route.mute` (MT-ROUTE-03): silences a signal on a button, or on a
//! gate while one is connected, with a linear fade. Spec: `docs/design/routing.md`, Mute.

use super::ramp;
use loom_core::signal::GateReader;
use loom_core::{
    Channels, Module, ModuleConfig, ModuleDescriptor, ModuleRole, Panel, ParamOptions, ParamSpec, PortDefault, PortIo,
    PortSpec, ProcessContext, SignalType, Widget,
};

/// `loom.route.mute` (MT-ROUTE-03): silences a signal while its button is on,
/// or, while a cable is in its gate, while the gate is high.
pub static MUTE: ModuleDescriptor = ModuleDescriptor {
    id: "loom.route.mute",
    version: 1,
    name: "Mute",
    category: "Route",
    family: loom_core::Family::LevelAndRouting,
    description: "Silences a signal while its button is on, with a short fade so it never clicks. While a cable is in the gate, the gate decides instead.",
    inputs: &[
        PortSpec {
            name: "in",
            label: "In",
            signal: SignalType::Audio,
            description: "The signal to pass or silence.",
            default: PortDefault::Value(0.0),
            range: loom_core::PortRange::Signal,
            channels: Channels::PerChannel,
        },
        PortSpec {
            name: "gate",
            label: "Mute gate",
            signal: SignalType::Gate,
            description: "While a cable is in it, the gate decides over the button: high mutes, low plays. Pulled, the button decides again.",
            default: PortDefault::Value(0.0),
            range: loom_core::PortRange::Signal,
            channels: Channels::Downmix,
        },
    ],
    outputs: &[PortSpec {
        name: "out",
        label: "Out",
        signal: SignalType::Audio,
        description: "The signal, or silence while muted, faded between the two.",
        default: PortDefault::Value(0.0),
        range: loom_core::PortRange::Signal,
        channels: Channels::PerChannel,
    }],
    params: &[
        ParamSpec {
            name: "mute",
            label: "Mute",
            description: "Silences the signal. While a cable is in the gate, the gate decides instead.",
            min: 0.0,
            max: 1.0,
            default: 0.0,
            unit: "",
            options: ParamOptions::DEFAULT,
        }
        .integer()
        .choices(&["Off", "On"]),
        // 0 means an instant change, so the time mapping keeps it on the knob
        // (modulation.md, Parameter mapping).
        ParamSpec {
            name: "fade",
            label: "Fade",
            description: "The time a mute takes to fade in or out, as a linear ramp. At 0 it is instant, which clicks on audio.",
            min: 0.0,
            max: 1.0,
            default: 0.005,
            unit: "s",
            options: ParamOptions::DEFAULT,
        }
        .time(),
    ],
    role: ModuleRole::Dsp(|config| Box::new(Mute::new(config))),
    panel: Panel::new(
        6,
        3,
        &[Widget::toggle(0, 0, "mute").beside_knobs(), Widget::knob(3, 0, "fade")],
    ),
    displays: &[],
    data: &[],
    roles: &[],
};

/// State for `loom.route.mute`: the gain, which ramps between 1 and 0.
#[derive(Clone)]
pub(super) struct Mute {
    mute: bool,
    fade: f32,
    /// 1 while the signal plays, 0 while it is muted, and between during a
    /// fade.
    gain: f32,
    gate: GateReader,
    /// False until the first call, which sets the gain at once, so a Mute
    /// that starts muted, by its button or by a gate high from the start, is
    /// silent from its first frame (live patching, rule 7).
    started: bool,
    sample_rate: f32,
}

impl Mute {
    pub(super) const MUTE: usize = MUTE.param_index("mute").unwrap();
    pub(super) const FADE: usize = MUTE.param_index("fade").unwrap();
    const IN: usize = MUTE.input_index("in").unwrap();
    const GATE: usize = MUTE.input_index("gate").unwrap();
    const OUT: usize = MUTE.output_index("out").unwrap();

    /// A module with every parameter at its default, playing.
    pub(super) fn new(config: &ModuleConfig) -> Self {
        Self {
            mute: false,
            fade: 0.005,
            gain: 1.0,
            gate: GateReader::new(),
            started: false,
            sample_rate: config.sample_rate,
        }
    }
}

const _: () = assert!(Mute::IN == 0 && Mute::GATE == 1 && Mute::OUT == 0);

impl Module for Mute {
    /// Takes the running state of another instance (ADR-0022).
    fn copy_state_from(&mut self, other: &dyn Module) -> bool {
        loom_core::copy_state(self, other)
    }

    fn process(&mut self, _ctx: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        let (mute_param, fade_param) = (io.param(Self::MUTE), io.param(Self::FADE));
        // A gate jack on a switch decides over the switch while a cable is in
        // it, and the switch decides when it is pulled (ADR-0043, a switched
        // input; naming rule 16, as Transport's Run). A voice past a narrower
        // gate cable reads the default, so it counts as pulled.
        let connected = !io.uses_default(Self::GATE);
        if !connected {
            // On the next connection the gate decides from its first frame.
            self.gate.reset();
        }
        let ([input, gate], [out]) = io.split::<2, 1>();
        for i in 0..out.len() {
            let muted = if connected {
                self.gate.read(gate[i])
            } else {
                mute_param.map_or(i, self.mute, |v| v >= 0.5)
            };
            let target = if muted { 0.0 } else { 1.0 };
            if !self.started {
                self.started = true;
                self.gain = target;
            }
            let most = ramp::most_per_frame(fade_param.at_or(i, self.fade), self.sample_rate);
            ramp::toward(&mut self.gain, target, most);
            // At gain 0 the output is exactly 0, so an infinite input does not
            // leak as NaN.
            out[i] = if self.gain > 0.0 { input[i] * self.gain } else { 0.0 };
        }
    }

    fn set_param(&mut self, index: usize, value: f32) {
        match index {
            Self::MUTE => self.mute = value >= 0.5,
            Self::FADE => self.fade = value,
            _ => {}
        }
    }

    /// Back to the start: the first frame after sets the gain at once, from
    /// the gate if one is connected and the button otherwise.
    fn reset(&mut self) {
        self.gate.reset();
        self.started = false;
    }
}
