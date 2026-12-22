//! A lamp column: a cell beside each port of a routed group, lit for the
//! one in use now (module-faces.md, The lamp column). The face's area is
//! the column of those ports' rows, so each cell sits on its jack's row.
//! The unlit cells are the still picture; the fills are live, drawn by the
//! overlay, so a stepping column builds no tile again.

use super::{Archetype, FaceLayout};
use crate::controls::slot;
use crate::scene::{ModuleView, ROW, WidgetViewKind};
use loom_style::Style;
use loom_ui::paint::Shape;
use loom_ui_core::{Color, Point, Rect, Size};

/// The most cells a column has: a module routes at most eight ports.
pub const MAX_LAMPS: usize = 8;

/// The still picture: how many rows the column spans, and how many of them
/// have a cell, since a port past the module's count has none.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct LampPicture {
    /// The routed ports, one row each: the column's height.
    pub rows: usize,
    /// The ports in use, from the first: each has a cell.
    pub cells: usize,
}

/// How lit each cell is now, which the overlay draws. A copy, so the frame
/// budget keeps it as drawn.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct LampsLive {
    /// Each cell's fill, from 0, unlit, to 1, fully lit: the one in use is
    /// 1, and a fade lights two in part.
    pub fills: [f32; MAX_LAMPS],
    /// The cell in use now, which a fade moves toward; `None` while none
    /// is.
    pub now: Option<usize>,
}

impl LampsLive {
    /// The cells lit at all, from 0.
    pub fn lit(&self) -> impl Iterator<Item = usize> + '_ {
        self.fills.iter().enumerate().filter(|(_, f)| **f > 0.0).map(|(i, _)| i)
    }
}

/// Each cell's place in `layout`'s area, top to bottom: a square
/// `faces.lamp.cell` across, centred in its port's row, at most as large
/// as the row.
pub fn cells(layout: &FaceLayout, picture: &LampPicture, style: &Style) -> Vec<Rect> {
    places(layout, picture, picture.cells, style)
}

/// The places of the first `count` cells of the column, in use or not.
fn places(layout: &FaceLayout, picture: &LampPicture, count: usize, style: &Style) -> Vec<Rect> {
    let area = layout.area;
    let rows = picture.rows.max(1);
    let row = area.height / rows as f32;
    let side = style.faces.lamp.cell.min(row).min(area.width).max(0.0);
    (0..count.min(picture.rows))
        .map(|i| {
            let middle = Point::new(area.x + area.width * 0.5, area.y + row * (i as f32 + 0.5));
            Rect::new(
                Point::new(middle.x - side * 0.5, middle.y - side * 0.5),
                Size::new(side, side),
            )
        })
        .collect()
}

/// The corner radius of a cell: a slot's.
fn radius(style: &Style) -> f32 {
    style.canvas.controls.track_radius
}

/// The still picture: every cell in use as a sunk, unlit slot.
pub(crate) fn build(layout: &FaceLayout, picture: &LampPicture, style: &Style, shapes: &mut Vec<Shape>) {
    let r = radius(style);
    shapes.extend(
        cells(layout, picture, style)
            .into_iter()
            .map(|cell| slot(cell, r, style)),
    );
}

/// The live marks: each lit cell filled in the light colour by how lit it
/// is, over its slot. No white and no outline: a lamp takes the light
/// colours (module-faces.md, rule 4). A port past the count that is lit,
/// as when modulation raises the count, gets its lit cell in its row with
/// no slot under it, so the column never hides a port in use.
pub(crate) fn marks(layout: &FaceLayout, picture: &LampPicture, live: &LampsLive, style: &Style) -> Vec<Shape> {
    let r = radius(style);
    places(layout, picture, picture.rows, style)
        .into_iter()
        .zip(live.fills)
        .filter(|(_, fill)| *fill > 0.0)
        .map(|(cell, fill)| Shape::new(cell, r, style.lamp_fill(fill.min(1.0)), Color::TRANSPARENT, 0.0))
        .collect()
}

impl ModuleView {
    /// The tile's lamp column, if its face is one: which side it stands on,
    /// its first port, and how many ports it routes.
    pub fn lamp_column(&self) -> Option<(bool, usize, usize)> {
        self.panel.widgets.iter().find_map(|widget| match &widget.kind {
            WidgetViewKind::Face(face) => match face.archetype {
                Archetype::Lamps { outputs, first, rows } => Some((outputs, usize::from(first), usize::from(rows))),
                _ => None,
            },
            _ => None,
        })
    }

    /// True when port `index` on side `output` has a lamp cell in place of
    /// its label: it draws no name (module-faces.md, The lamp column).
    pub fn has_lamp(&self, output: bool, index: usize) -> bool {
        self.lamp_column()
            .is_some_and(|(side, first, rows)| side == output && (first..first + rows).contains(&index))
    }

    /// The lamp column's area: a cell wide, from the top of its first
    /// port's row down through its last, standing where those ports'
    /// labels start, so each cell is beside its jack.
    pub(crate) fn lamp_bounds(&self) -> Option<Rect> {
        let (output, first, rows) = self.lamp_column()?;
        let top = self.port_row(output, first);
        let side = loom_style::DARK.faces.lamp.cell;
        let start = self.label_start(output, first);
        let x = if output {
            self.output_position(first).x - start - side
        } else {
            self.input_position(first).x + start
        };
        Some(Rect::new(Point::new(x, top.y), Size::new(side, ROW * rows as f32)))
    }
}

#[cfg(test)]
mod tests;
