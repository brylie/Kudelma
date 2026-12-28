//! The overview's projection and pointer handling.

use super::*;
use bend::Bend;
use kudelma_ui::paint::{IconRun, Quad, Segment, TextPainter, VectorIcon};
use std::sync::Arc;

mod bend;
mod draw;

pub use bend::MapPlaces;
pub(super) use draw::Artwork;

/// What a line on the patch map stands for, which picks its colour from
/// the style: a cable, in its signal's colour, or a modulation assignment,
/// in the assignment colour, as the canvas draws its own (visual-system.md,
/// Jacks).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MapLineKind {
    /// A cable carrying this signal.
    Signal(kudelma_style::SignalRole),
    /// A modulation assignment: dashed while it is on, dotted while off.
    Assignment {
        /// Whether it affects its target.
        enabled: bool,
    },
}

impl MapLineKind {
    /// Its colour in `style`.
    pub fn colour(self, style: &Style) -> Color {
        match self {
            Self::Signal(role) => style.signal(role),
            Self::Assignment { .. } => style.roles.assignment,
        }
    }
}

/// A connection to draw between two miniature tiles.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MapLine {
    /// The source tile.
    pub from: u32,
    /// The target tile.
    pub to: u32,
    /// What the line is, and so its colour and its dash.
    pub kind: MapLineKind,
}

impl MapLine {
    /// Its repeating mark length in logical pixels, or zero for a solid
    /// line, from the style.
    pub fn dash(&self, style: &Style) -> f32 {
        match self.kind {
            MapLineKind::Signal(_) => 0.0,
            MapLineKind::Assignment { enabled: true } => style.canvas.map.dash,
            MapLineKind::Assignment { enabled: false } => style.canvas.map.off_dash,
        }
    }
}

/// Data for the overview, taken from the same structure as the outline.
#[derive(Debug, Default)]
pub struct MapGraph {
    /// One line per connected pair, plus the modulation lines.
    pub lines: Vec<MapLine>,
    /// Tiles in compiled feedback loops.
    pub loops: BTreeSet<u32>,
    /// Each tile's module's own icon, the one a far tile shows. A tile with
    /// none, such as an empty slot, is not here.
    pub icons: std::collections::BTreeMap<u32, kudelma_style::Icon>,
    /// How many times an icon was swapped for another choice's, so the
    /// artwork follows it.
    pub swaps: u64,
    /// Where the map places the tiles.
    pub places: MapPlaces,
}

/// How the overview is drawn and when it shows.
#[derive(Debug, Clone, Copy)]
pub struct MapView<'a> {
    /// The graph drawn over the tile rectangles.
    pub graph: &'a MapGraph,
    /// Revision of the connection and loop data.
    pub generation: u64,
    /// True to hide the map when the whole level is in view.
    pub auto: bool,
}

/// The map in the window: its area, and where it places the level.
#[derive(Debug, Clone)]
struct Projection {
    area: Rect,
    bend: Arc<Bend>,
}

impl MapView<'_> {
    /// Map bounds in the window, if its visibility rule is satisfied.
    pub fn bounds(&self, scene: &Scene, camera: Camera, canvas: Rect) -> Option<Rect> {
        let visible = camera.visible(canvas.size());
        if self.auto
            && scene.bounds().is_none_or(|world| {
                visible.x <= world.x
                    && visible.y <= world.y
                    && world.x + world.width <= visible.x + visible.width
                    && world.y + world.height <= visible.y + visible.height
            })
        {
            return None;
        }
        let size = self.graph.places.get(scene, canvas.size()).size;
        let place = Rect::new(
            Point::new(
                canvas.x + canvas.width - size.width - 6.0,
                canvas.y + canvas.height - size.height - 6.0,
            ),
            size,
        );
        (place.width > 8.0 && place.height > 8.0).then_some(place)
    }

    /// The map of the patch in its area.
    fn project(self, scene: &Scene, camera: Camera, canvas: Rect) -> Option<Projection> {
        let area = self.bounds(scene, camera, canvas)?;
        let bend = if scene.modules().is_empty() {
            Arc::new(Bend::plain(&[(0, camera.visible(canvas.size()))], area.size()))
        } else {
            self.graph.places.get(scene, canvas.size())
        };
        Some(Projection { area, bend })
    }
}

impl Projection {
    /// True for the same map in the same area.
    fn same(&self, other: &Self) -> bool {
        self.area == other.area && Arc::ptr_eq(&self.bend, &other.bend)
    }

