//! The part of a response curve whose teeth stand too close to draw: one band,
//! from the line of the floors to the line of the peaks (module-faces.md, A
//! curve with many teeth).

use super::{FaceLayout, curve_points};
use kudelma_style::Style;
use kudelma_ui::paint::Shape;
use kudelma_ui_core::{Color, Point, Rect, Size};

/// The fill of a band in `colour`, a box for each of `columns`, cut to the
/// plot. A column the line covers by itself has none.
pub(super) fn fill(layout: &FaceLayout, columns: &[[f32; 4]], colour: Color, style: &Style) -> Vec<Shape> {
    let line = style.faces.curve.width;
    let boxes = columns.iter().filter_map(|&[from, to, low, high]| {
        let (foot, top) = (
            layout.at(from, low.clamp(0.0, 1.0)),
            layout.at(to, high.clamp(0.0, 1.0)),
        );
        let (width, height) = (top.x - foot.x, foot.y - top.y);
        (height > line).then(|| {
            Shape::new(
                Rect::new(Point::new(foot.x, top.y), Size::new(width, height)),
                0.0,
                colour,
                Color::TRANSPARENT,
                0.0,
            )
        })
    });
    boxes.collect()
}

/// The pieces of the line along a band's foot, `width` wide, each with
/// whether it is on the graph: none under the lowest level, where the band
/// goes on past the edge, and none where the line of the peaks covers it.
pub(super) fn foot(layout: &FaceLayout, columns: &[[f32; 4]], width: f32, style: &Style) -> Vec<(Point, Point, bool)> {
    let line = style.faces.curve.width / layout.plot.height;
    let touches = width * 0.5 / layout.plot.height;
    let mut pieces = Vec::new();
    for run in columns.chunk_by(|a, b| (a[3] - a[2] > line) == (b[3] - b[2] > line)) {
        let Some(&[_, right, low, high]) = run.last() else {
            continue;
        };
        if high - low <= line {
            // A piece that is not drawn, so the runs beside it stay apart.
            let at = layout.at(right, low);
            pieces.push((at, at, false));
            continue;
        }
        let mut points: Vec<[f32; 2]> = run.iter().map(|column| [column[0], column[2]]).collect();
        points.push([right, low]);
        pieces.extend(curve_points(layout, &points, touches));
    }
    pieces
}

#[cfg(test)]
mod tests;
