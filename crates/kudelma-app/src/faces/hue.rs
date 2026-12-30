//! The hues of a picture's lines (visual-system.md, A scale of hues): which
//! output's response a line is, or how far open a gate is that it is set to.

use kudelma_canvas::{PortResponse, ResponseShape};
use kudelma_core::{FaceDraw, FaceSpec, ModuleDescriptor, MotionForm, PortSpec};

/// The place of sibling `index` of `count` on the scale: evenly spread, the
/// first at its start and the last at its end.
fn sibling(index: usize, count: usize) -> f32 {
    index as f32 / count.saturating_sub(1).max(1) as f32
}

/// The place of response `index` of the face on the scale of hues at the
/// parameters `params`: its place among its siblings, or, on a gate's face,
/// that of what it is set to among the openings drawn behind it. `None` on a
/// face with one response, whose line has its signal's colour.
pub(super) fn of(face: &FaceSpec, d: &ModuleDescriptor, params: &[f32], index: usize) -> Option<f32> {
    let count = face.responses().len();
    if count > 1 {
        return Some(sibling(index, count));
    }
    let motion = face.motion()?;
    let MotionForm::Opening { .. } = motion.form else {
        return None;
    };
    let set = *params.get(d.param_index(motion.param)?)?;
    Some(among(motion.faint, set))
}

/// Where `value` stands among `places`, which rise and are themselves spread
/// evenly from 0 to 1. A value past an end is at that end.
fn among(places: &[f32], value: f32) -> f32 {
    let after = places.partition_point(|&place| place < value);
    let (Some(before), Some(&high)) = (after.checked_sub(1), places.get(after)) else {
        return if after == 0 { 0.0 } else { 1.0 };
    };
    let low = places[before];
    (before as f32 + (value - low) / (high - low)) / (places.len() - 1) as f32
}

/// How the row of module `d`'s port `spec` shows its response, where the
/// module's face draws several in one graph: its small shape, and its hue.
/// `None` for an input, or an output of another module.
pub(crate) fn port_response(d: &ModuleDescriptor, spec: &PortSpec) -> Option<PortResponse> {
    let (_, face) = d.face()?;
    let FaceDraw::ResponseCurve { responses, shapes, .. } = face.draws else {
        return None;
    };
    // An input may have an output's name.
    d.outputs.iter().find(|output| std::ptr::eq(*output, spec))?;
    let index = responses.iter().position(|name| *name == spec.name)?;
    let shape = match shapes.get(index).filter(|_| responses.len() > 1)? {
        kudelma_core::ResponseShape::LowPass => ResponseShape::LowPass,
        kudelma_core::ResponseShape::BandPass => ResponseShape::BandPass,
        kudelma_core::ResponseShape::HighPass => ResponseShape::HighPass,
        kudelma_core::ResponseShape::Notch => ResponseShape::Notch,
        kudelma_core::ResponseShape::Between => ResponseShape::Between,
    };
    Some(PortResponse {
        shape,
        hue: sibling(index, responses.len()),
    })
}

#[cfg(test)]
mod tests;
