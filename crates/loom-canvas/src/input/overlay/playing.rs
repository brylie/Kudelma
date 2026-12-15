//! A step grid's playing step, drawn over the scene every frame: an outline
//! on each lane's playing cell and a filled marker above it in the marker
//! row, or one outline on the whole column when one display serves every
//! lane. A playing step out of view marks the scrollbar's arrow at that end
//! instead, and never scrolls the grid (panel-widgets.md, Step grid,
//! Playing step).

use super::marks;
use crate::controls::GridPlaying;
use crate::data_view::{GridData, GridPlace, GridView};
use crate::input::{CanvasInput, CanvasModel, Detail, Overlay};
use loom_ui::paint::Shape;
use loom_ui_core::{Color, Point, Rect, Size};

#[cfg(test)]
mod tests;

/// Where a playing step falls on a grid scrolled to `first`, `across` steps
/// wide.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Place {
    /// In view, at that step.
    Shown(usize),
    /// Left of the first column.
    Before,
    /// Right of the last column.
    After,
}

/// Where `step` of a lane that draws `drawn` steps falls on a grid
/// scrolled to `first`, `across` steps wide: `None` past the lane's
/// length, which draws no mark.
pub(crate) fn place_of(step: usize, drawn: usize, first: usize, across: usize) -> Option<Place> {
    if step >= drawn {
        return None;
    }
    Some(if step < first {
        Place::Before
    } else if step >= first + across {
        Place::After
    } else {
        Place::Shown(step)
    })
}

/// The shapes that mark `playing` on the grid `view` at `place` showing
/// `data`, with `px` one screen pixel in world units.
pub(crate) fn shapes(
    view: &GridView,
    data: &GridData,
    place: GridPlace,
    playing: &GridPlaying,
    px: f32,
    style: &loom_style::Style,
) -> Vec<Shape> {
    let controls = &style.canvas.controls;
    let colour = style.roles.light_on;
    // The outline, then a band of tile colour inside it, so the outline
    // touches the tile alone, on a filled cell too.
    let (width, band) = (controls.playing_width * px, controls.edge * px);
    let radius = controls.cell_radius;
    let tile = style.surfaces.tile;
    let outline = |rect: Rect| {
        [
            marks::ring(rect, radius, width, colour),
            marks::ring(rect.expand(-width), (radius - width).max(0.0), band, tile),
        ]
    };
    let across = usize::from(view.across);
    let mut shapes = Vec::new();
    let mut ends = [false; 2];
    // Each step in view, with the lanes that draw it there.
    let mut columns: Vec<(usize, Vec<usize>)> = Vec::new();
    let lanes = playing.steps.iter().enumerate().take(view.lanes.len());
    for (lane, step) in lanes {
        // A step past the length plays nothing, so it has no mark.
        let played = data.played(lane);
        match step.and_then(|step| place_of(step, played, place.first, across)) {
            Some(Place::Shown(step)) => {
                if !playing.column {
                    shapes.extend(outline(view.cell_rect(place, lane, step)));
                }
                match columns.iter_mut().find(|(at, _)| *at == step) {
                    Some((_, lanes)) => lanes.push(lane),
                    None => columns.push((step, vec![lane])),
                }
            }
            Some(Place::Before) => ends[0] = true,
            Some(Place::After) => ends[1] = true,
            None => {}
        }
    }
    if view.layout == crate::GridLayout::Ring {
        // Each ring marks its own step: the outline on the cell, and a dot
        // on the ring's outer edge, so lanes on different steps each show
        // theirs (panel-widgets.md, Step grid, Layouts).
        let centre = view.ring_centre(place.origin);
        let diameter = controls.playing_marker_height;
        for (step, lanes) in &columns {
            for &lane in lanes {
                let cell = view.cell_rect(place, lane, *step);
                if playing.column {
                    shapes.extend(outline(cell));
                }
                let middle = cell.center();
                let (dx, dy) = (middle.x - centre.x, middle.y - centre.y);
                let length = dx.hypot(dy).max(f32::EPSILON);
                let out = cell.width * 0.5 + controls.playing_marker_gap + diameter * 0.5;
                let dot = Point::new(middle.x + dx / length * out, middle.y + dy / length * out);
                let rect = Rect::new(
                    Point::new(dot.x - diameter * 0.5, dot.y - diameter * 0.5),
                    Size::new(diameter, diameter),
                );
                shapes.push(Shape::new(rect, diameter * 0.5, colour, Color::TRANSPARENT, 0.0));
            }
        }
        return shapes;
    }
    for (step, lanes) in &columns {
        let step = *step;
        let top = view.cell_rect(place, 0, step);
        if playing.column {
            // One outline for each run of lanes that draw the step, so a
            // shorter lane's empty place is never ringed.
            for run in runs(lanes) {
                let (first, last) = (view.cell_rect(place, run.0, step), view.cell_rect(place, run.1, step));
                let column = Rect::new(first.position(), Size::new(first.width, last.y + last.height - first.y));
                shapes.extend(outline(column));
            }
        }
        // The filled marker in the row above the lanes, so the step shows
        // by shape as well as by colour (rule 8).
        let size = Size::new(controls.playing_marker_width, controls.playing_marker_height);
        let marker = Rect::new(
            Point::new(
                top.center_x() - size.width * 0.5,
                top.y - controls.playing_marker_gap - size.height,
            ),
            size,
        );
        shapes.push(Shape::new(marker, radius, colour, Color::TRANSPARENT, 0.0));
    }
    // Out of view: the scrollbar's arrow at that end is ringed.
    let scroll = &style.chrome.scroll;
    if ends.contains(&true)
        && let Some(parts) = view.bar_parts(place, data, scroll.width, scroll.min_thumb)
    {
        for (end, rect) in [(ends[0], parts.back), (ends[1], parts.forward)] {
            if end {
                shapes.extend(outline(rect));
            }
        }
    }
    shapes
}

/// The runs of next-door lanes in `lanes`, which rise, as their first
/// and last lane.
fn runs(lanes: &[usize]) -> Vec<(usize, usize)> {
    let mut runs: Vec<(usize, usize)> = Vec::new();
    for &lane in lanes {
        match runs.last_mut() {
            Some(run) if run.1 + 1 == lane => run.1 = lane,
            _ => runs.push((lane, lane)),
        }
    }
    runs
}

impl CanvasModel<'_> {
    /// Every step grid's playing step, at the Full and the Reduced step:
    /// a tile at header-and-jacks draws no grid (rule 9).
    pub(in crate::input) fn playing_marks(&self, state: &CanvasInput, px: f32, overlay: &mut Overlay) {
        let Some(values) = self.values else {
            return;
        };
        // Only the grids that have a playing step, and of those only the
        // ones this scene draws: the Panel pane's has one tile.
        for ((module, widget), playing) in values.grids_playing() {
            if self.scene.module(module).is_none() || self.steps(state).of(module) == Detail::HeaderAndJacks {
                continue;
            }
            let Some((view, place, data)) = self.grid_parts(module, widget) else {
                continue;
            };
            overlay
                .shapes
                .extend(shapes(view, data, place, playing, px, self.style));
        }
    }
}
