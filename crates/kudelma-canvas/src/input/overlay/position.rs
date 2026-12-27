//! A curve's live position, drawn over the scene every frame: a thin
//! upright line where the module reads the curve, and a ring where it
//! meets the curve's line, both in `faces.now` (panel-widgets.md, Curve,
//! Live position). The overlay draws it, so a new position builds no
//! picture (rule 7).

use super::marks;
use crate::curve_view::{CurveData, CurveLayout};
use crate::input::{CanvasInput, CanvasModel, Overlay};
use kudelma_ui::paint::Shape;
use kudelma_ui_core::{Color, Point, Rect, Size};

/// Where a module reads its curve now, and the curve it plays.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurveNow {
    /// The place across, from 0 to 1.
    pub x: f32,
    /// The amount of the drawn curve that plays, for a module with one.
    pub played: Option<PlayedNow>,
}

/// What a module plays at a place across, given the height of the drawn curve
/// at any place and the amount: the module's own function.
pub type PlaysCurve = fn(&dyn Fn(f32) -> f32, f32, f32) -> f32;

/// The amount of a drawn curve that plays now, and what it plays then.
#[derive(Debug, Clone, Copy)]
pub struct PlayedNow {
    /// The amount. At 1 the curve plays as drawn.
    pub amount: f32,
    /// What the module plays, by the function it plays with.
    pub plays: PlaysCurve,
}

impl PartialEq for PlayedNow {
    fn eq(&self, other: &Self) -> bool {
        self.amount == other.amount && std::ptr::fn_addr_eq(self.plays, other.plays)
    }
}

/// How near 1 an amount counts as 1. A reading may stop one step that shows
/// short of it, and the two lines would lie on each other.
const AS_DRAWN: f32 = 0.01;

impl PlayedNow {
    /// How high the curve that plays is at `x` across `data`.
    fn height(&self, data: &CurveData, x: f32) -> f32 {
        // The place 1 is the place 0 of a cycle, so the line ends just before.
        let drawn = |x: f32| data.height_at(x).unwrap_or(0.0);
        (self.plays)(&drawn, x.clamp(0.0, 1.0 - f32::EPSILON), self.amount).clamp(0.0, 1.0)
    }

    /// The curve that plays, as points from left to right: its pieces run
    /// between the places where the drawn line turns, counted from either
    /// end, since an amount may turn the curve half round.
    fn line(&self, data: &CurveData) -> Vec<[f32; 2]> {
        let mut places = Vec::with_capacity(data.line.len() * 2);
        for pair in data.line.windows(2) {
            let ([x, _], [next, _]) = (pair[0], pair[1]);
            places.extend([x, 1.0 - x]);
            // A jump: also the place just beside it, on each side.
            if next <= x {
                places.extend([x - JUMP, x + JUMP, 1.0 - x - JUMP, 1.0 - x + JUMP]);
            }
        }
        places.extend([0.0, 1.0]);
        places.retain(|x| (0.0..=1.0).contains(x));
        places.sort_by(f32::total_cmp);
        places.dedup();
        places.into_iter().map(|x| [x, self.height(data, x)]).collect()
    }
}

/// How far beside a jump its other height is read.
const JUMP: f32 = 1e-4;

#[cfg(test)]
mod tests;

/// The shapes that mark the live position `now` on the curve `data` laid out
/// by `layout`: the curve that plays, dashed in `dashes`, where it is not
/// the drawn one, the line across the curve's area, then the ring, on the
/// curve that plays.
pub(crate) fn shapes(
    data: &CurveData,
    layout: &CurveLayout,
    now: CurveNow,
    dashes: Color,
    style: &kudelma_style::Style,
) -> Vec<Shape> {
    let controls = &style.canvas.controls;
    let colour = style.faces.now;
    let area = layout.area();
    let x = now.x.clamp(0.0, 1.0);
    let width = controls.curve_now_width;
    let across = layout.to_world([x, 0.0]).x;
    let line = Rect::new(Point::new(across - width * 0.5, area.y), Size::new(width, area.height));
    let played = now.played.filter(|played| (played.amount - 1.0).abs() > AS_DRAWN);
    let mut shapes = Vec::new();
    if let Some(played) = played {
        let points: Vec<Point> = played.line(data).into_iter().map(|at| layout.to_world(at)).collect();
        shapes.extend(
            crate::controls::live_dashes(&points, style)
                .into_iter()
                .map(|(from, to)| marks::stroke(from, to, controls.live_shape_line, dashes)),
        );
    }
    shapes.push(Shape::new(line, 0.0, colour, Color::TRANSPARENT, 0.0));
    let height = played.map(|played| played.height(data, x));
    if let Some(y) = height.or_else(|| data.height_at(x)) {
        let at = layout.to_world([x, y]);
        let side = controls.curve_now_dot;
        let ring = Rect::new(Point::new(at.x - side * 0.5, at.y - side * 0.5), Size::new(side, side));
        shapes.push(marks::ring(ring, side * 0.5, width, colour));
    }
    shapes
}

/// The faint lines of a curve's snap grid laid out by `layout`, with
/// `divisions` even steps across and up: upright lines then level ones,
/// inside the curve's area, in the faces' decorative grid colour
/// (panel-widgets.md, Curve, Snap).
pub(crate) fn snap_lines(layout: &CurveLayout, divisions: [u16; 2], style: &kudelma_style::Style) -> Vec<Shape> {
    let width = style.faces.grid_width;
    let colour = style.faces.grid;
    let area = layout.area();
    let [across, up] = divisions.map(|n| n.max(1));
    let at = |step: u16, of: u16| f32::from(step) / f32::from(of);
    let upright = (1..across).map(|step| {
        let x = layout.to_world([at(step, across), 0.0]).x;
        Rect::new(Point::new(x - width * 0.5, area.y), Size::new(width, area.height))
    });
    let level = (1..up).map(|step| {
        let y = layout.to_world([0.0, at(step, up)]).y;
        Rect::new(Point::new(area.x, y - width * 0.5), Size::new(area.width, width))
    });
    upright
        .chain(level)
        .map(|line| Shape::new(line, 0.0, colour, Color::TRANSPARENT, 0.0))
        .collect()
}

impl CanvasModel<'_> {
    /// The snap grid of the curve whose point is being dragged, while Ctrl
    /// (Cmd) is held (panel-widgets.md, Curve, Snap).
    pub(in crate::input) fn snap_marks(&self, state: &CanvasInput, overlay: &mut Overlay) {
        let crate::input::Interaction::Curve {
            module,
            widget,
            drag: crate::input::curve_input::CurveDrag::Point { .. },
            ..
        } = state.interaction
        else {
            return;
        };
        if !state.modifiers.shortcut() {
            return;
        }
        if let Some((view, layout, _)) = self.curve_parts(module, widget) {
            overlay.shapes.extend(snap_lines(&layout, view.snap, self.style));
        }
    }

    /// Every curve's live position, at the Full and the Reduced step: a
    /// tile at header-and-jacks draws no curve (rule 9).
    pub(in crate::input) fn position_marks(&self, state: &CanvasInput, overlay: &mut Overlay) {
        let Some(values) = self.values else {
            return;
        };
        for ((module, widget), now) in values.curve_positions() {
            if self.scene.module(module).is_none() || !self.steps(state).of(module).has_parts() {
                continue;
            }
            let Some((view, layout, data)) = self.curve_parts(module, widget) else {
                continue;
            };
            overlay
                .shapes
                .extend(shapes(data, &layout, now, view.line_colour(self.style), self.style));
        }
    }
}
