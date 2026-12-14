//! A curve's live position, drawn over the scene every frame: a thin
//! upright line where the module reads the curve, and a ring where it
//! meets the curve's line, both in `faces.now` (panel-widgets.md, Curve,
//! Live position). The overlay draws it, so a new position builds no
//! picture (rule 7).

use super::marks;
use crate::curve_view::{CurveData, CurveLayout};
use crate::input::{CanvasInput, CanvasModel, Detail, Overlay};
use loom_ui::paint::Shape;
use loom_ui_core::{Color, Point, Rect, Size};

#[cfg(test)]
mod tests;

/// The shapes that mark live position `x` on the curve `data` laid out by
/// `layout`: the line across the curve's area, then the ring.
pub(crate) fn shapes(data: &CurveData, layout: &CurveLayout, x: f32, style: &loom_style::Style) -> Vec<Shape> {
    let controls = &style.canvas.controls;
    let colour = style.faces.now;
    let area = layout.area();
    let x = x.clamp(0.0, 1.0);
    let width = controls.curve_now_width;
    let across = layout.to_world([x, 0.0]).x;
    let line = Rect::new(Point::new(across - width * 0.5, area.y), Size::new(width, area.height));
    let mut shapes = vec![Shape::new(line, 0.0, colour, Color::TRANSPARENT, 0.0)];
    if let Some(y) = data.height_at(x) {
        let at = layout.to_world([x, y]);
        let side = controls.curve_now_dot;
        let ring = Rect::new(Point::new(at.x - side * 0.5, at.y - side * 0.5), Size::new(side, side));
        shapes.push(marks::ring(ring, side * 0.5, width, colour));
    }
    shapes
}

impl CanvasModel<'_> {
    /// Every curve's live position, at the Full and the Reduced step: a
    /// tile at header-and-jacks draws no curve (rule 9).
    pub(in crate::input) fn position_marks(&self, state: &CanvasInput, overlay: &mut Overlay) {
        let Some(values) = self.values else {
            return;
        };
        for ((module, widget), x) in values.curve_positions() {
            if self.scene.module(module).is_none() || self.steps(state).of(module) == Detail::HeaderAndJacks {
                continue;
            }
            let Some((_, layout, data)) = self.curve_parts(module, widget) else {
                continue;
            };
            overlay.shapes.extend(shapes(data, &layout, x, self.style));
        }
    }
}
