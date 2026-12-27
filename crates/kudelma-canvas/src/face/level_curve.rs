//! A level curve: how the level at an input sets the loudness, in the empty
//! half of that input's port row, with a white dot for each voice
//! (module-faces.md, The level curve in a port row). The curve is the
//! tile's picture, built on change. The dots are live values the overlay
//! draws, so a playing note builds no tile again.

use super::{FaceLayout, FaceValue, Picture};
use crate::controls::{knob_centre, live_dashes};
use crate::scene::{ModuleView, ROW, WidgetViewKind};
use crate::trace::Segment;
use kudelma_style::{DARK, SignalRole, Style};
use kudelma_ui::paint::Shape;
use kudelma_ui_core::{Color, Point, Rect, Size};

/// The most dots a level curve has: one for each voice a cable carries.
pub const MAX_LEVELS: usize = 16;

/// The upright slices the area under the curve is drawn in: about one for
/// every two world units across, so the curve's line hides its steps.
const SLICES: usize = 40;

/// What a level curve draws beyond its set curve, which is the face's one
/// curve, on axes from 0 to 1.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LevelCurvePicture {
    /// The place up of a factor of 1, where the signal leaves as loud as it
    /// came.
    pub unity: f32,
    /// The curve that plays now, while a setting is modulated: drawn dashed
    /// over the set one, and the dots stand on it. Empty draws none.
    pub live: Vec<[f32; 2]>,
}

impl LevelCurvePicture {
    /// Where a voice at `level` stands, on the curve that plays now: the live
    /// one while it is drawn, else `set`. Past level 1 the curve goes on as a
    /// straight line from 0, so the dot stays at the right edge and goes up
    /// by its true factor.
    pub fn place(&self, set: &[[f32; 2]], level: f32) -> [f32; 2] {
        let points = if self.live.is_empty() { set } else { &self.live };
        let x = level.clamp(0.0, 1.0);
        let after = points.partition_point(|point| point[0] < x);
        let y = match (after.checked_sub(1).and_then(|i| points.get(i)), points.get(after)) {
            (Some(a), Some(b)) if b[0] > a[0] => a[1] + (b[1] - a[1]) * (x - a[0]) / (b[0] - a[0]),
            (_, Some(point)) | (Some(point), None) => point[1],
            (None, None) => 0.0,
        };
        [x, y * level.max(1.0)]
    }
}

/// Each voice's level now, which the overlay draws. A fixed list, so it
/// stays a copy.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct LevelsLive {
    /// The level of each voice that has a dot, by voice number. `None` for a
    /// silent voice.
    pub levels: [Option<f32>; MAX_LEVELS],
}

/// Where the curve is drawn in its well `rect`: in from its edges by enough
/// that a dot at an end of the curve stays in the well.
pub(super) fn plot(rect: Rect) -> Rect {
    let [side, end] = DARK.faces.level_curve.inset;
    Rect::new(
        Point::new(rect.x + side, rect.y + end),
        Size::new((rect.width - 2.0 * side).max(0.0), (rect.height - 2.0 * end).max(0.0)),
    )
}

