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
    let mut stroke = |pieces: Vec<(Point, Point)>, colour: Color, width: f32| {
        let pieces = pieces.into_iter();
        lines.extend(pieces.map(|(from, to)| Segment::with_width(from, to, colour, layout.area, width, min_px)));
    };
    for curve in value.resting.iter().rev().filter(|_| full) {
        stroke(curve_pieces(layout, curve, thin, style), grey, thin);
    }
    let swept = value.picture.is_swept();
    // Behind a live curve the band of crowded teeth is its two lines alone,
    // so its area is not the strongest thing in the picture.
    let behind = moved && value.falls_back();
    for curve in value.curves.iter().filter(|_| !behind) {
        shapes.extend(teeth::fill(layout, &curve.columns, style.face_teeth(), style));
    }
    // The last output's first, so the first output's curve is on top (H3).
    for curve in value.curves.iter().rev().filter(|_| !swept) {
        let (colour, width) = value.set_look(curve, moved, style);
        stroke(curve_pieces(layout, curve, width, style), colour, width);
        if behind {
            let foot = teeth::foot(layout, &curve.columns, width, style);
            let drawn = foot.into_iter().filter(|piece| piece.2);
            stroke(drawn.map(|(from, to, _)| (from, to)).collect(), colour, width);
        }
    }
}
