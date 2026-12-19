//! A bar face: the beats of one bar as a row of cells, grouped as the time
//! signature counts them, that fill as the transport plays (module-faces.md,
//! The bar form). The cells' places are the still picture; the fills, the
//! white edge, and the words are live, drawn by the overlay and the paint
//! list, so a playing bar builds no tile again.

use super::FaceLayout;
use loom_style::Style;
use loom_ui::paint::Shape;
use loom_ui_core::{Color, Point, Rect, Size};

/// The still picture: one entry for each beat of the bar, true where a
/// group of the bar's pulses starts (clock.md, Signals derived from the
/// transport).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BarPicture {
    /// For each beat, whether it starts a group. The first always does.
    pub starts: Vec<bool>,
}

impl BarPicture {
    /// How many beats the bar has.
    pub fn beats(&self) -> usize {
        self.starts.len()
    }
}

/// Where the transport is in the bar, which the overlay draws. A copy, so
/// the frame budget keeps it as drawn.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct BarLive {
    /// The bar, from 1, as a musician counts.
    pub bar: u32,
    /// The beat now, from 0, at most the last cell.
    pub beat: usize,
    /// How far through the beat, from 0 up to 1.
    pub fill: f32,
    /// True while the transport runs: only then is the fill's edge white,
    /// since white marks what happens now (module-faces.md, rule 4).
    pub running: bool,
    /// True with reduced motion: the beat now is filled whole, its edge
    /// stands still at its right end, and the row moves only from beat to
    /// beat.
    pub whole: bool,
}

/// Each cell's place in `layout`'s plot, left to right: `faces.bar.cell`
/// high at the plot's top, across its width, `faces.bar.gap` apart and
/// `faces.bar.group_gap` between groups; both tight where the usual gaps
/// would leave a cell narrower than the gap.
pub fn cells(layout: &FaceLayout, picture: &BarPicture, style: &Style) -> Vec<Rect> {
    let bar = &style.faces.bar;
    let n = picture.beats();
    if n == 0 {
        return Vec::new();
    }
    let groups = picture.starts.iter().skip(1).filter(|&&s| s).count();
    let inner = n - 1 - groups;
    let plot = layout.plot;
    let width_with =
        |gap: f32, group_gap: f32| (plot.width - inner as f32 * gap - groups as f32 * group_gap) / n as f32;
    let (mut gap, mut group_gap) = (bar.gap, bar.group_gap);
    let mut width = width_with(gap, group_gap);
    if width < gap {
        (gap, group_gap) = (bar.tight_gap, bar.tight_group_gap);
        width = width_with(gap, group_gap);
    }
    let width = width.max(0.0);
    let height = bar.cell.min(plot.height);
    let mut x = plot.x;
    picture
        .starts
        .iter()
        .enumerate()
        .map(|(i, &starts)| {
            if i > 0 {
                x += if starts { group_gap } else { gap };
            }
            let cell = Rect::new(Point::new(x, plot.y), Size::new(width, height));
            x += width;
            cell
        })
        .collect()
}

/// The corner radius of a cell: a small rounding, as a slot's.
fn radius(style: &Style) -> f32 {
    style.canvas.controls.track_radius
}

/// The still picture: every cell as a beat to come, in the slot colour.
pub(crate) fn build(layout: &FaceLayout, picture: &BarPicture, style: &Style, shapes: &mut Vec<Shape>) {
    let r = radius(style);
    shapes.extend(
        cells(layout, picture, style)
            .into_iter()
            .map(|cell| Shape::new(cell, r, style.surfaces.slot, Color::TRANSPARENT, 0.0)),
    );
}

/// The live marks: the beats played in this bar filled in the past tone,
/// the beat now filled from the left in the now tone, and the white edge
/// where its fill ends while the transport runs.
pub(crate) fn marks(layout: &FaceLayout, picture: &BarPicture, live: &BarLive, style: &Style) -> Vec<Shape> {
    let bar = &style.faces.bar;
    let r = radius(style);
    let cells = cells(layout, picture, style);
    let Some(last) = cells.len().checked_sub(1) else {
        return Vec::new();
    };
    let beat = live.beat.min(last);
    let mut shapes: Vec<Shape> = cells[..beat]
        .iter()
        .map(|&cell| Shape::new(cell, r, bar.past, Color::TRANSPARENT, 0.0))
        .collect();
    let cell = cells[beat];
    let fill = if live.whole { 1.0 } else { live.fill.clamp(0.0, 1.0) };
    let width = cell.width * fill;
    if width > 0.0 {
        let filled = Rect::new(Point::new(cell.x, cell.y), Size::new(width, cell.height));
        shapes.push(Shape::new(filled, r.min(width * 0.5), bar.now, Color::TRANSPARENT, 0.0));
    }
    // With reduced motion the edge stands still at the cell's right end,
    // so the beat now is told by white, not by the small step from the past
    // tone to the now tone (module designer, 2026-12-19).
    if live.running {
        let edge = bar.edge.min(cell.width);
        let x = (cell.x + width - edge * 0.5).clamp(cell.x, cell.x + cell.width - edge);
        let line = Rect::new(Point::new(x, cell.y), Size::new(edge, cell.height));
        shapes.push(Shape::new(line, 0.0, style.faces.now, Color::TRANSPARENT, 0.0));
    }
    shapes
}

/// The words under the row: "Bar 12" at the left and "beat 3 of 4" at the
/// right, each with the point it stands at, on the row's middle line below
/// the cells.
pub fn words(layout: &FaceLayout, picture: &BarPicture, live: &BarLive, style: &Style) -> [(String, Point); 2] {
    let plot = layout.plot;
    let below = plot.y + style.faces.bar.cell.min(plot.height);
    let room = (plot.y + plot.height - below).max(0.0);
    let y = below + room * 0.5;
    let beats = picture.beats().max(1);
    let beat = live.beat.min(beats - 1) + 1;
    [
        (format!("Bar {}", live.bar), Point::new(plot.x, y)),
        (format!("beat {beat} of {beats}"), Point::new(plot.x + plot.width, y)),
    ]
}

#[cfg(test)]
mod tests;
