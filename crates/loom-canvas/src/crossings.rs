//! The crossing grid's look (panel-widgets.md, Crossing grid): rows of
//! inputs, columns of outputs, and in each cell a crossing's level line,
//! its level in whole dB, and its mute.

use crate::scene::GRID;
use loom_style::Style;
use loom_ui::paint::Shape;
use loom_ui_core::{Color, Point, Rect, Size};

/// Grid units of the row headings' column, on the left.
pub const HEADING_COLUMNS: u8 = 3;

/// Grid units of the column headings' row, on top.
pub const HEADING_ROWS: u8 = 1;

/// What a crossing grid shows that does not change while it plays: its
/// size, its headings, and the name of each crossing.
#[derive(Debug, Clone, PartialEq)]
pub struct CrossingsView {
    /// Width and height in grid units.
    pub size: (u8, u8),
    /// The row headings, the inputs' labels, from the top.
    pub rows: Vec<String>,
    /// The column headings, the outputs' labels, from the left.
    pub columns: Vec<String>,
    /// Each crossing's name, row by row, as "In 1 to out 2": its level's
    /// label.
    pub names: Vec<String>,
}

impl CrossingsView {
    /// How many cells it has.
    pub fn cells(&self) -> usize {
        self.rows.len() * self.columns.len()
    }

    /// The row and the column of cell `cell`, both from 0.
    pub fn place(&self, cell: usize) -> (usize, usize) {
        let across = self.columns.len().max(1);
        (cell / across, cell % across)
    }

    /// The cell at row `row` and column `column`.
    pub fn cell(&self, row: usize, column: usize) -> usize {
        row * self.columns.len() + column
    }
}

/// One crossing's state, as the cell draws it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CrossingCell {
    /// The level's place on its own mapping, from 0 (its floor) to 1.
    pub position: f32,
    /// The level in whole dB, signed: "+6", "0", "−13".
    pub number: String,
    /// The level's own text, as its knob says it: "−12.5 dB".
    pub text: String,
    /// The level's value, in its parameter's units.
    pub value: f32,
    /// True while the crossing is muted.
    pub muted: bool,
    /// True for a level of exactly 0, silence: an empty cell.
    pub silent: bool,
    /// True while an assignment that is on moves the level.
    pub modulated: bool,
    /// The lowest and the highest places on the level's mapping that the
    /// assignments that are on reach, low first. `None` while they reach
    /// no range: the modulation bar then runs the whole level area.
    pub reach: Option<(f32, f32)>,
    /// The live level, as a place on its mapping, while an assignment
    /// that is on moves it: a mark across the modulation bar.
    pub live: Option<f32>,
    /// What passes the crossing now: the input's level times the
    /// crossing's gain at its set value, as a place on the level's own
    /// mapping. `None` draws no bar: an unpatched input, a muted crossing,
    /// or silence below the meter's floor.
    pub pass: Option<f32>,
}

/// The state of every crossing of a grid, row by row.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CrossingsValue {
    /// One for each cell.
    pub cells: Vec<CrossingCell>,
}

/// The area of cell `cell` of a grid drawn in `rect`: `crossing_cell`
/// square, `crossing_gap` from the next, centred in the room right of the
/// row headings and under the column headings.
pub fn cell_rect(rect: Rect, view: &CrossingsView, cell: usize, style: &Style) -> Rect {
    let controls = &style.canvas.controls;
    let (row, column) = view.place(cell);
    let pitch = controls.crossing_cell + controls.crossing_gap;
    let room = Rect::new(
        Point::new(
            rect.x + f32::from(HEADING_COLUMNS) * GRID,
            rect.y + f32::from(HEADING_ROWS) * GRID,
        ),
        Size::new(
            rect.width - f32::from(HEADING_COLUMNS) * GRID,
            rect.height - f32::from(HEADING_ROWS) * GRID,
        ),
    );
    let span = |count: usize| count as f32 * pitch - controls.crossing_gap;
    let left = room.x + (room.width - span(view.columns.len())) / 2.0;
    let top = room.y + (room.height - span(view.rows.len())) / 2.0;
    Rect::new(
        Point::new(left + column as f32 * pitch, top + row as f32 * pitch),
        Size::new(controls.crossing_cell, controls.crossing_cell),
    )
}

/// The cell under `point`, if any: a press between cells hits none.
pub fn cell_at(rect: Rect, view: &CrossingsView, point: Point, style: &Style) -> Option<usize> {
    (0..view.cells()).find(|&cell| cell_rect(rect, view, cell, style).contains(point))
}

/// The strip along the foot of a cell that holds its number.
pub fn strip(cell: Rect, style: &Style) -> Rect {
    let height = style.canvas.controls.crossing_strip;
    Rect::new(
        Point::new(cell.x, cell.y + cell.height - height),
        Size::new(cell.width, height),
    )
}

/// How far in from each side of a cell its level line stands, and its
/// number's room ends.
pub fn inset(style: &Style) -> f32 {
    style.canvas.controls.crossing_inset
}

