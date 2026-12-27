//! The bars of a span: a box for each bar in one row, filled as it plays
//! (module-faces.md, The bars of a span). Past [`MOST`] bars the boxes close
//! up into one, filled from the left, with a tick at every fourth bar.

use super::{BarLive, BarPicture, cells, place_of, radius};
use crate::face::{FaceLayout, HandlePlace};
use kudelma_style::Style;
use kudelma_ui::paint::Shape;
use kudelma_ui_core::{Color, Point, Rect, Size};

/// The most bars that have a box each: more are too narrow to count.
pub const MOST: usize = BarPicture::ROW;

/// What a span does now.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SpanNow {
    /// It plays, or stands with the transport.
    #[default]
    Plays,
    /// It waits for its start.
    Waits,
    /// It ran once, and is over.
    Done,
}

/// The one box of a span with too many bars to count: as wide as the plot.
fn closed(layout: &FaceLayout, style: &Style) -> Rect {
    let plot = layout.plot;
    Rect::new(
        Point::new(plot.x, plot.y),
        Size::new(plot.width, style.faces.bar.cell.min(plot.height)),
    )
}

/// The boxes: one for each bar, or one for all of them.
fn boxes(layout: &FaceLayout, picture: &BarPicture, style: &Style) -> Vec<Rect> {
    if picture.beats() > MOST {
        vec![closed(layout, style)]
    } else {
        cells(layout, picture, style)
    }
}

/// A line down `across`, `width` wide, with its middle at `x` and inside it.
fn upright(across: Rect, x: f32, width: f32, colour: Color) -> Shape {
    let x = (x - width * 0.5).clamp(across.x, (across.x + across.width - width).max(across.x));
    let line = Rect::new(Point::new(x, across.y), Size::new(width, across.height));
    Shape::new(line, 0.0, colour, Color::TRANSPARENT, 0.0)
}

/// Where the handle for the number of bars stands: at the end of the first
/// box, half way up. Not shown past [`MOST`] bars.
pub fn first_end(layout: &FaceLayout, bars: usize, style: &Style) -> HandlePlace {
    let first = cells(layout, &BarPicture::span(bars), style).first().copied();
    first
        .filter(|_| bars <= MOST)
        .map(|cell| place_of(layout, Point::new(cell.x + cell.width, cell.center_y())))
        .unwrap_or_default()
}

/// The still picture: every box hollow, as a bar to come, and the ticks.
pub(super) fn build(layout: &FaceLayout, picture: &BarPicture, style: &Style, shapes: &mut Vec<Shape>) {
    let hair = style.chrome.space.hair;
    let edge = style.roles.phase;
    let boxes = boxes(layout, picture, style);
    shapes.extend(
        boxes
            .iter()
            .map(|&cell| Shape::new(cell, radius(style), style.surfaces.slot, edge, hair)),
    );
    if picture.beats() > MOST {
        let across = closed(layout, style);
        let bar = across.width / picture.beats() as f32;
        let ticks = (1..picture.beats()).filter(|bar| bar % 4 == 0);
        shapes.extend(ticks.map(|n| upright(across, across.x + n as f32 * bar, hair, edge)));
    }
}

/// The ticks at every fourth bar over the filled part of the closed box
/// `across`, up to bar `to` of `beats`.
fn dark_ticks(across: Rect, to: usize, beats: usize, style: &Style) -> impl Iterator<Item = Shape> {
    let every = across.width / beats as f32;
    let (hair, dark) = (style.chrome.space.hair, style.surfaces.slot);
    let ticks = (1..=to).filter(|n| n % 4 == 0);
    ticks.map(move |n| upright(across, across.x + n as f32 * every, hair, dark))
}

/// The live marks: the bars that have played filled, and the bar that plays:
/// white where it is narrow, and else filled from the left up to a white
/// line. Nothing is white while the transport stands. A span that is over is
/// filled, with an end mark after it.
pub(super) fn marks(layout: &FaceLayout, picture: &BarPicture, live: &BarLive, style: &Style) -> Vec<Shape> {
    let bar = &style.faces.bar;
    let phase = style.roles.phase;
    let fill = |rect: Rect, colour| {
        let radius = radius(style).min(rect.width * 0.5);
        Shape::new(rect, radius, colour, Color::TRANSPARENT, 0.0)
    };
    let to = |cell: Rect, share: f32| Rect::new(Point::new(cell.x, cell.y), Size::new(cell.width * share, cell.height));
    let boxes = boxes(layout, picture, style);
    let Some(&last) = boxes.last() else {
        return Vec::new();
    };
    match live.span {
        SpanNow::Waits => return Vec::new(),
        SpanNow::Done => {
            let mut shapes: Vec<Shape> = boxes.iter().map(|&cell| fill(cell, phase)).collect();
            let after = Rect::new(
                Point::new(last.x + last.width + bar.edge, last.y),
                Size::new(bar.edge, last.height),
            );
            // Not white, which says that something plays now.
            shapes.push(Shape::new(after, 0.0, style.roles.phase_text, Color::TRANSPARENT, 0.0));
            if picture.beats() > MOST {
                shapes.extend(dark_ticks(last, picture.beats() - 1, picture.beats(), style));
            }
            return shapes;
        }
        SpanNow::Plays => {}
    }
    let share = if live.whole { 1.0 } else { live.fill.clamp(0.0, 1.0) };
    if picture.beats() > MOST {
        let beats = picture.beats() as f32;
        let share = (live.beat as f32 + share).min(beats) / beats;
        let mut shapes = vec![fill(to(last, share), phase)];
        // The ticks stand over the fill, dark, so its bars can be counted.
        shapes.extend(dark_ticks(last, live.beat, picture.beats(), style));
        if live.running {
            shapes.push(upright(last, last.x + share * last.width, bar.edge, style.faces.now));
        }
        return shapes;
    }
    let now = live.beat.min(boxes.len() - 1);
    let mut shapes: Vec<Shape> = boxes[..now].iter().map(|&cell| fill(cell, phase)).collect();
    let cell = boxes[now];
    if live.running && cell.width < bar.wide {
        shapes.push(fill(cell, style.faces.now));
        return shapes;
    }
    if share > 0.0 {
        shapes.push(fill(to(cell, share), phase));
    }
    if live.running {
        shapes.push(upright(cell, cell.x + share * cell.width, bar.edge, style.faces.now));
    }
    shapes
}

/// The words under the row: "Bar 3 of 8", "Stopped at bar 3 of 8", "Waiting
/// for Start", or "Done".
pub fn words(live: &BarLive) -> String {
    match live.span {
        SpanNow::Waits => "Waiting for Start".to_string(),
        SpanNow::Done => "Done".to_string(),
        SpanNow::Plays if live.running => format!("Bar {} of {}", live.bar, live.count),
        SpanNow::Plays => format!("Stopped at bar {} of {}", live.bar, live.count),
    }
}

#[cfg(test)]
mod tests;
