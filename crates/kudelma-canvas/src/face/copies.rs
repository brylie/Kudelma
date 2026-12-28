//! The copies strip: a mark for each copy of a wave that plays, at its pitch
//! now, on an axis of cents from the oscillator's (module-faces.md, The copies
//! strip). The axis is the still picture; the marks are live, drawn by the
//! overlay, so the drift builds no tile again.

use super::FaceLayout;
use kudelma_style::{DARK, Style};
use kudelma_ui::paint::Shape;
use kudelma_ui_core::{Color, Point, Rect, Size};

/// The most copies a strip shows.
pub const MAX_COPY_MARKS: usize = 8;

/// The ticks on each side of the pitch, in cents.
const TICKS: [f32; 3] = [10.0, 50.0, 100.0];

/// The numbers under the axis, in cents, right of the pitch only: the left
/// side is the same.
const NUMBERS: [f32; 3] = [0.0, 10.0, 100.0];

/// Where the axis bends, in cents: nearly even under it, and closer and closer
/// past it.
const BEND: f32 = 10.0;

/// The end of the axis, in cents: the widest detune and the widest drift
/// together.
const END: f32 = 120.0;

/// One copy as it plays now.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct CopyMark {
    /// Its distance from the pitch, in cents.
    pub cents: f32,
    /// How far it is in, from 0, not heard, to 1.
    pub level: f32,
}

/// What a strip shows now, which the overlay draws: each copy's mark, those
/// not heard at a level of 0.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct CopiesLive {
    /// The marks, in the order the copies come in.
    pub marks: [CopyMark; MAX_COPY_MARKS],
}

/// Where `cents` stands along the axis, from 0 at its left end to 1 at its
/// right: the pitch in the middle, and the axis bent by a logarithm to each
/// side, so 5 cents and 100 can both be read.
pub fn place(cents: f32) -> f32 {
    let from_middle = (cents.abs() / BEND).ln_1p() / (END / BEND).ln_1p();
    (0.5 + 0.5 * from_middle.copysign(cents)).clamp(0.0, 1.0)
}

/// The plot of a strip in `rect`: as wide as the axis, and as high as the line
/// at the pitch, with the numbers' row under it.
pub(super) fn plot(rect: Rect) -> Rect {
    let look = &DARK.faces.copies;
    Rect::new(
        Point::new(rect.x + look.pad, rect.y + look.top),
        Size::new((rect.width - 2.0 * look.pad).max(0.0), look.pitch),
    )
}

/// An upright bar on the axis at `x`, `width` by `height`.
fn upright(layout: &FaceLayout, x: f32, [width, height]: [f32; 2], colour: Color) -> Shape {
    let at = layout.at(x, 0.5);
    Shape::new(
        Rect::new(
            Point::new(at.x - width * 0.5, at.y - height * 0.5),
            Size::new(width, height),
        ),
        0.0,
        colour,
        Color::TRANSPARENT,
        0.0,
    )
}

/// The still picture: the axis, its ticks, and the longer line at the pitch.
pub(crate) fn build(layout: &FaceLayout, style: &Style, shapes: &mut Vec<Shape>) {
    let look = &style.faces.copies;
    let axis = &style.faces.line;
    let left = layout.at(0.0, 0.5);
    shapes.push(Shape::new(
        Rect::new(
            Point::new(left.x, left.y - axis.axis_width * 0.5),
            Size::new(layout.plot.width, axis.axis_width),
        ),
        0.0,
        axis.axis,
        Color::TRANSPARENT,
        0.0,
    ));
    for cents in TICKS.into_iter().flat_map(|cents| [-cents, cents]) {
        shapes.push(upright(layout, place(cents), [axis.axis_width, look.tick], axis.axis));
    }
    let line = [axis.axis_width, look.pitch];
    shapes.push(upright(layout, place(0.0), line, style.surfaces.text_dim));
}

/// The marks: a bar for each copy that is heard, as high as its level.
pub(crate) fn marks(layout: &FaceLayout, live: &CopiesLive, style: &Style) -> Vec<Shape> {
    let look = &style.faces.copies;
    live.marks
        .iter()
        .filter(|mark| mark.level > 0.0)
        .map(|mark| {
            let height = (mark.level.min(1.0) * look.mark).max(look.least);
            upright(layout, place(mark.cents), [look.line, height], style.roles.audio)
        })
        .collect()
}

/// The numbers under the axis, each with the middle of its place, and the
/// left end of their row, for "voice 1".
pub(crate) fn numbers(layout: &FaceLayout) -> ([(String, Point); 3], Point) {
    let area = layout.area;
    let foot = layout.plot.y + layout.plot.height;
    let y = (foot + area.y + area.height) * 0.5;
    let number = |cents: f32| (format!("{cents}"), Point::new(layout.at(place(cents), 0.5).x, y));
    (NUMBERS.map(number), Point::new(area.x + DARK.faces.well.padding, y))
}

#[cfg(test)]
mod tests;