/// The level line's centre height in a cell, for a level at `position` on
/// its mapping: the floor at the foot of the level area, over the strip,
/// and the top of the mapping `crossing_inset` under the cell's top, so the
/// line never reads as the cell's edge.
pub fn line_y(cell: Rect, position: f32, style: &Style) -> f32 {
    let half = style.canvas.controls.crossing_line / 2.0;
    let top = cell.y + inset(style) + half;
    let bottom = strip(cell, style).y - half;
    bottom - position.clamp(0.0, 1.0) * (bottom - top)
}

/// The shapes of a crossing grid drawn in `rect`: a sunk slot for each
/// cell, its level line (dashed and dim while muted), the dot of an empty
/// cell, and the darkening of a muted one. Its words are text in the paint
/// list, and a pressed cell's mark is in the overlay.
pub fn shapes(rect: Rect, view: &CrossingsView, value: Option<&crate::WidgetValue>, style: &Style) -> Vec<Shape> {
    let controls = &style.canvas.controls;
    let value = value.and_then(|value| value.crossings.as_ref());
    let mut shapes = Vec::new();
    for index in 0..view.cells() {
        let cell = cell_rect(rect, view, index, style);
        shapes.push(crate::controls::slot(cell, controls.cell_radius, style));
        let state = value.and_then(|value| value.cells.get(index));
        // Muted shows on a silent cell too, so a mute is never unseen.
        if state.is_some_and(|state| state.muted) {
            shapes.push(Shape::new(
                cell,
                controls.cell_radius,
                style.slot_silenced(),
                Color::TRANSPARENT,
                0.0,
            ));
        }
        if let Some(pass) = state.and_then(|state| state.pass) {
            shapes.push(pass_bar(cell, pass, style));
        }
        match state.filter(|state| !state.silent) {
            Some(state) => shapes.extend(level_line(cell, state, style)),
            None => shapes.push(crate::data_view::empty_dot(cell.center(), style)),
        }
        if let Some(state) = state.filter(|state| state.modulated) {
            shapes.extend(modulation_bar(cell, state, style));
        }
    }
    shapes
}

/// The bar of what passes a crossing now: in the audio colour at the slot
/// meter's alpha, rising from the top of the strip to `pass` on the level's
/// mapping, so it meets the line where the input is at full scale. It is
/// never lower than `crossing_pass_least`, and never enters the strip
/// (panel-widgets.md, Crossing grid).
fn pass_bar(cell: Rect, pass: f32, style: &Style) -> Shape {
    let controls = &style.canvas.controls;
    let bottom = strip(cell, style).y;
    let top = line_y(cell, pass, style).min(bottom - controls.crossing_pass_least);
    Shape::new(
        Rect::new(
            Point::new(cell.x + controls.crossing_pass_inset, top),
            Size::new(cell.width - 2.0 * controls.crossing_pass_inset, bottom - top),
        ),
        0.0,
        style.slot_meter(),
        Color::TRANSPARENT,
        0.0,
    )
}

/// A modulated crossing's mark, as a fader's bar (panel-widgets.md, rule
/// 3): a bar in the assignment colour up the left edge of its level area,
/// above the strip, from the lowest to the highest level the assignments
/// reach, or the whole area with no range, and a mark across it at the
/// live level (panel-widgets.md, Crossing grid).
fn modulation_bar(cell: Rect, state: &CrossingCell, style: &Style) -> Vec<Shape> {
    let controls = &style.canvas.controls;
    let left = cell.x + controls.crossing_modulation_inset;
    let (top, bottom) = match state.reach {
        Some((low, high)) => (line_y(cell, high, style), line_y(cell, low, style)),
        None => (
            cell.y + controls.crossing_modulation_inset,
            cell.y + cell.height - controls.crossing_strip,
        ),
    };
    let bar = |x: f32, y: f32, width: f32, height: f32| {
        Shape::new(
            Rect::new(Point::new(x, y), Size::new(width, height.max(0.0))),
            0.0,
            style.roles.assignment,
            Color::TRANSPARENT,
            0.0,
        )
    };
    let mut shapes = vec![bar(left, top, controls.crossing_modulation, bottom - top)];
    if let Some(live) = state.live {
        let thick = controls.crossing_line;
        let y = line_y(cell, live, style) - thick / 2.0;
        shapes.push(bar(left, y, controls.crossing_modulation_mark, thick));
    }
    shapes
}

/// A cell's level line: one bar across, or dashes (`crossing_dash`) in dim
/// text while the crossing is muted.
fn level_line(cell: Rect, state: &CrossingCell, style: &Style) -> Vec<Shape> {
    let [dash, space] = style.canvas.controls.crossing_dash;
    let thick = style.canvas.controls.crossing_line;
    let y = line_y(cell, state.position, style) - thick / 2.0;
    let (left, right) = (cell.x + inset(style), cell.x + cell.width - inset(style));
    let piece = |from: f32, to: f32, colour: Color| {
        Shape::new(
            Rect::new(Point::new(from, y), Size::new(to - from, thick)),
            0.0,
            colour,
            Color::TRANSPARENT,
            0.0,
        )
    };
    if !state.muted {
        return vec![piece(left, right, style.surfaces.text)];
    }
    let mut dashes = Vec::new();
    let mut from = left;
    while from < right {
        dashes.push(piece(from, (from + dash).min(right), style.surfaces.text_dim));
        from += dash + space;
    }
    dashes
}

#[cfg(test)]
mod tests;
