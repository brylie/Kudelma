//! A step grid's ring layout: where its cells go, and how they draw
//! (panel-widgets.md, Step grid, Layouts, Ring). A cell is a sector of its
//! lane's ring, so every picture and mark here is made of arcs.

use super::{GridAttribute, GridCell, GridData, GridPlace, GridView};
use crate::gpu::Arc as ArcShape;
use crate::scene::GRID;
use loom_style::Style;
use loom_ui::paint::Shape;
use loom_ui_core::{Color, Point, Rect, Size};
use std::f32::consts::{FRAC_PI_2, TAU};

/// How deep a ring's cells are, in canvas units, as loom-core's
/// `RING_CELL_DEPTH`: the 24 px target at 100% zoom.
const DEPTH: u32 = 24;
/// Between one ring's cells and the next ring's, as loom-core's `RING_GAP`:
/// room for the playing step's strip.
const GAP: u32 = 6;
/// The least radius of the hole in the middle, as loom-core's `RING_HOLE`:
/// it holds the names of four lanes.
const HOLE: u32 = 45;
/// The length each cell takes round the innermost ring's inner edge, as
/// loom-core's `RING_CELL_PITCH`: the target, and the gap beside it.
const PITCH: u32 = 27;
/// Past the first ring's cells to the grid's edge: the playing strip's room.
const MARGIN: u32 = 4;

/// A part of a ring: between two radii round `centre`, from one angle to
/// another, in radians clockwise from the top.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Sector {
    pub centre: Point,
    pub inner: f32,
    pub outer: f32,
    pub start: f32,
    pub sweep: f32,
}

impl Sector {
    /// The radius half way between its edges.
    pub fn middle(&self) -> f32 {
        (self.inner + self.outer) * 0.5
    }

    /// This sector, `by` smaller on every side. The ends move by `by` at
    /// the middle radius. Never turned inside out.
    pub fn trim(&self, by: f32) -> Self {
        let depth = by.min((self.outer - self.inner) * 0.5);
        let turn = (by / self.middle().max(f32::EPSILON)).min(self.sweep * 0.5);
        Self {
            inner: self.inner + depth,
            outer: self.outer - depth,
            start: self.start + turn,
            sweep: self.sweep - 2.0 * turn,
            ..*self
        }
    }

    /// Its strip `depth` deep along the middle of the ring.
    pub fn thin(&self, depth: f32) -> Self {
        let half = (depth * 0.5).min((self.outer - self.inner) * 0.5);
        let middle = self.middle();
        Self {
            inner: middle - half,
            outer: middle + half,
            ..*self
        }
    }

    /// It, filled.
    pub fn fill(&self, colour: Color) -> ArcShape {
        let depth = self.outer - self.inner;
        ArcShape::new(self.centre, self.middle(), depth, self.start, self.sweep, colour)
    }

    /// A line `width` wide inside its edge, with nothing drawn in the
    /// middle: its two curved edges, then its two ends.
    pub fn frame(&self, width: f32, colour: Color) -> [ArcShape; 4] {
        let width = width.min(self.outer - self.inner);
        let turn = (width / self.middle().max(f32::EPSILON)).min(self.sweep);
        let outside = Self {
            inner: self.outer - width,
            ..*self
        };
        let inside = Self {
            outer: self.inner + width,
            ..*self
        };
        let first = Self { sweep: turn, ..*self };
        let last = Self {
            start: self.start + self.sweep - turn,
            ..first
        };
        [outside, inside, first, last].map(|part| part.fill(colour))
    }

    /// The smallest upright box round it.
    pub fn bounds(&self) -> Rect {
        let at = |radius: f32, angle: f32| {
            Point::new(
                self.centre.x + radius * angle.sin(),
                self.centre.y - radius * angle.cos(),
            )
        };
        let end = self.start + self.sweep;
        let mut points = vec![
            at(self.inner, self.start),
            at(self.outer, self.start),
            at(self.inner, end),
            at(self.outer, end),
        ];
        // It reaches farthest where it crosses straight up, right, down, or
        // left of the centre.
        let mut quarter = (self.start / FRAC_PI_2).ceil();
        while quarter * FRAC_PI_2 <= end {
            points.push(at(self.outer, quarter * FRAC_PI_2));
            quarter += 1.0;
        }
        let (mut low, mut high) = (points[0], points[0]);
        for point in points {
            low = Point::new(low.x.min(point.x), low.y.min(point.y));
            high = Point::new(high.x.max(point.x), high.y.max(point.y));
        }
        Rect::new(low, Size::new(high.x - low.x, high.y - low.y))
    }
}

