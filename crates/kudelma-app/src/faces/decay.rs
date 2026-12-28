//! The decay face in the app (module-faces.md, The decay face): its glow and
//! its words from the module's own functions, and where its light is.

use super::{FaceReadings, value_words};
use kudelma_canvas::{DecayLive, DecayPicture, FaceMesh, FacePicture, FaceValue};
use kudelma_core::{DecayDraw, FaceDraw, FaceSpec, ModuleDescriptor, ModuleId, Node, PanelRead, Tempo};
use std::sync::Arc;

/// What the hover text says of the picture.
pub(super) const HOVER: &str = "Time runs to the right, and high sounds are at the top. The glow is the reverb: Decay is how far it reaches, and Damping makes the top fade first.";

/// How far a point of the edge must move, as a share of the well, to count as
/// moved.
const APART: f32 = 0.002;

/// How far the light moves, as one of so many steps across the well, before it
/// is drawn again.
const STEPS: f32 = 1024.0;

/// Where a decay face's light runs, at the times that are set.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Run {
    light: fn([f32; 2], f32) -> f32,
    times: [f32; 2],
}

impl PartialEq for Run {
    /// The function by its address, as a face's description is compared.
    fn eq(&self, other: &Self) -> bool {
        std::ptr::fn_addr_eq(self.light, other.light) && self.times == other.times
    }
}

impl Run {
    /// The run of the light in widget `widget` of `node`, if that is a decay
    /// face.
    pub(crate) fn of(node: &Node, widget: usize) -> Option<Self> {
        let face = node.descriptor.panel.widgets.get(widget)?.face_spec()?;
        let FaceDraw::Decay(draw) = face.draws else {
            return None;
        };
        Self::at(&draw, node)
    }

    /// The run of `draw`'s light at `node`'s settings.
    fn at(draw: &DecayDraw, node: &Node) -> Option<Self> {
        let [start, end] = draw
            .times
            .map(|name| node.descriptor.params.iter().position(|param| param.name == name));
        Some(Self {
            light: draw.light,
            times: [*node.params.get(start?)?, *node.params.get(end?)?],
        })
    }

    /// Where the light is across the well when it has run `share` of the
    /// decay.
    pub(crate) fn place(&self, share: f32) -> f32 {
        (self.light)(self.times, share.min(1.0))
    }

    /// The step a reading of `share` shows: 0 at rest, and else the light's
    /// place. It goes by the place and not by the share, so the light moves
    /// evenly at every decay. While motion is reduced it only runs or rests.
    pub(crate) fn step(&self, share: f32, reduced: bool) -> i32 {
        if share <= 0.0 {
            0
        } else if reduced {
            1
        } else {
            1 + (self.place(share) * STEPS).round() as i32
        }
    }
}

/// True for a module with a decay face, whose picture is the same whether its
/// outputs have cables or not.
pub(super) fn ignores_cables(d: &ModuleDescriptor) -> bool {
    d.panel
        .widgets
        .iter()
        .filter_map(kudelma_core::Widget::face_spec)
        .any(|face| matches!(face.draws, FaceDraw::Decay(_)))
}

/// True when parameter `index` of `d` changes nothing a decay face shows, so
/// its picture is kept while it turns.
pub(super) fn leaves_out(d: &ModuleDescriptor, index: usize) -> bool {
    d.panel
        .widgets
        .iter()
        .filter_map(kudelma_core::Widget::face_spec)
        .any(|face| matches!(face.draws, FaceDraw::Decay(draw) if draw.leaves_out.contains(&d.params[index].name)))
}

/// The still picture and its words. It works the whole glow out, so it is
/// called when `key` changes and at no other time.
pub(crate) fn value(
    d: &ModuleDescriptor,
    draw: &DecayDraw,
    node: &Node,
    (sample_rate, tempo): (f32, Tempo),
    key: u64,
) -> FaceValue {
    let params = &node.params;
    let picture = (draw.picture)(params, f64::from(sample_rate));
    let time = |name: &str| {
        let index = d.params.iter().position(|param| param.name == name)?;
        Some(value_words(&node.spec(index)?, params[index]))
    };
    let parts = super::taps::sentences(&(draw.line)(&PanelRead {
        data: &[],
        displays: &vec![0.0; d.displays.len()],
        params,
        tempo: tempo.bpm,
        quarters_per_bar: tempo.quarters_per_bar,
        inputs_cabled: 0,
        link: None,
    }));
    FaceValue {
        line: parts.join(" "),
        key,
        parts,
        picture: FacePicture::Decay(DecayPicture {
            mesh: FaceMesh::new(picture.columns, &picture.points).map(Arc::new),
            outline: picture.outline,
            live: Vec::new(),
            ends: picture.ends,
            times: draw.times.map(|name| time(name).unwrap_or_default()),
        }),
        ..FaceValue::default()
    }
}

/// The edge at the values the module plays, `live`, to draw dashed; empty
/// where it lies on the edge at the set ones.
pub(crate) fn live_points(draw: &DecayDraw, (set, live): (&[f32], &[f32]), sample_rate: f32) -> Vec<[f32; 2]> {
    let edge = |params: &[f32]| (draw.outline)(params, f64::from(sample_rate));
    let (solid, moved) = (edge(set), edge(live));
    let near = |(a, b): (&[f32; 2], &[f32; 2])| (a[0] - b[0]).abs() < APART && (a[1] - b[1]).abs() < APART;
    if solid.len() == moved.len() && solid.iter().zip(&moved).all(near) {
        return Vec::new();
    }
    moved
}

/// Where the light is now: nowhere at rest or before any reading. While
/// motion is reduced it does not run, and the whole glow is a little lighter
/// while sound comes in.
pub(crate) fn live(
    (id, node): (ModuleId, &Node),
    widget: usize,
    (face, draw): (&FaceSpec, &DecayDraw),
    readings: &FaceReadings,
) -> DecayLive {
    let share = super::field::read(id, widget, face, draw.edge, readings).filter(|share| *share > 0.0);
    DecayLive {
        at: share
            .filter(|_| !readings.reduced)
            .and_then(|share| Some(Run::at(draw, node)?.place(share))),
        glow: readings.reduced && share.is_some(),
    }
}

#[cfg(test)]
mod tests;
