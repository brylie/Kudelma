//! The Response curve archetype's picture: a frequency plot with its
//! grid, bands and curves (module-faces.md).

use super::*;

/// The Response curve's picture: the frequency grid, each band, the
/// ticks, and each curve with the first output's on top (module-faces.md,
/// the Response curve archetype).
pub(super) fn build(
    layout: &FaceLayout,
    face: &FaceView,
    value: &FaceValue,
    (bands, moved): (&[[f32; 2]], bool),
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
        moving::build(layout, moving, style, &mut out);
    }
    let min_px = style.canvas.trace.min_px;
    // An output with no cable is thin and grey, behind the ones that are
    // heard.
    let (thin, grey) = (style.canvas.controls.live_shape_line, style.faces.curve.unheard);
    let mut draw = |curve: &FaceCurve, colour: Color, width: f32| {
        lines.extend(
            curve_pieces(layout, curve, width, style)
                .into_iter()
                .map(|(from, to)| Segment::with_width(from, to, colour, layout.area, width, min_px)),
        );
    };
    for curve in value.resting.iter().rev().filter(|_| full) {
        draw(curve, grey, thin);
    }
    let swept = value.picture.is_swept();
    for curve in &value.curves {
        shapes.extend(column_shapes(layout, curve, style));
    }
    // The last output's first, so the first output's curve is on top (H3).
    for curve in value.curves.iter().rev().filter(|_| !swept) {
        let (colour, width) = value.set_look(curve, moved, style);
        draw(curve, colour, width);
    }
}
