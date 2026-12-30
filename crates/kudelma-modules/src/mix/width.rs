//! `core.mix.width` (MT-MIX-03): makes a stereo sound narrower or wider.
//! Spec: `docs/design/stereo.md`, The stereo tool.

use super::levels::{Levels, display};
use super::stereo_port;
use kudelma_core::signal::hold_finite;
use kudelma_core::{
    Channels, FaceDraw, FaceKind, FaceSpec, FieldDraw, Module, ModuleConfig, ModuleDescriptor, ModuleRole, Panel,
    ParamOptions, ParamSpec, PortIo, ProcessContext, Widget, input_index, output_index, param_index,
};
use kudelma_rt::Smoothed;

/// Its display values: the peaks of the output's mid and side parts.
const PARTS: [&str; 2] = ["mid", "side"];

/// The face: a band as tall as the sound is wide (module-faces.md, The
/// stereo field face).
static FACE: FaceSpec = FaceSpec {
    kind: FaceKind::Field,
    handles: &[],
    shows: &[],
    reads: &PARTS,
    mode: None,
    draws: FaceDraw::Field(FieldDraw::Wide {
        param: "width",
        mid: PARTS[0],
        side: PARTS[1],
    }),
};

/// `core.mix.width` (MT-MIX-03): scales the side part of a stereo cable and
/// keeps its mid part.
pub static WIDTH: ModuleDescriptor = ModuleDescriptor {
    id: "core.mix.width",
    version: 1,
    name: "Width",
    category: "Mix",
    family: kudelma_core::Family::LevelAndRouting,
    description: "Makes a stereo sound narrower or wider, keeping what both sides share where it is. A mono cable passes unchanged.",
    inputs: &[stereo_port(
        "in",
        "In",
        "The stereo signal. A mono cable has no side part, so it passes unchanged.",
        Channels::Stereo,
    )],
    outputs: &[stereo_port("out", "Out", "The narrowed or widened signal.", Channels::Stereo)],
    params: &[ParamSpec {
        name: "width",
        label: "Width",
        description: "How much of the difference between the sides is kept: 0% is mono, 100% as it came in, 200% twice as wide.",
        min: 0.0,
        max: 2.0,
        default: 1.0,
        unit: "",
        options: ParamOptions::DEFAULT,
    }
    .percent()
    .smooth(0.005)],
    role: ModuleRole::Dsp(|config| Box::new(Width::new(config))),
    panel: Panel::new(9, 6, &[Widget::face(0, 0, 9, 3, &FACE), Widget::knob(3, 3, "width")]),
    displays: &[
        display(PARTS[0], "Mid", "The peak of what both sides of the output share."),
        display(PARTS[1], "Side", "The peak of the difference between the sides of the output."),
    ],
    data: &[],
    roles: &[],
};

/// State for `core.mix.width`: the smoothed width.
#[derive(Clone)]
pub(super) struct Width {
    width: Smoothed,
    /// The peaks of the output's mid and side parts, for the face.
    parts: Levels,
}

impl Width {
    pub(super) const WIDTH: usize = param_index!(WIDTH, "width");
    const IN: usize = input_index!(WIDTH, "in");
    const OUT: usize = output_index!(WIDTH, "out");

    /// A width of 100%.
    fn new(config: &ModuleConfig) -> Self {
        Self {
            width: Smoothed::new(
                1.0,
                config.sample_rate,
                WIDTH.params[Self::WIDTH].options.smooth_seconds,
            ),
            parts: Levels::new(config.sample_rate),
        }
    }
}

impl Module for Width {
    /// Takes the running state of another instance (ADR-0022).
    fn copy_state_from(&mut self, other: &dyn Module) -> bool {
        kudelma_core::copy_state(self, other)
    }

    fn process(&mut self, _ctx: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        let stereo = io.is_stereo_input(Self::IN);
        let width_mod = io.param(Self::WIDTH);
        let [in_left, in_right] = io.stereo_input(Self::IN);
        let [out_left, out_right] = io.stereo_output(Self::OUT);
        for i in 0..out_left.len() {
            // Ticks every frame, so the glide keeps time on a mono cable too.
            let w = width_mod.at_or(i, self.width.tick());
            let (left, right) = (in_left[i], in_right[i]);
            if !stereo {
                // A mono cable has no side part. Passing it on exactly keeps
                // the rounding of the formula out of it.
                out_left[i] = left;
                out_right[i] = right;
                self.parts.tick([left, 0.0]);
                continue;
            }
            // mid + w·side and mid − w·side, written so that w = 1 gives the
            // input back exactly (spec).
            let (keep, cross) = ((1.0 + w) * 0.5, (1.0 - w) * 0.5);
            let (new_left, new_right) = (left * keep + right * cross, right * keep + left * cross);
            if left.is_finite() && right.is_finite() {
                out_left[i] = hold_finite(new_left);
                out_right[i] = hold_finite(new_right);
            } else {
                out_left[i] = new_left;
                out_right[i] = new_right;
            }
            let (l, r) = (out_left[i], out_right[i]);
            self.parts.tick([(l + r) * 0.5, (l - r) * 0.5]);
        }
    }

    fn set_param(&mut self, index: usize, value: f32) {
        if index == Self::WIDTH {
            self.width.set_target(value);
        }
    }

    /// The width reports its glide.
    fn param_glide(&self, index: usize) -> Option<f32> {
        (index == Self::WIDTH).then(|| self.width.gliding()).flatten()
    }

    /// The peaks of the output's mid and side parts.
    fn displays(&self, values: &mut [f32]) {
        values[..2].copy_from_slice(&self.parts.values());
    }

    /// Snaps the width to its target.
    fn reset(&mut self) {
        let target = self.width.target();
        self.width.reset(target);
        self.parts.reset();
    }
}
