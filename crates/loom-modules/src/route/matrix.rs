//! `loom.route.matrix` (MT-ROUTE-04): four inputs to four outputs, with a
//! level and a mute at each crossing, and a rotation that turns every row
//! one output on a trigger. Each output's crossings are a Mixer's strips.
//! Spec: `docs/design/routing.md`, Matrix.

use super::ramp;
use crate::mix::{MIXER_INPUTS, StripParams, Strips, Sum, assert_runs};
use loom_core::signal::EdgeDetector;
use loom_core::{
    Channels, LabelSpec, Module, ModuleConfig, ModuleDescriptor, ModuleRole, Panel, ParamOptions, ParamSpec,
    PortDefault, PortIo, PortSpec, ProcessContext, SignalType, Widget, input_index, output_index, param_index,
};

/// Inputs and outputs of the Matrix, and the rotations it can be in.
const SIDE: usize = MIXER_INPUTS;

/// One audio input of the Matrix.
const fn input(name: &'static str, label: &'static str) -> PortSpec {
    PortSpec {
        name,
        label,
        signal: SignalType::Audio,
        description: "A signal to route. Each side of a stereo cable is routed on its own.",
        default: PortDefault::Value(0.0),
        range: loom_core::PortRange::Signal,
        channels: Channels::PerChannel,
    }
}

/// One output of the Matrix.
const fn output(name: &'static str, label: &'static str) -> PortSpec {
    PortSpec {
        name,
        label,
        signal: SignalType::Audio,
        description: "The sum of the inputs that reach this output, each times its crossing's level.",
        default: PortDefault::Value(0.0),
        range: loom_core::PortRange::Signal,
        channels: Channels::PerChannel,
    }
}

/// The level of one crossing: the Mixer's level, with its own default.
const fn crossing_level(name: &'static str, label: &'static str, default: f32) -> ParamSpec {
    ParamSpec {
        name,
        label,
        description: "How loud this input is in this output.",
        min: 0.0,
        max: 2.0,
        default,
        // The decibel mapping writes the dB in its text; the value stays a
        // linear gain, as on the Mixer.
        unit: "",
        options: ParamOptions::DEFAULT,
    }
    .decibels()
    .smooth(0.005)
}

/// The mute of one crossing: the Mixer's mute.
const fn crossing_mute(name: &'static str, label: &'static str) -> ParamSpec {
    ParamSpec {
        name,
        label,
        description: "Silences this input in this output. It fades out over 5 ms.",
        min: 0.0,
        max: 1.0,
        default: 0.0,
        unit: "",
        options: ParamOptions::DEFAULT,
    }
    .integer()
    .choices(&["Off", "On"])
    .smooth(0.005)
}

