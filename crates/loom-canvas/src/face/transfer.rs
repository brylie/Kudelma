//! A transfer face in its level form: the input level across and the
//! output level up, the static curve the parameters set, handles on its
//! knee and its slope, and a white dot where the input lands now
//! (module-faces.md, The level form). The app lays the curve out and gives
//! its points as the face's one curve; the dot is live, drawn by the
//! overlay, so a playing signal builds no tile again.

use super::{FaceLayout, FaceValue, Picture};
use crate::trace::Segment;
use loom_style::{SignalRole, Style};
use loom_ui::paint::Shape;
use loom_ui_core::{Point, Rect, Size};

/// What a transfer face draws beyond its curve.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TransferPicture {
    /// The curve at the values the module plays now, while a parameter is
    /// modulated, on the same axes: drawn dashed over the solid line. Empty
    /// draws none.
    pub live: Vec<[f32; 2]>,
}

/// Where the input lands now, which the overlay draws.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TransferLive {
    /// The dot, `[x, y]` on the axes from 0 to 1: the input level across,
    /// the level that leaves up. `None` while the input is below the axis.
    pub dot: Option<[f32; 2]>,
}

/// The still picture: the 1:1 diagonal in the grid colour, so the bend
/// reads against it; the curve in the audio colour; the modulated curve
/// dashed; and the handles over them at the Full step.
pub(crate) fn build(
    layout: &FaceLayout,
    value: &FaceValue,
    picture: &TransferPicture,
    full: bool,
    style: &Style,
    out: &mut Picture<'_>,
) {
    let min_px = style.canvas.trace.min_px;
    out.lines.push(Segment::with_width(
        layout.at(0.0, 0.0),
        layout.at(1.0, 1.0),
        style.faces.grid,
        layout.area,
        style.faces.grid_width,
        min_px,
    ));
    let (colour, line) = (style.signal(SignalRole::Audio), style.faces.curve.width);
    for curve in &value.curves {
        let points: Vec<Point> = curve.points.iter().map(|&[x, y]| layout.at(x, y)).collect();
        for pair in points.windows(2) {
            out.lines
                .push(Segment::with_width(pair[0], pair[1], colour, layout.area, line, min_px));
        }
    }
    if !picture.live.is_empty() {
        let points: Vec<Point> = picture.live.iter().map(|&[x, y]| layout.at(x, y)).collect();
        let controls = &style.canvas.controls;
        let (colour, width) = (style.roles.assignment, controls.live_shape_line);
        out.lines.extend(
            crate::controls::live_dashes(&points, style)
                .into_iter()
                .map(|(from, to)| Segment::with_width(from, to, colour, layout.area, width, min_px)),
        );
    }
    if full {
        out.over.extend(super::handle_marks(layout, value, style));
    }
}

/// The live mark: a white dot where the input lands, ringed in the well's
/// colour so it reads over the line, as a contour's voice dot.
pub(crate) fn marks(layout: &FaceLayout, live: &TransferLive, style: &Style) -> Vec<Shape> {
    let Some([x, y]) = live.dot else {
        return Vec::new();
    };
    let size = style.faces.contour.dot;
    let centre = layout.at(x, y);
    vec![Shape::new(
        Rect::new(
            Point::new(centre.x - size * 0.5, centre.y - size * 0.5),
            Size::new(size, size),
        ),
        size * 0.5,
        style.faces.now,
        style.surfaces.face_well,
        style.faces.contour.dot_edge,
    )]
}

#[cfg(test)]
mod tests;
