//! A shape preview at the live modulated values
//! (panel-widgets.md, Read-only shape preview). Why there are two lines:
//! `docs/learn/modulation-without-cables.md`, Two lines in one picture.

use super::LiveSource;
use kudelma_canvas::PanelValues;
use kudelma_core::{Controller, ModuleId, Node};

/// Segments across a result preview: about one world unit per segment
/// across a wide preview keeps its line smooth at the Full step.
const SHAPE_SEGMENTS: usize = 128;

/// How far from the solid line, in logical pixels at 100% zoom, the live
/// shape must be at some place to be drawn. The two lines are equally wide,
/// so at any distance the dashed one's edge is outside the solid one's. A
/// tenth of a pixel of it is too little to see. At half a pixel a player
/// sees it, so a limit there would hide a difference, and the line would
/// blink as a value moved past it.
const SEEN: f32 = 0.1;

/// A shape preview's sampler (`WidgetKind::Shape`).
pub(super) type Sampler = fn(&[f32], f32, f32) -> f32;

/// The samples of a shape preview, left to right, from 0 to 1.
pub(super) fn samples(sample: Sampler, params: &[f32], sample_rate: f32) -> Vec<f32> {
    (0..=SHAPE_SEGMENTS)
        .map(|i| {
            let y = sample(params, i as f32 / SHAPE_SEGMENTS as f32, sample_rate);
            if y.is_finite() { y.clamp(0.0, 1.0) } else { 0.0 }
        })
        .collect()
}

/// The samples of a shape preview at the values the module plays now, or
/// none: when no parameter in `moved`, those with an enabled assignment, has
/// a live value, or when the line would look the same as `solid`, the shape
/// at the knobs' values. A parameter with no live value keeps its knob's.
pub(super) fn live_samples(
    controller: &Controller,
    (id, node): (ModuleId, &Node),
    sample: Sampler,
    moved: impl IntoIterator<Item = usize>,
    solid: &[f32],
    source: &mut LiveSource<'_>,
) -> Vec<f32> {
    let Some(params) = live_params(controller, (id, node), moved, source) else {
        return Vec::new();
    };
    let live = samples(sample, &params, controller.config().sample_rate);
    if kudelma_canvas::preview_distance(&live, solid, &kudelma_style::DARK) < SEEN {
        return Vec::new();
    }
    live
}

/// The module's parameters at the values it plays now: each in `moved`, those
/// with an enabled assignment, at its live value, the rest at their knobs'.
/// `None` when none of them has a live value.
pub(super) fn live_params(
    controller: &Controller,
    (id, node): (ModuleId, &Node),
    moved: impl IntoIterator<Item = usize>,
    source: &mut LiveSource<'_>,
) -> Option<Vec<f32>> {
    let mut params = None;
    for param in moved {
        // A live value is a position. The parameter maps it back to a value
        // and rounds a whole number or a choice, as the module does.
        let value = source
            .position(controller, id, param)
            .and_then(|position| Some(node.spec(param)?.denormalize(position)));
        if let Some(value) = value {
            params.get_or_insert_with(|| node.params.clone())[param] = value;
        }
    }
    params
}

/// The points `picture` draws dashed, as a contour's, a transfer face's, or a
/// waveform's modulated curve; `None` for a picture with no such line.
pub(super) fn dashed_points(picture: &mut kudelma_canvas::FacePicture) -> Option<&mut Vec<[f32; 2]>> {
    use kudelma_canvas::{FacePicture, FieldPicture};
    Some(match picture {
        FacePicture::Contour(picture) => &mut picture.live,
        FacePicture::Transfer(picture) => &mut picture.live,
        FacePicture::TimeTrace(picture) => &mut picture.live,
        FacePicture::LevelCurve(picture) => &mut picture.live,
        FacePicture::Wave(picture) => &mut picture.live,
        FacePicture::Decay(picture) => &mut picture.live,
        FacePicture::StateSpace(picture) => &mut picture.live,
        FacePicture::Split(picture) => &mut picture.live,
        FacePicture::Slopes(picture) => &mut picture.live,
        FacePicture::Sweep(picture) => &mut picture.live,
        FacePicture::Blend(picture) => &mut picture.live,
        FacePicture::Field(FieldPicture::Wide { live, .. }) => live,
        FacePicture::Notes(picture) => &mut picture.live,
        FacePicture::Fan(picture) => &mut picture.live,
        FacePicture::ValueBars(picture) => &mut picture.live,
        FacePicture::Splits(picture) => &mut picture.live,
        FacePicture::Lane(picture) => &mut picture.live,
        _ => return None,
    })
}

/// The axis a face is drawn on now, which its dashed curve shares.
#[derive(Debug, Clone, Copy)]
pub(super) struct Drawn {
    /// How far a voice fan's axis goes to each side, or how long a lane
    /// face's axis is, in seconds, or how many places a row of value bars
    /// has; `None` for another face.
    pub(super) side: Option<f32>,
    /// Where a contour's 0 and its 1 stand up the plot.
    pub(super) ends: [f32; 2],
}

impl Drawn {
    /// The axis of a face not drawn yet, or of one whose axis never moves.
    pub(super) const STILL: Self = Self {
        side: None,
        ends: [0.0, 1.0],
    };

    /// The axis of face `index` of module `id`, from its picture.
    pub(super) fn of(values: &PanelValues, id: ModuleId, index: usize) -> Self {
        let face = values.get(id.0, index).and_then(|value| value.face.as_ref());
        match face.map(|face| &face.picture) {
            Some(kudelma_canvas::FacePicture::Fan(picture)) => Self {
                side: Some(picture.side),
                ..Self::STILL
            },
            Some(kudelma_canvas::FacePicture::Lane(picture)) => Self {
                side: Some(picture.window),
                ..Self::STILL
            },
            Some(kudelma_canvas::FacePicture::ValueBars(_)) => Self {
                side: crate::faces::value_bars::places_shown(values, id.0, index),
                ..Self::STILL
            },
            Some(kudelma_canvas::FacePicture::Contour(picture)) => Self {
                ends: picture.ends,
                ..Self::STILL
            },
            _ => Self::STILL,
        }
    }
}

#[cfg(test)]
mod tests;