/// `loom.route.matrix` (MT-ROUTE-04): connects four inputs to four outputs.
pub static MATRIX: ModuleDescriptor = ModuleDescriptor {
    id: "loom.route.matrix",
    version: 1,
    name: "Matrix",
    category: "Route",
    family: loom_core::Family::LevelAndRouting,
    description: "Connects four inputs to four outputs, with a level and a mute at each crossing. A trigger turns every input one output on.",
    inputs: &[
        input("in1", "In 1"),
        input("in2", "In 2"),
        input("in3", "In 3"),
        input("in4", "In 4"),
        // These two downmix, so both sides of a stereo cable turn together.
        PortSpec {
            name: "rotate",
            label: "Rotate",
            signal: SignalType::Gate,
            description: "A rising edge moves every input one output to the right, from Out 4 back to Out 1.",
            default: PortDefault::Value(0.0),
            range: loom_core::PortRange::Signal,
            channels: Channels::Downmix,
        },
        PortSpec {
            name: "reset",
            label: "Reset",
            signal: SignalType::Gate,
            description: "A rising edge goes back to no rotation.",
            default: PortDefault::Value(0.0),
            range: loom_core::PortRange::Signal,
            channels: Channels::Downmix,
        },
    ],
    outputs: &[
        output("out1", "Out 1"),
        output("out2", "Out 2"),
        output("out3", "Out 3"),
        output("out4", "Out 4"),
    ],
    // Each output's four levels, then its four mutes: the runs a Mixer's
    // strips read (checked below).
    params: &[
        crossing_level("in1_to_out1", "In 1 to out 1", 1.0),
        crossing_level("in2_to_out1", "In 2 to out 1", 0.0),
        crossing_level("in3_to_out1", "In 3 to out 1", 0.0),
        crossing_level("in4_to_out1", "In 4 to out 1", 0.0),
        crossing_mute("mute_in1_to_out1", "Mute in 1 to out 1"),
        crossing_mute("mute_in2_to_out1", "Mute in 2 to out 1"),
        crossing_mute("mute_in3_to_out1", "Mute in 3 to out 1"),
        crossing_mute("mute_in4_to_out1", "Mute in 4 to out 1"),
        crossing_level("in1_to_out2", "In 1 to out 2", 0.0),
        crossing_level("in2_to_out2", "In 2 to out 2", 1.0),
        crossing_level("in3_to_out2", "In 3 to out 2", 0.0),
        crossing_level("in4_to_out2", "In 4 to out 2", 0.0),
        crossing_mute("mute_in1_to_out2", "Mute in 1 to out 2"),
        crossing_mute("mute_in2_to_out2", "Mute in 2 to out 2"),
        crossing_mute("mute_in3_to_out2", "Mute in 3 to out 2"),
        crossing_mute("mute_in4_to_out2", "Mute in 4 to out 2"),
        crossing_level("in1_to_out3", "In 1 to out 3", 0.0),
        crossing_level("in2_to_out3", "In 2 to out 3", 0.0),
        crossing_level("in3_to_out3", "In 3 to out 3", 1.0),
        crossing_level("in4_to_out3", "In 4 to out 3", 0.0),
        crossing_mute("mute_in1_to_out3", "Mute in 1 to out 3"),
        crossing_mute("mute_in2_to_out3", "Mute in 2 to out 3"),
        crossing_mute("mute_in3_to_out3", "Mute in 3 to out 3"),
        crossing_mute("mute_in4_to_out3", "Mute in 4 to out 3"),
        crossing_level("in1_to_out4", "In 1 to out 4", 0.0),
        crossing_level("in2_to_out4", "In 2 to out 4", 0.0),
        crossing_level("in3_to_out4", "In 3 to out 4", 0.0),
        crossing_level("in4_to_out4", "In 4 to out 4", 1.0),
        crossing_mute("mute_in1_to_out4", "Mute in 1 to out 4"),
        crossing_mute("mute_in2_to_out4", "Mute in 2 to out 4"),
        crossing_mute("mute_in3_to_out4", "Mute in 3 to out 4"),
        crossing_mute("mute_in4_to_out4", "Mute in 4 to out 4"),
        // 0 means an instant step, so the time mapping keeps it on the knob.
        ParamSpec {
            name: "fade",
            label: "Fade",
            description: "The time a rotation takes, as a linear crossfade. At 0 it is instant, which clicks on audio.",
            min: 0.0,
            max: 1.0,
            default: 0.005,
            unit: "s",
            options: ParamOptions::DEFAULT,
        }
        .time(),
    ],
    role: ModuleRole::Dsp(|config| Box::new(Matrix::new(config))),
    // Rows are inputs and columns are outputs, as the ports run: each cell is
    // a crossing's knob over its mute. Fade is in the inspector only.
    // Rows are inputs and columns are outputs, as the ports run. The
    // headings name them, so a crossing reads without hovering.
    panel: Panel::new(
        22,
        13,
        &[
            Widget::knob(2, 1, "in1_to_out1").captioned(""),
            Widget::toggle(5, 1, "mute_in1_to_out1")
                .lettered("M")
                .captioned("")
                .wide(2)
                .high(3),
            Widget::knob(7, 1, "in1_to_out2").captioned(""),
            Widget::toggle(10, 1, "mute_in1_to_out2")
                .lettered("M")
                .captioned("")
                .wide(2)
                .high(3),
            Widget::knob(12, 1, "in1_to_out3").captioned(""),
            Widget::toggle(15, 1, "mute_in1_to_out3")
                .lettered("M")
                .captioned("")
                .wide(2)
                .high(3),
            Widget::knob(17, 1, "in1_to_out4").captioned(""),
            Widget::toggle(20, 1, "mute_in1_to_out4")
                .lettered("M")
                .captioned("")
                .wide(2)
                .high(3),
            Widget::knob(2, 4, "in2_to_out1").captioned(""),
            Widget::toggle(5, 4, "mute_in2_to_out1")
                .lettered("M")
                .captioned("")
                .wide(2)
                .high(3),
            Widget::knob(7, 4, "in2_to_out2").captioned(""),
            Widget::toggle(10, 4, "mute_in2_to_out2")
                .lettered("M")
                .captioned("")
                .wide(2)
                .high(3),
            Widget::knob(12, 4, "in2_to_out3").captioned(""),
            Widget::toggle(15, 4, "mute_in2_to_out3")
                .lettered("M")
                .captioned("")
                .wide(2)
                .high(3),
            Widget::knob(17, 4, "in2_to_out4").captioned(""),
            Widget::toggle(20, 4, "mute_in2_to_out4")
                .lettered("M")
                .captioned("")
                .wide(2)
                .high(3),
            Widget::knob(2, 7, "in3_to_out1").captioned(""),
            Widget::toggle(5, 7, "mute_in3_to_out1")
                .lettered("M")
                .captioned("")
                .wide(2)
                .high(3),
            Widget::knob(7, 7, "in3_to_out2").captioned(""),
            Widget::toggle(10, 7, "mute_in3_to_out2")
                .lettered("M")
                .captioned("")
                .wide(2)
                .high(3),
            Widget::knob(12, 7, "in3_to_out3").captioned(""),
            Widget::toggle(15, 7, "mute_in3_to_out3")
                .lettered("M")
                .captioned("")
                .wide(2)
                .high(3),
            Widget::knob(17, 7, "in3_to_out4").captioned(""),
            Widget::toggle(20, 7, "mute_in3_to_out4")
                .lettered("M")
                .captioned("")
                .wide(2)
                .high(3),
            Widget::knob(2, 10, "in4_to_out1").captioned(""),
            Widget::toggle(5, 10, "mute_in4_to_out1")
                .lettered("M")
                .captioned("")
                .wide(2)
                .high(3),
            Widget::knob(7, 10, "in4_to_out2").captioned(""),
            Widget::toggle(10, 10, "mute_in4_to_out2")
                .lettered("M")
                .captioned("")
                .wide(2)
                .high(3),
            Widget::knob(12, 10, "in4_to_out3").captioned(""),
            Widget::toggle(15, 10, "mute_in4_to_out3")
                .lettered("M")
                .captioned("")
                .wide(2)
                .high(3),
            Widget::knob(17, 10, "in4_to_out4").captioned(""),
            Widget::toggle(20, 10, "mute_in4_to_out4")
                .lettered("M")
                .captioned("")
                .wide(2)
                .high(3),
        ],
    )
    .labels(&[
        LabelSpec::new(2, 0, 5, "Out 1"),
        LabelSpec::new(7, 0, 5, "Out 2"),
        LabelSpec::new(12, 0, 5, "Out 3"),
        LabelSpec::new(17, 0, 5, "Out 4"),
        LabelSpec::new(0, 2, 2, "In 1"),
        LabelSpec::new(0, 5, 2, "In 2"),
        LabelSpec::new(0, 8, 2, "In 3"),
        LabelSpec::new(0, 11, 2, "In 4"),
    ]),
    displays: &[],
    data: &[],
    roles: &[],
};

