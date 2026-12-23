//! A crossing grid's words (panel-widgets.md, Crossing grid): the outputs
//! over the columns, the inputs beside the rows, and each crossing's level
//! in whole dB, or "M" while it is muted.

use super::{CanvasModel, one_line};
use crate::controls::PanelValues;
use crate::crossings::{HEADING_COLUMNS, cell_rect, strip};
use crate::scene::{GRID, ModuleView, WidgetViewKind};
use loom_ui::paint::{Align, TextPainter};
use loom_ui_core::{Point, Rect};

/// What a muted crossing's strip shows in place of its number.
const MUTED: &str = "M";

impl CanvasModel<'_> {
    /// Paints the words of each crossing grid on `module`: its headings
    /// and each cell's number, or "M" while muted, in the cell its rotation
    /// puts it in. A silent cell that is not muted has none: its dot says
    /// it.
    pub(super) fn paint_crossing_words(
        &self,
        (module, values): (&ModuleView, &PanelValues),
        (zoom, clip): (f32, Rect),
        to_screen: &dyn Fn(Point) -> Point,
        painter: &mut dyn TextPainter,
    ) {
        let style = self.style;
        let (small, body) = (style.type_scale.small * zoom, style.type_scale.body * zoom);
        for (index, widget) in module.panel.widgets.iter().enumerate() {
            let WidgetViewKind::Crossings(view) = &widget.kind else {
                continue;
            };
            let Some(rect) = module.widget_bounds(index) else {
                continue;
            };
            for (column, name) in view.columns.iter().enumerate() {
                let cell = cell_rect(rect, view, view.cell(0, column), style);
                let anchor = Point::new(cell.center_x(), rect.y + GRID * 0.5);
                let width = cell.width + style.canvas.controls.crossing_gap;
                let run = one_line(
                    name,
                    small,
                    width * zoom,
                    Align::Center,
                    to_screen(anchor),
                    style.surfaces.text,
                    clip,
                );
                painter.text(&run);
            }
            for (row, name) in view.rows.iter().enumerate() {
                let cell = cell_rect(rect, view, view.cell(row, 0), style);
                let inset = style.canvas.controls.crossing_heading_inset;
                let anchor = Point::new(rect.x + inset, cell.center_y());
                let width = f32::from(HEADING_COLUMNS) * GRID - inset;
                let run = one_line(
                    name,
                    body,
                    width * zoom,
                    Align::Left,
                    to_screen(anchor),
                    style.surfaces.text,
                    clip,
                );
                painter.text(&run);
            }
            let Some(value) = values.get(module.id, index).and_then(|v| v.crossings.as_ref()) else {
                continue;
            };
            for (at, state) in value
                .cells
                .iter()
                .enumerate()
                .filter(|(_, state)| state.muted || !state.silent)
            {
                // The numbers are of the layout a fade reaches only.
                let room = strip(
                    cell_rect(rect, view, view.turned(at, value.turn.rotation), style),
                    style,
                );
                let (text, colour) = if state.muted {
                    (MUTED, style.surfaces.text_dim)
                } else {
                    (state.number.as_str(), style.surfaces.text)
                };
                let width = (room.width - 2.0 * crate::crossings::inset(style)) * zoom;
                painter.text(&one_line(
                    text,
                    small,
                    width,
                    Align::Center,
                    to_screen(room.center()),
                    colour,
                    clip,
                ));
            }
        }
    }
}