    /// The map's corner in the window.
    fn corner(&self) -> Vector {
        self.area.position() - Point::ORIGIN
    }

    /// Projects a world point into the overview.
    fn point(&self, point: Point) -> Point {
        self.bend.map(point) + self.corner()
    }

    /// Converts an overview point to the world it represents.
    fn world(&self, point: Point) -> Point {
        self.bend.world(point - self.corner())
    }

    /// How far the canvas under the map's point `from` travels when that
    /// moves by `delta`. An axis with no move is exactly 0, so a drag straight
    /// down never moves the view across.
    fn travel(&self, from: Point, delta: Vector) -> Vector {
        let by = self.world(from + delta) - self.world(from);
        Vector::new(
            if delta.x == 0.0 { 0.0 } else { by.x },
            if delta.y == 0.0 { 0.0 } else { by.y },
        )
    }

    /// Projects a world rectangle into the overview.
    fn rect(&self, rect: Rect) -> Rect {
        let (from, to) = (
            self.point(rect.position()),
            self.point(rect.position() + Vector::new(rect.width, rect.height)),
        );
        Rect::new(from, Size::new(to.x - from.x, to.y - from.y))
    }

    /// The middle of `tile`'s icon.
    fn place(&self, tile: &crate::ModuleView) -> Point {
        match self.bend.place(tile.id) {
            Some(place) => place + self.corner(),
            None => self.point(tile.bounds().center()),
        }
    }

    /// Where the map draws `tile`: its icon's square, or its own shape made
    /// small on a map with no icons.
    fn mark(&self, tile: &crate::ModuleView) -> Rect {
        match self.bend.side {
            Some(side) => {
                let side = side + 2.0 * DARK.canvas.map.icon_pad;
                Rect::new(
                    self.place(tile) - Vector::new(side / 2.0, side / 2.0),
                    Size::new(side, side),
                )
            }
            None => self.rect(tile.bounds()),
        }
    }

    /// Where the tile under the pointer is drawn, larger, when its own
    /// middle is `middle`: around it, and a little further in at the map's
    /// edge, so all of it is on the map (rule 46).
    fn pointed(&self, middle: Point) -> Rect {
        let tokens = &DARK.canvas.map;
        let half = tokens.point_tile / 2.0;
        let edge = half + tokens.view_edge;
        let hold = |at: f32, from: f32, length: f32| at.min(from + length - edge).max(from + edge);
        let middle = Point::new(
            hold(middle.x, self.area.x, self.area.width),
            hold(middle.y, self.area.y, self.area.height),
        );
        Rect::new(
            middle - Vector::new(half, half),
            Size::new(tokens.point_tile, tokens.point_tile),
        )
    }

    /// The part of the level that `visible` shows, kept inside the map, so
    /// all its edges can be seen.
    fn window(&self, visible: Rect) -> Rect {
        let (rect, room) = (self.rect(visible), self.area.expand(-1.0));
        let hold = |at: f32, from: f32, length: f32| at.clamp(from, from + length);
        let from = Point::new(hold(rect.x, room.x, room.width), hold(rect.y, room.y, room.height));
        let to = Point::new(
            hold(rect.x + rect.width, room.x, room.width),
            hold(rect.y + rect.height, room.y, room.height),
        );
        Rect::new(from, Size::new(to.x - from.x, to.y - from.y))
    }
}

/// A press on the map. A click activates on release, a viewport drag pans.
#[derive(Debug, Clone)]
pub(super) struct MapPress {
    at: Point,
    camera: Camera,
    proj: Projection,
    tile: Option<u32>,
    dragging: bool,
}