/// State for `loom.route.matrix`: a Mixer's strips for each output, and the
/// rotation with its crossfade.
#[derive(Clone)]
pub(super) struct Matrix {
    /// The crossings into each output, by its column of parameters.
    columns: [Strips; SIDE],
    /// How many outputs every row has moved right, 0 to 3.
    rotation: usize,
    /// Each rotation's share of the crossfade, moving toward 1 for the current
    /// one and 0 for the others.
    weights: [f32; SIDE],
    rotate: EdgeDetector,
    reset: EdgeDetector,
    /// The fade knob's value; a modulated fade replaces it per frame.
    fade: f32,
    sample_rate: f32,
}

impl Matrix {
    /// The first level parameter of each output's column.
    const LEVEL: [usize; SIDE] = [
        param_index!(MATRIX, "in1_to_out1"),
        param_index!(MATRIX, "in1_to_out2"),
        param_index!(MATRIX, "in1_to_out3"),
        param_index!(MATRIX, "in1_to_out4"),
    ];
    /// The first mute parameter of each output's column.
    const MUTE: [usize; SIDE] = [
        param_index!(MATRIX, "mute_in1_to_out1"),
        param_index!(MATRIX, "mute_in1_to_out2"),
        param_index!(MATRIX, "mute_in1_to_out3"),
        param_index!(MATRIX, "mute_in1_to_out4"),
    ];
    pub(super) const FADE: usize = param_index!(MATRIX, "fade");