/// The still picture: the area under the set curve, the line at a factor of
/// 1, the set curve, and the curve that plays now, dashed.
pub(crate) fn build(
    layout: &FaceLayout,
    value: &FaceValue,
    picture: &LevelCurvePicture,
    style: &Style,
    out: &mut Picture<'_>,
) {
    let Some(set) = value.curves.first().map(|curve| curve.points.as_slice()) else {
        return;
    };
    let colour = style.signal(SignalRole::Audio);
    let floor = layout.at(0.0, 0.0).y;
    let still = LevelCurvePicture::default();
    let slice = layout.plot.width / SLICES as f32;
    // Each slice reaches under the next, so no seam shows between them.
    out.shapes.extend((0..SLICES).filter_map(|i| {
        let middle = (i as f32 + 0.5) / SLICES as f32;
        let [_, y] = still.place(set, middle);
        let top = layout.at(middle, y).y;
        (top < floor).then(|| {
            Shape::new(
                Rect::new(
                    Point::new(layout.plot.x + slice * i as f32, top),
                    Size::new(if i + 1 < SLICES { 2.0 * slice } else { slice }, floor - top),
                ),
                0.0,
                style.level_curve_fill(),
                Color::TRANSPARENT,
                0.0,
            )
        })
    }));
    let min_px = style.canvas.trace.min_px;
    out.lines.push(Segment::with_width(
        layout.at(0.0, picture.unity),
        layout.at(1.0, picture.unity),
        style.faces.grid,
        layout.area,
        style.faces.grid_width,
        min_px,
    ));
    let points = |curve: &[[f32; 2]]| -> Vec<Point> { curve.iter().map(|&[x, y]| layout.at(x, y)).collect() };
    let width = style.faces.curve.width;
    out.lines.extend(
        points(set)
            .windows(2)
            .map(|pair| Segment::with_width(pair[0], pair[1], colour, layout.area, width, min_px)),
    );
    let width = style.canvas.controls.live_shape_line;
    out.lines.extend(
        live_dashes(&points(&picture.live), style)
            .into_iter()
            .map(|(from, to)| Segment::with_width(from, to, style.roles.assignment, layout.area, width, min_px)),
    );
}

/// The live marks: a white dot for each voice that sounds, on the curve that
/// plays now, ringed in the well's colour. A later voice draws over an
/// earlier one.
pub(crate) fn marks(
    layout: &FaceLayout,
    value: &FaceValue,
    picture: &LevelCurvePicture,
    live: &LevelsLive,
    style: &Style,
) -> Vec<Shape> {
    let Some(set) = value.curves.first() else {
        return Vec::new();
    };
    let size = style.faces.level_curve.dot;
    live.levels
        .iter()
        .flatten()
        .map(|&level| {
            let [x, y] = picture.place(&set.points, level);
            let centre = layout.at(x, y);
            Shape::new(
                Rect::new(
                    Point::new(centre.x - size * 0.5, centre.y - size * 0.5),
                    Size::new(size, size),
                ),
                size * 0.5,
                style.faces.now,
                style.surfaces.face_well,
                style.faces.contour.dot_edge,
            )
        })
        .collect()
}

impl ModuleView {
    /// The place of the level curve beside input `port`: in the half of its
    /// row that has no port, `faces.level_curve.edge` from the tile's edge.
    /// It goes on under the row to `faces.level_curve.clear` over the range
    /// ring of the knob under it, and never reaches the port's own half,
    /// which is the port's pointer target (module-faces.md, The level curve
    /// in a port row).
    pub(crate) fn level_curve_bounds(&self, port: usize) -> Rect {
        let curve = &DARK.faces.level_curve;
        let row = self.port_row(false, port);
        let tile = self.bounds();
        let right = tile.x + tile.width - curve.edge;
        let left = (right - curve.width).max(row.x + row.width);
        let knob = &DARK.canvas.knob;
        let ring = knob.range_radius + knob.range_arc * 0.5;
        // The knobs that stand under it, by their rings.
        let bottom = (0..self.panel.widgets.len())
            .filter(|&i| matches!(self.panel.widgets[i].kind, WidgetViewKind::Knob { .. }))
            .filter_map(|i| Some(knob_centre(self.widget_bounds(i)?, &DARK)))
            .filter(|centre| centre.x + ring > left && centre.x - ring < right)
            .map(|centre| centre.y - ring - curve.clear)
            .fold(f32::INFINITY, f32::min);
        let bottom = if bottom.is_finite() { bottom } else { row.y + ROW };
        Rect::new(
            Point::new(left, row.y),
            Size::new((right - left).max(0.0), (bottom - row.y).max(0.0)),
        )
    }
}

#[cfg(test)]
mod tests;
