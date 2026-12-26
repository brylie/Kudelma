//! What a function curve face needs from its module (module-faces.md, The
//! function curve): the function itself, its axes, and where it jumps.

use super::FaceSpec;
use crate::descriptor::ModuleDescriptor;

/// What a function curve draws: one output as a function of one input, at
/// the second input the module reads now.
#[derive(Debug, Clone, Copy)]
pub struct FunctionDraw {
    /// The input across.
    pub a: &'static str,
    /// The second input, which bends the curve.
    pub b: &'static str,
    /// The output up.
    pub output: &'static str,
    /// The output for a value of `a` and of `b`, by the module's
    /// parameters: the function its audio code uses, so the picture and the
    /// sound cannot differ.
    pub apply: fn(&[f32], f32, f32) -> f32,
    /// The axes and what the function reads, by the module's parameters.
    pub shape: fn(&[f32]) -> FunctionShape,
    /// Where the function jumps, by the module's parameters and `b`: the
    /// first place on the axis of `a`, and the distance from one to the
    /// next, 0 for one jump alone.
    pub jumps: fn(&[f32], f32) -> Option<[f32; 2]>,
}

/// The axes of a function curve. They depend on the function alone: an axis
/// that moved with an input would make a still curve look as if it changed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FunctionShape {
    /// The ends of the axis across, low then high.
    pub across: [f32; 2],
    /// The ends of the axis up, low then high.
    pub up: [f32; 2],
    /// True when the function reads the second input.
    pub uses_b: bool,
    /// True when the function repeats after one whole cycle of `a`, so a
    /// value past the axis has a place on it.
    pub cycle: bool,
}

/// Equal by what a face names; the module's own functions do not compare.
impl PartialEq for FunctionDraw {
    fn eq(&self, other: &Self) -> bool {
        self.a == other.a && self.b == other.b && self.output == other.output
    }
}

impl FunctionDraw {
    /// Checks the face against its module: its three ports, axes that run
    /// up at every choice of its mode, and no handles.
    pub(crate) fn check(&self, d: &ModuleDescriptor, face: &FaceSpec) -> Result<(), String> {
        if let Some(name) = [self.a, self.b].into_iter().find(|name| d.input_index(name).is_none()) {
            return Err(format!("a function curve reads `{name}`: no such input"));
        }
        if d.output_index(self.output).is_none() {
            return Err(format!("a function curve draws `{}`: no such output", self.output));
        }
        if !face.handles.is_empty() {
            return Err("a function curve has no handles: its values come from inputs".to_string());
        }
        let params: Vec<f32> = d.params.iter().map(|p| p.default).collect();
        let shape = (self.shape)(&params);
        for [low, high] in [shape.across, shape.up] {
            if !(low.is_finite() && high.is_finite() && low < high) {
                return Err(format!(
                    "a function curve's axis from {low} to {high}: needs two ends, low then high"
                ));
            }
        }
        Ok(())
    }
}