    /// A Matrix with every parameter at its default and no rotation.
    pub(super) fn new(config: &ModuleConfig) -> Self {
        Self {
            columns: std::array::from_fn(|o| Strips::new(&MATRIX, Self::LEVEL[o], Self::MUTE[o], config)),
            rotation: 0,
            weights: [1.0, 0.0, 0.0, 0.0],
            rotate: EdgeDetector::new(),
            reset: EdgeDetector::new(),
            fade: MATRIX.params[Self::FADE].default,
            sample_rate: config.sample_rate,
        }
    }

    /// Takes the `reset` and `rotate` edges of one frame, reset first, then
    /// moves each rotation's weight one step of the fade. Gives the sum of
    /// the weights.
    fn turn(&mut self, rotate: f32, reset: f32, fade: f32) -> f32 {
        if self.reset.rising(reset) {
            self.rotation = 0;
        }
        if self.rotate.rising(rotate) {
            self.rotation = (self.rotation + 1) % SIDE;
        }
        let most = ramp::most_per_frame(fade, self.sample_rate);
        let mut total = 0.0;
        for (r, weight) in self.weights.iter_mut().enumerate() {
            ramp::toward(weight, if r == self.rotation { 1.0 } else { 0.0 }, most);
            total += *weight;
        }
        total
    }
}

// Each column is read as two runs of four by a Mixer's strips, so each run
// must stay in order in the descriptor. A reorder that breaks one is a build
// error.
const _: () = assert_runs(
    &[
        [
            param_index!(MATRIX, "in1_to_out1"),
            param_index!(MATRIX, "in2_to_out1"),
            param_index!(MATRIX, "in3_to_out1"),
            param_index!(MATRIX, "in4_to_out1"),
        ],
        [
            param_index!(MATRIX, "mute_in1_to_out1"),
            param_index!(MATRIX, "mute_in2_to_out1"),
            param_index!(MATRIX, "mute_in3_to_out1"),
            param_index!(MATRIX, "mute_in4_to_out1"),
        ],
        [
            param_index!(MATRIX, "in1_to_out2"),
            param_index!(MATRIX, "in2_to_out2"),
            param_index!(MATRIX, "in3_to_out2"),
            param_index!(MATRIX, "in4_to_out2"),
        ],
        [
            param_index!(MATRIX, "mute_in1_to_out2"),
            param_index!(MATRIX, "mute_in2_to_out2"),
            param_index!(MATRIX, "mute_in3_to_out2"),
            param_index!(MATRIX, "mute_in4_to_out2"),
        ],
        [
            param_index!(MATRIX, "in1_to_out3"),
            param_index!(MATRIX, "in2_to_out3"),
            param_index!(MATRIX, "in3_to_out3"),
            param_index!(MATRIX, "in4_to_out3"),
        ],
        [
            param_index!(MATRIX, "mute_in1_to_out3"),
            param_index!(MATRIX, "mute_in2_to_out3"),
            param_index!(MATRIX, "mute_in3_to_out3"),
            param_index!(MATRIX, "mute_in4_to_out3"),
        ],
        [
            param_index!(MATRIX, "in1_to_out4"),
            param_index!(MATRIX, "in2_to_out4"),
            param_index!(MATRIX, "in3_to_out4"),
            param_index!(MATRIX, "in4_to_out4"),
        ],
        [
            param_index!(MATRIX, "mute_in1_to_out4"),
            param_index!(MATRIX, "mute_in2_to_out4"),
            param_index!(MATRIX, "mute_in3_to_out4"),
            param_index!(MATRIX, "mute_in4_to_out4"),
        ],
    ],
    &[
        Matrix::LEVEL[0],
        Matrix::MUTE[0],
        Matrix::LEVEL[1],
        Matrix::MUTE[1],
        Matrix::LEVEL[2],
        Matrix::MUTE[2],
        Matrix::LEVEL[3],
        Matrix::MUTE[3],
    ],
);