impl GridView {
    /// From a ring grid's centre to the inner edge of lane `lane`'s cells,
    /// in canvas units: the first lane outermost. The innermost ring is
    /// long enough for every cell to be a 24 px target at its inner edge,
    /// as loom-core's `GridSpec::ring_inner` says.
    pub fn ring_inner(&self, lane: usize) -> u32 {
        // The circle's length, 2πr, in thousandths so the sum stays whole.
        let innermost = (u32::from(self.across) * PITCH * 1000).div_ceil(6283).max(HOLE);
        let outside = self.lanes.len().saturating_sub(1).saturating_sub(lane) as u32;
        innermost + outside * (DEPTH + GAP)
    }

    /// Half the side of a ring grid's square, in grid units.
    pub(super) fn ring_half_units(&self) -> u8 {
        let reach = self.ring_inner(0) + DEPTH + MARGIN;
        u8::try_from(reach.div_ceil(GRID as u32)).unwrap_or(u8::MAX)
    }

    /// The centre of a ring grid whose top left corner is at `origin`.
    pub fn ring_centre(&self, origin: Point) -> Point {
        let half = f32::from(self.ring_half_units()) * GRID;
        Point::new(origin.x + half, origin.y + half)
    }

    /// The square round lane `lane`'s ring, on a ring grid whose top left
    /// corner is at `origin`: its cells' outer edges.
    pub fn ring_rect(&self, origin: Point, lane: usize) -> Rect {
        let centre = self.ring_centre(origin);
        let reach = (self.ring_inner(lane) + DEPTH) as f32;
        Rect::new(
            Point::new(centre.x - reach, centre.y - reach),
            Size::new(2.0 * reach, 2.0 * reach),
        )
    }

    /// Step `step` of lane `lane` on a ring grid at `origin`, with half the
    /// gap between steps, `inset`, taken off each end. The steps share the
    /// circle evenly, and the middle of step 0 is at the top.
    pub(crate) fn sector(&self, origin: Point, lane: usize, step: usize, inset: f32) -> Sector {
        let inner = self.ring_inner(lane) as f32;
        let outer = inner + DEPTH as f32;
        let each = TAU / f32::from(self.across.max(1));
        let trim = inset / ((inner + outer) * 0.5);
        Sector {
            centre: self.ring_centre(origin),
            inner,
            outer,
            start: (step as f32 - 0.5) * each + trim,
            sweep: each - 2.0 * trim,
        }
    }

    /// The step whose share of the circle holds `point`, on a ring grid at
    /// `origin`, however far the point is from the centre.
    pub(super) fn ring_step(&self, origin: Point, point: Point) -> usize {
        let centre = self.ring_centre(origin);
        let turn = (point.x - centre.x).atan2(centre.y - point.y).rem_euclid(TAU);
        let across = usize::from(self.across.max(1));
        (turn / TAU * across as f32).round() as usize % across
    }

    /// The lane whose ring holds `point`, on a ring grid at `origin`. A ring
    /// holds half the gap on either side of its cells, so there is no dead
    /// place between two rings.
    pub(super) fn ring_lane(&self, origin: Point, point: Point) -> Option<usize> {
        let from = point - self.ring_centre(origin);
        let (away, half) = (from.x.hypot(from.y), GAP as f32 * 0.5);
        (0..self.lanes.len()).find(|&lane| {
            let inner = self.ring_inner(lane) as f32;
            (inner - half..inner + DEPTH as f32 + half).contains(&away)
        })
    }
}

/// The cells of the ring grid `view` at `place`. A cell past its lane's
/// length is a thin strip in its own colour, not dimmed, since its on and
/// off can still be changed and must stay readable.
pub(super) fn cells(view: &GridView, data: &GridData, place: GridPlace, style: &Style) -> Vec<ArcShape> {
    let controls = &style.canvas.controls;
    let mut arcs = Vec::new();
    for (lane, cells) in data.lanes.iter().enumerate().take(view.lanes.len()) {
        for step in view.in_view(place, data, lane) {
            let whole = view.sector(place.origin, lane, step, controls.cell_inset);
            let body = if data.past_length(lane, step) {
                whole.thin(2.0 * controls.cell_strip)
            } else {
                whole
            };
            cell(cells[step], data.shows, body, style, &mut arcs);
        }
    }
    arcs
}

