//! The meter of a stereo sound's mid and side parts in the empty half of a
//! port's row: a well with two bars, each after its letter (module-faces.md,
//! The mid and side meter).

use super::{WidgetValue, port_meter, slot};
use kudelma_style::Style;
use kudelma_ui::paint::Shape;
use kudelma_ui_core::{Point, Rect, Size};

/// The letters of the two bars, from the top.
pub(crate) const LETTERS: [&str; 2] = ["M", "S"];

/// The well: as wide as the port row's meter with its light, in the row's
/// middle.
fn well(rect: Rect, style: &Style) -> Rect {
    let [width, height] = style.faces.parts_meter.well;
    Rect::new(
        Point::new(rect.x, rect.center_y() - height * 0.5),
        Size::new(width, height),
    )
}

/// The vertical middle of bar `index` and of its letter.
fn middle(rect: Rect, index: usize, style: &Style) -> f32 {
    rect.center_y() + (index as f32 - 0.5) * style.faces.parts_meter.pitch
}

/// The place of bar `index` when full, 0 for mid and 1 for side.
fn bar(rect: Rect, index: usize, style: &Style) -> Rect {
    let well = well(rect, style);
    let (meter, parts) = (&style.faces.port_meter, &style.faces.parts_meter);
    Rect::new(
        Point::new(well.x + parts.bars, middle(rect, index, style) - meter.bar * 0.5),
        Size::new(well.width - parts.bars - 2.0 * meter.inset, meter.bar),
    )
}

/// The centre of the letter of bar `index`, and its room.
pub(crate) fn letter(rect: Rect, index: usize, style: &Style) -> (Point, f32) {
    let room = style.faces.parts_meter.bars;
    (Point::new(rect.x + room * 0.5, middle(rect, index, style)), room)
}

/// The meter with its live `value`: mid as the left reading and side as the
/// right one. A sound with no side part leaves the second bar empty.
pub(super) fn shapes(rect: Rect, value: Option<&WidgetValue>, style: &Style) -> Vec<Shape> {
    let mut shapes = vec![slot(well(rect, style), style.faces.port_meter.radius, style)];
    if let Some(value) = value {
        // With no reading both bars are empty, as a missing right reading
        // would otherwise repeat the left one.
        let value = WidgetValue {
            right: value.right.or(Some((0.0, 0.0))),
            ..value.clone()
        };
        let places = [0, 1].map(|index| bar(rect, index, style));
        shapes.extend(port_meter::bars(places, &value, style));
    }
    shapes
}

#[cfg(test)]
mod tests;
