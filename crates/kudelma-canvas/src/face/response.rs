//! The Response curve archetype's picture: a frequency plot with its
//! grid, bands, curves, legend and handles (module-faces.md).

use super::*;

/// The Response curve's picture: the frequency grid, each band, the
/// ticks, each curve with the first output's on top, the legend's line
/// samples, and the handles (module-faces.md, the Response curve
/// archetype).
pub(super) fn build(
    layout: &FaceLayout,
    face: &FaceView,
    value: &FaceValue,
    bands: &[[f32; 2]],
    full: bool,
    style: &Style,
    picture: &mut Picture<'_>,
) {
    let Picture { shapes, lines, .. } = picture;
    if full && value.picture == FacePicture::Phase {
        shapes.extend(phase_axis::lines(layout, style));
    }
    let plot = layout.plot;
    for x in grid_lines(face).into_iter().filter(|_| full) {
        let at = layout.at(x, 0.0);
        let width = style.faces.grid_width;
        shapes.push(Shape::new(
            Rect::new(Point::new(at.x - width * 0.5, plot.y), Size::new(width, plot.height)),
            0.0,
            style.faces.grid,
            Color::TRANSPARENT,
            0.0,
        ));
    }
    if full {
        band_shapes(layout, bands, style, shapes);
        shapes.extend(ticks::shapes(layout, &value.ticks, style));
    }
    if let FacePicture::Moving(moving) = &value.picture {
        let mut over = Vec::new();
        let mut out = Picture {
            shapes,
            lines,
            over: &mut over,
        };
        moving::build(layout, moving, full, style, &mut out);
    }
    let audio = style.signal(kudelma_style::SignalRole::Audio);
    let (width, min_px) = (style.faces.curve.width, style.canvas.trace.min_px);
    // An output with no cable keeps its line style, thin and grey, behind
    // the ones that are heard.
    let (thin, grey) = (style.canvas.controls.live_shape_line, style.faces.curve.unheard);
    let rest = |pieces: Vec<(Point, Point)>| {
        pieces
            .into_iter()
            .map(|(from, to)| Segment::with_width(from, to, grey, layout.area, thin, min_px))
            .collect::<Vec<_>>()
    };
    for curve in value.resting.iter().rev().filter(|_| full) {
        lines.extend(rest(curve_pieces(layout, curve, thin, style)));
    }
    let draw = |pieces: Vec<(Point, Point)>| {
        pieces
            .into_iter()
            .map(|(from, to)| Segment::with_width(from, to, audio, layout.area, width, min_px))
            .collect::<Vec<_>>()
    };
    let swept = value.picture.is_swept();
    for curve in &value.curves {
        shapes.extend(column_shapes(layout, curve, style));
    }
    // The last output's first, so the first output's curve is on top (H3).
    for curve in value.curves.iter().rev().filter(|_| !swept) {
        lines.extend(draw(curve_pieces(layout, curve, width, style)));
    }
    for (index, slot) in shown_slots(face, value).filter(|_| full) {
        let Some(at) = layout.legend_slot(index) else { continue };
        // In by half the width at each end, where the line's round ends
        // reach out, so the sample is as long as its token says.
        let from = Point::new(at.x + width * 0.5, at.center_y());
        let to = Point::new(at.x + LEGEND_SAMPLE - width * 0.5, from.y);
        let sample = cut(&[(from, to, true)], line_style(slot.output, style), width);
        let heard = value.curves.iter().any(|curve| curve.output == slot.output);
        lines.extend(if heard { draw(sample) } else { rest(sample) });
    }
}