// The ports are read by position below, so they must stay in order.
const _: () = {
    assert!(input_index!(MATRIX, "in1") == 0);
    assert!(input_index!(MATRIX, "in2") == 1);
    assert!(input_index!(MATRIX, "in3") == 2);
    assert!(input_index!(MATRIX, "in4") == 3);
    assert!(input_index!(MATRIX, "rotate") == 4);
    assert!(input_index!(MATRIX, "reset") == 5);
    assert!(output_index!(MATRIX, "out1") == 0);
    assert!(output_index!(MATRIX, "out2") == 1);
    assert!(output_index!(MATRIX, "out3") == 2);
    assert!(output_index!(MATRIX, "out4") == 3);
};

impl Module for Matrix {
    /// Takes the running state of another instance (ADR-0022), so a new right
    /// side carries on in the left side's rotation.
    fn copy_state_from(&mut self, other: &dyn Module) -> bool {
        loom_core::copy_state(self, other)
    }

    fn process(&mut self, _ctx: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        let params: [StripParams<'_>; SIDE] = std::array::from_fn(|o| self.columns[o].params(io));
        let fade = io.param(Self::FADE);
        let ([in1, in2, in3, in4, rotate, reset], mut outputs) = io.split::<6, SIDE>();
        let inputs = [in1, in2, in3, in4];
        for i in 0..in1.len() {
            let total = self.turn(rotate[i], reset[i], fade.at_or(i, self.fade));
            // Each crossing's gain as its parameters set it, column by column.
            // Every strip ticks once a frame, whether or not it is heard.
            let mut set = [[0.0_f32; SIDE]; SIDE];
            for (column, (strips, params)) in set.iter_mut().zip(self.columns.iter_mut().zip(&params)) {
                for (n, gain) in column.iter_mut().enumerate() {
                    let (level, open) = strips.tick(n, i, params, &crate::mix::Solos::default());
                    *gain = level * open;
                }
            }
            for (o, out) in outputs.iter_mut().enumerate() {
                let mut sum = Sum::ZERO;
                for (n, input) in inputs.iter().enumerate() {
                    // The gain rotation `r` puts here is the one set in the
                    // column `r` places to the left, wrapping.
                    let mut gain = 0.0;
                    for (r, weight) in self.weights.iter().enumerate() {
                        if *weight > 0.0 {
                            gain += weight * set[(o + SIDE - r) % SIDE][n];
                        }
                    }
                    // A crossing at 0 adds nothing, so an infinite input on
                    // a closed crossing does not reach this output as NaN.
                    if gain != 0.0 {
                        sum.add(input[i], gain / total, 1.0);
                    }
                }
                out[i] = sum.value;
            }
        }
    }

    fn set_param(&mut self, index: usize, value: f32) {
        if index == Self::FADE {
            self.fade = value;
            return;
        }
        for column in &mut self.columns {
            if column.set_param(index, value) {
                return;
            }
        }
    }

    fn param_glide(&self, index: usize) -> Option<f32> {
        self.columns.iter().find_map(|column| column.param_glide(index))
    }

    /// Back to no rotation, with every level and mute at its target.
    fn reset(&mut self) {
        for column in &mut self.columns {
            column.reset();
        }
        self.rotation = 0;
        self.weights = [1.0, 0.0, 0.0, 0.0];
        self.rotate.reset();
        self.reset.reset();
    }
}