/// Adds one gate cell inside `body`, in the view `shows`, as a rows cell
/// draws: filled when on and a frame when off, or its attribute, filled on a
/// step that plays and outlined on one that does not. A chance reaches out
/// from the inner edge, and a repeat's segments follow each other round.
fn cell(cell: GridCell, shows: GridAttribute, body: Sector, style: &Style, arcs: &mut Vec<ArcShape>) {
    let controls = &style.canvas.controls;
    let value = style.roles.value;
    let frame = body.frame(controls.body_edge, style.surfaces.control_edge);
    let mark = |part: Sector, arcs: &mut Vec<ArcShape>| {
        if cell.on {
            arcs.push(part.fill(value));
        } else {
            arcs.extend(part.frame(controls.edge, value));
        }
    };
    if shows == GridAttribute::Value && cell.on {
        arcs.push(body.fill(value));
    } else {
        arcs.extend(frame);
    }
    if cell.on || !cell.shows_default(shows) {
        match shows {
            GridAttribute::Chance => {
                let depth = body.outer - body.inner;
                let high = (depth * cell.chance.clamp(0.0, 1.0)).max(controls.edge).min(depth);
                let outer = body.inner + high;
                mark(Sector { outer, ..body }, arcs);
            }
            GridAttribute::Repeat => {
                let parts = f32::from(cell.repeat.clamp(1, crate::MOST_REPEAT));
                let gap = controls.cell_segment_gap / body.middle();
                let sweep = (body.sweep - gap * (parts - 1.0)) / parts;
                for part in 0..parts as u8 {
                    let start = body.start + f32::from(part) * (sweep + gap);
                    mark(Sector { start, sweep, ..body }, arcs);
                }
            }
            GridAttribute::Accent if cell.accent => mark(body, arcs),
            _ => {}
        }
    }
    if !cell.on && cell.hides_attributes(shows) {
        // The tick, in the outer corner at the cell's end: the corner a rows
        // cell has at its top right.
        let inside = body.trim(controls.body_edge);
        let side = (controls.cell_tick_side + 2.0 * controls.edge).min(inside.outer - inside.inner);
        let sweep = (side / inside.middle()).min(inside.sweep);
        let band = Sector {
            inner: inside.outer - side,
            start: inside.start + inside.sweep - sweep,
            sweep,
            ..inside
        };
        arcs.push(band.fill(style.surfaces.tile));
        arcs.push(band.trim(controls.edge).fill(controls.cell_tick));
    }
}

/// The pointer in the hole that marks step 1, a little inside the innermost
/// ring, pointing up at it.
pub(super) fn first_step(view: &GridView, origin: Point, style: &Style) -> Vec<Shape> {
    let controls = &style.canvas.controls;
    let size = controls.ring_pointer;
    let centre = view.ring_centre(origin);
    let innermost = view.ring_inner(view.lanes.len().saturating_sub(1)) as f32;
    let at = innermost - controls.ring_pointer_gap - size[1] * 0.5;
    crate::controls::wedge(
        Point::new(centre.x, centre.y - at),
        crate::controls::Pointing::Up,
        size,
        style,
    )
}

/// The playing step's mark on `cell`: a strip along its outer edge, then the
/// outline joined to it, with a band of tile colour inside, so the outline
/// touches the tile alone on a filled cell too. `px` is one screen pixel in
/// world units.
pub(crate) fn playing(cell: Sector, px: f32, style: &Style) -> Vec<ArcShape> {
    let controls = &style.canvas.controls;
    let colour = style.roles.light_on;
    let (width, band) = (controls.playing_width * px, controls.edge * px);
    let strip = Sector {
        inner: cell.outer - width.min(cell.outer - cell.inner),
        outer: cell.outer + controls.cell_strip,
        ..cell
    };
    let mut arcs = cell.frame(width + band, style.surfaces.tile).to_vec();
    arcs.extend(cell.frame(width, colour));
    arcs.push(strip.fill(colour));
    arcs
}
