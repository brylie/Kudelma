//! Where a filter starts to sing (module-faces.md, Where a filter starts to
//! sing): a white mark that points at the curve's peak while it sings, and, while a
//! player is in the picture, a tick on the graph's left edge at the height of
//! the handle where it starts to, with its word.

use super::taps::Side;
use super::{FaceLayout, FaceValue};
use crate::controls::{Pointing, wedge_in};
use kudelma_style::{DARK, Style};
use kudelma_ui::paint::Shape;
use kudelma_ui_core::{Color, Point, Rect, Size};

/// The word at the tick.
const WORD: &str = "sings";

/// The tick at the height singing starts.
pub(crate) fn tick(layout: &FaceLayout, value: &FaceValue, style: &Style) -> Option<Shape> {
    let from = layout.at(0.0, value.sings?);
    let width = style.canvas.controls.live_shape_line;
    let rect = Rect::new(
        Point::new(from.x, from.y - width * 0.5),
        Size::new(style.faces.sings.tick, width),
    );
    Some(Shape::new(rect, 0.0, style.surfaces.text_dim, Color::TRANSPARENT, 0.0))
}

/// The word right of the tick, level with it.
pub(crate) fn label<'a>(layout: &FaceLayout, value: &'a FaceValue) -> Option<(&'a str, Point, Side)> {
    let look = DARK.faces.sings;
    let at = layout.at(0.0, value.sings?);
    let x = at.x + look.tick + DARK.chrome.space.gap;
    // Level with the tick, and never over the face's edge.
    let half = crate::tile_text::LABEL_SIZE * 0.5;
    let y = at.y.max(layout.area.y + half);
    Some((WORD, Point::new(x, y), Side::Start))
}

/// The white mark while it sings: over the peak of the curve in use, `live`
/// where something moves it and else the one that is set, pointing at it. *Why
/// over it:* the tip of a narrow peak is all there is to see of it.
pub(crate) fn mark(layout: &FaceLayout, value: &FaceValue, live: Option<&[[f32; 2]]>, style: &Style) -> Vec<Shape> {
    let curve = live.or_else(|| value.curves.first().map(|curve| curve.points.as_slice()));
    let peak = curve.and_then(|curve| curve.iter().max_by(|a, b| a[1].total_cmp(&b[1])));
    let Some(&[x, y]) = peak.filter(|_| layout.fits && value.singing.is_some()) else {
        return Vec::new();
    };
    let look = &style.faces.sings;
    let at = layout.at(x, y);
    let centre = Point::new(at.x, at.y - look.gap - look.mark[1] * 0.5);
    wedge_in(centre, Pointing::Down, look.mark, style.faces.now, style)
}

#[cfg(test)]
mod tests;
