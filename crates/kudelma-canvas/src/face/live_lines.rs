//! The lines of a response curve at the values in use now: its dashed live
//! curves and its live marks (module-faces.md, The live curve).

use super::{FaceLayout, FacePicture, curve_points, moving, sings};
use crate::trace::Segment;
use kudelma_style::Style;
use kudelma_ui_core::Point;

/// The live curves of a response curve, the values in use now, dashed over
/// its solid ones in the assignment colour, as every live shape is
/// (module-faces.md, The live curve). Each is cut where it leaves the graph,
/// as a solid curve is.
pub(crate) fn live_curve_lines(layout: &FaceLayout, curves: &[Vec<[f32; 2]>], style: &Style) -> Vec<Segment> {
    if !layout.fits {
        return Vec::new();
    }
    let (colour, width) = (style.roles.assignment, style.canvas.controls.live_shape_line);
    let touches = width * 0.5 / layout.plot.height;
    let mut lines = Vec::new();
    for curve in curves {
        let pieces: Vec<_> = curve_points(layout, curve, touches).collect();
        for run in pieces.chunk_by(|a, b| a.2 == b.2).filter(|run| run[0].2) {
            let points: Vec<Point> = [run[0].0].into_iter().chain(run.iter().map(|piece| piece.1)).collect();
            lines.extend(
                crate::controls::live_dashes(&points, style)
                    .into_iter()
                    .map(|(from, to)| {
                        Segment::with_width(from, to, colour, layout.area, width, style.canvas.trace.min_px)
                    }),
            );
        }
    }
    lines
}

/// What the response curve `(module, widget)` draws at the values in use now:
/// its live curves, and its live marks (module-faces.md, The live curve).
/// Nothing on a face of another kind.
pub(crate) fn live_lines(
    layout: &FaceLayout,
    values: &crate::controls::PanelValues,
    (module, widget): (u32, usize),
    style: &Style,
) -> Vec<Segment> {
    let picture = values.get(module, widget).and_then(|value| value.face.as_ref());
    if picture.is_none_or(|value| !value.picture.is_response()) {
        return Vec::new();
    }
    let mut lines = Vec::new();
    // A sweep is drawn where it is now, and where it starts before the
    // module has run.
    if let Some(FacePicture::Moving(moving)) = picture.map(|value| &value.picture)
        && let Some(rest) = &moving.rest
    {
        let now = values.moving_lines(module, widget).unwrap_or(rest);
        lines.extend(moving::lines(layout, now, style));
    }
    lines.extend(live_curve_lines(layout, values.live_curves(module, widget), style));
    lines.extend(live_mark_lines(layout, values.live_marks(module, widget), style));
    if values.is_singing(module, widget) {
        let live = values.live_curves(module, widget).first();
        lines.extend(picture.and_then(|value| sings::dot(layout, value, live.map(Vec::as_slice), style)));
    }
    lines
}

/// The live marks of a response curve: a solid line over the graph's height
/// at each frequency in use now, in the assignment colour (module-faces.md,
/// The live curve). A mark is solid, for the knob's cutoff line is dotted.
pub(crate) fn live_mark_lines(layout: &FaceLayout, marks: &[f32], style: &Style) -> Vec<Segment> {
    if !layout.fits {
        return Vec::new();
    }
    let (colour, width) = (style.roles.assignment, style.canvas.controls.live_shape_line);
    marks
        .iter()
        .map(|&x| {
            let (from, to) = (layout.at(x, 0.0), layout.at(x, 1.0));
            Segment::with_width(from, to, colour, layout.area, width, style.canvas.trace.min_px)
        })
        .collect()
}