impl CanvasModel<'_> {
    /// The pointer is on `module`'s tile on the map, or on none.
    fn point_on_map(&self, state: &mut CanvasInput, module: Option<u32>, out: &mut Reaction) {
        if state.map_hover != module {
            state.map_hover = module;
            out.redraw();
        }
    }

    /// Lets go of the module under the pointer once the map, or its tile on
    /// the map, is gone, so its name goes with it.
    pub(super) fn leave_gone_map_tile(&self, state: &mut CanvasInput, canvas: Rect, out: &mut Reaction) {
        let gone = |module| self.map_tile(state, module, canvas).is_none();
        if state.map_hover.is_some_and(gone) {
            self.point_on_map(state, None, out);
        }
    }

    /// The tile of `module` under the pointer, as the map draws it in a
    /// window whose canvas is at `canvas`.
    pub(super) fn map_tile(&self, state: &CanvasInput, module: u32, canvas: Rect) -> Option<Rect> {
        let project = self.map?.project(self.scene, state.camera, canvas)?;
        Some(project.pointed(project.mark(self.scene.module(module)?).center()))
    }

    /// Offers pointer events to the map before any tile or cable.
    pub(super) fn map_event(
        &self,
        state: &mut CanvasInput,
        event: &Event,
        pointer: Option<Point>,
        bounds: Rect,
        out: &mut Reaction,
    ) -> bool {
        if matches!(event, Event::WindowUnfocused) {
            state.map_press = None;
        }
        let Event::Pointer(event) = event else {
            return false;
        };
        if let Some(mut press) = state.map_press.take() {
            self.point_on_map(state, None, out);
            if matches!(event, PointerEvent::Moved)
                && let Some(point) = pointer
            {
                let delta = point - press.at;
                press.dragging |= delta.x.abs().max(delta.y.abs()) >= 3.0;
                if press.dragging && press.proj.rect(press.camera.visible(bounds.size())).contains(press.at) {
                    // The view goes as far on the canvas as the point that
                    // was taken, so the rectangle stays under the pointer,
                    // wherever in it the press was.
                    let by = press.proj.travel(press.at, delta);
                    state
                        .camera
                        .centre(press.camera.visible(bounds.size()).center() + by, bounds.size());
                    self.emit(out, CanvasEvent::Camera(state.camera));
                    out.redraw();
                }
            }
            if !matches!(event, PointerEvent::Released(PointerButton::Left)) {
                state.map_press = Some(press);
            } else {
                if !press.dragging && pointer.is_some_and(|point| press.proj.area.contains(point)) {
                    let world = press
                        .tile
                        .and_then(|id| self.scene.module(id))
                        .map_or_else(|| press.proj.world(press.at), |tile| tile.bounds().center());
                    if let Some(id) = press.tile {
                        state.focus.clear();
                        self.emit(out, CanvasEvent::Select(vec![id]));
                    }
                    state.camera.centre(world, bounds.size());
                    self.emit(out, CanvasEvent::Camera(state.camera));
                    out.redraw();
                }
            }
            out.take();
            return true;
        }
        let on = pointer.and_then(|point| {
            let project = self.map?.project(self.scene, state.camera, bounds)?;
            (project.area.contains(point) && matches!(state.interaction, Interaction::Idle)).then_some((point, project))
        });
        let Some((point, project)) = on else {
            // On the way to its name the module stays pointed at, as every
            // target of hover text does.
            if state.map_hover.is_some() && !self.keeps_hover_text(state, pointer, bounds) {
                self.point_on_map(state, None, out);
            }
            return false;
        };
        // While its name shows, a module keeps the pointer on its large
        // tile, on its name, and between them, as every target of hover
        // text does. A press on the name finds what is under it.
        let kept = state
            .map_hover
            .filter(|_| self.keeps_hover_text(state, pointer, bounds));
        if kept.is_some() && matches!(event, PointerEvent::Moved) {
            out.take();
            return true;
        }
        // The large tile is drawn at once, before the name, so a press on
        // its border is on its module from the start.
        let large = state.map_hover.filter(|&id| {
            self.map_tile(state, id, bounds)
                .is_some_and(|rect| rect.contains(point))
        });
        let tile = large.or_else(|| {
            (self.scene.modules().iter().rev())
                .find(|tile| project.mark(tile).contains(point))
                .map(|tile| tile.id)
        });
        self.point_on_map(state, tile.filter(|_| project.bend.side.is_some()), out);
        let was_hovering = state.hover.take().is_some();
        state.cursor = None;
        if was_hovering {
            out.redraw();
        }
        match event {
            PointerEvent::Pressed(PointerButton::Left) => {
                state.map_press = Some(MapPress {
                    at: point,
                    camera: state.camera,
                    proj: project,
                    tile,
                    dragging: false,
                });
                self.emit(out, CanvasEvent::PointerDown);
            }
            PointerEvent::Scrolled(delta) => {
                let world = project.world(point);
                let factor = match delta {
                    ScrollDelta::Lines { y, .. } => 1.15_f32.powf(*y),
                    ScrollDelta::Pixels { y, .. } => (*y * 0.01).exp(),
                };
                state.camera.zoom_at(state.camera.to_screen(world), factor);
                self.emit(out, CanvasEvent::Camera(state.camera));
                out.redraw();
            }
            _ => {}
        }
        out.take();
        true
    }
}

#[cfg(test)]
mod tests;
