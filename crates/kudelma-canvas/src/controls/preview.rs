//! The lines of a result preview: its shape, and the shape at the values in
//! use now (panel-widgets.md, Read-only shape preview).

use super::dashes;
use crate::scene::{GRID, SHAPE_ROWS};
use crate::trace::Segment;
use kudelma_style::Style;
use kudelma_ui_core::{Color, Point, Rect, Size};

/// A result preview's curve: one joined line through the samples, from 0
/// at the bottom of `plot` to 1 at the top, inside a 2-unit margin. Each
/// piece is an anti-aliased capsule, drawn like a scope trace, so the line
/// stays smooth at every zoom (#455).
pub(super) fn preview_line<'a>(
    plot: Rect,
    samples: &'a [f32],
    colour: Color,
    style: &Style,
) -> impl Iterator<Item = Segment> + use<'a> {
    let at = preview_points(plot, samples.len(), style);
    let (width, min_px) = (style.canvas.controls.preview_line, style.canvas.trace.min_px);
    samples
        .windows(2)
        .enumerate()
        .map(move |(i, pair)| Segment::with_width(at(i, pair[0]), at(i + 1, pair[1]), colour, plot, width, min_px))
}

/// A preview's shape at the live modulated values: a thin dashed line in
/// the assignment colour, on the same places as [`preview_line`]
/// (panel-widgets.md, Read-only shape preview).
pub(super) fn live_line(plot: Rect, samples: &[f32], style: &Style) -> impl Iterator<Item = Segment> + use<> {
    let at = preview_points(plot, samples.len(), style);
    let points: Vec<Point> = samples.iter().enumerate().map(|(i, &y)| at(i, y)).collect();
    let colour = style.roles.assignment;
    let (width, min_px) = (style.canvas.controls.live_shape_line, style.canvas.trace.min_px);
    dashes::dashes(&points, style.canvas.controls.live_shape_dash)
        .into_iter()
        .map(move |(from, to)| Segment::with_width(from, to, colour, plot, width, min_px))
}

/// A live shape's dashes along `points`, as a preview's live shape draws
/// them, for a face that draws one too (module-faces.md, The contour form).
pub(crate) fn live_dashes(points: &[Point], style: &Style) -> Vec<(Point, Point)> {
    dashes::dashes(points, style.canvas.controls.live_shape_dash)
}

/// The box a preview draws in, in its widget's cell `rect`.
pub(super) fn preview_plot(rect: Rect, style: &Style) -> Rect {
    let controls = &style.canvas.controls;
    let side = controls.box_inset[0];
    Rect::new(
        Point::new(rect.x + side, rect.y),
        Size::new(rect.width - 2.0 * side, rect.height - 2.0 * controls.box_below),
    )
}

/// Where sample `i` of `count` at height `y` lies in a preview's `plot`.
fn preview_points(plot: Rect, count: usize, style: &Style) -> impl Fn(usize, f32) -> Point + use<> {
    let last = count.saturating_sub(1).max(1) as f32;
    let inset = style.canvas.controls.preview_inset;
    move |i, y| {
        Point::new(
            plot.x + inset + (plot.width - 2.0 * inset) * i as f32 / last,
            plot.y + inset + (plot.height - 2.0 * inset) * (1.0 - y.clamp(0.0, 1.0)),
        )
    }
}

/// How far apart, in world units, the farthest two samples of two shapes are
/// drawn in a preview: what a player could see of the difference.
pub fn preview_distance(a: &[f32], b: &[f32], style: &Style) -> f32 {
    let cell = Rect::new(Point::new(0.0, 0.0), Size::new(GRID, f32::from(SHAPE_ROWS) * GRID));
    let travel = preview_plot(cell, style).height - 2.0 * style.canvas.controls.preview_inset;
    let farthest = a.iter().zip(b).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
    farthest * travel
}
