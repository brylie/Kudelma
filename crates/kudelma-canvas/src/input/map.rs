//! The overview's projection and pointer handling.

use super::*;
use kudelma_ui::paint::{IconRun, Quad, Segment, TextPainter, VectorIcon};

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
    /// True when any cable it stands for carries stereo, which draws it
    /// thicker.
    pub stereo: bool,
}

impl MapLine {
    /// Its thickness in logical pixels, from the style.
    pub fn width(&self, style: &Style) -> f32 {
        let map = &style.canvas.map;
        if self.stereo { map.stereo_line } else { map.line }
    }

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
    /// Each tile's module's own icon, the one icons view draws. A tile with
    /// none, such as an empty slot, is not here.
    pub icons: std::collections::BTreeMap<u32, kudelma_style::Icon>,
    /// How many times an icon was swapped for another choice's, so the
    /// artwork follows it.
    pub swaps: u64,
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

/// A world-to-overview projection.
#[derive(Debug, Clone, Copy)]
struct Projection {
    area: Rect,
    origin: Point,
    scale: f32,
}

/// Static map drawings, rebuilt for geometry, line styles, or a new map size.
#[derive(Debug)]
pub(super) struct Artwork {
    generation: (u64, u64, u64, u64),
    area: Rect,
    /// The fingerprint of the style it was drawn with.
    style_key: u64,
    segments: Vec<Segment>,
    boxes: Vec<Quad>,
    icons: Vec<IconRun>,
    /// The marks of feedback loops, over the icons.
    marks: Vec<Quad>,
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
        let tokens = &kudelma_style::DARK.canvas.map;
        let area = |width: f32, height: f32| {
            let size = Size::new(width.min(canvas.width * 0.25), height.min(canvas.height * 0.25));
            Rect::new(
                Point::new(
                    canvas.x + canvas.width - size.width - 6.0,
                    canvas.y + canvas.height - size.height - 6.0,
                ),
                size,
            )
        };
        let mut place = area(tokens.width, tokens.height);
        // A crowded level takes the larger map, so its icons can be told
        // apart (canvas-accessibility.md, rule 28).
        if let Some(world) = scene.bounds()
            && icon_room(scene, Projection::fit(place, world), tokens.icon) < tokens.icon_clear
        {
            place = area(tokens.wide_width, tokens.wide_height);
        }
        (place.width > 8.0 && place.height > 8.0).then_some(place)
    }

    /// Fits the patch into its miniature area, keeping its aspect ratio.
    fn project(self, scene: &Scene, camera: Camera, canvas: Rect) -> Option<Projection> {
        let area = self.bounds(scene, camera, canvas)?;
        let world = scene.bounds().unwrap_or_else(|| camera.visible(canvas.size()));
        Some(Projection::fit(area, world))
    }
}

impl Projection {
    /// Fits `world` into `area`, on its middle.
    fn fit(area: Rect, world: Rect) -> Self {
        let scale = ((area.width - 8.0) / world.width.max(1.0)).min((area.height - 8.0) / world.height.max(1.0));
        let origin = area.center() - (world.center() - Point::ORIGIN) * scale;
        Self { area, origin, scale }
    }

    /// Projects a world point into the overview.
    fn point(self, point: Point) -> Point {
        self.origin + (point - Point::ORIGIN) * self.scale
    }

    /// Converts an overview point to the world it represents.
    fn world(self, point: Point) -> Point {
        Point::ORIGIN + (point - self.origin) * self.scale.recip()
    }

    /// Projects a world rectangle into the overview.
    fn rect(self, rect: Rect) -> Rect {
        Rect::new(self.point(rect.position()), rect.size() * self.scale)
    }
}

/// A press on the map. A click activates on release, a viewport drag pans.
#[derive(Debug, Clone, Copy)]
pub(super) struct MapPress {
    at: Point,
    camera: Camera,
    proj: Projection,
    tile: Option<u32>,
    dragging: bool,
}

impl CanvasModel<'_> {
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
        if let Some(mut press) = state.map_press {
            if matches!(event, PointerEvent::Moved)
                && let Some(point) = pointer
            {
                let delta = point - press.at;
                press.dragging |= delta.x.abs().max(delta.y.abs()) >= 3.0;
                if press.dragging && press.proj.rect(press.camera.visible(bounds.size())).contains(press.at) {
                    state.camera.origin = press.camera.origin + delta * press.proj.scale.recip();
                    self.emit(out, CanvasEvent::Camera(state.camera));
                    out.redraw();
                }
                state.map_press = Some(press);
            }
            if matches!(event, PointerEvent::Released(PointerButton::Left)) {
                state.map_press = None;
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
        let Some(point) = pointer else { return false };
        let Some(project) = self.map.and_then(|map| map.project(self.scene, state.camera, bounds)) else {
            return false;
        };
        if !project.area.contains(point) || !matches!(state.interaction, Interaction::Idle) {
            return false;
        }
        let was_hovering = state.hover.take().is_some();
        state.cursor = None;
        if was_hovering {
            out.redraw();
        }
        match event {
            PointerEvent::Pressed(PointerButton::Left) => {
                let side = self.map_icon_side(project);
                let tile = self
                    .scene
                    .modules()
                    .iter()
                    .rev()
                    .find(|tile| map_mark(project, tile, side).contains(point))
                    .map(|tile| tile.id);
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

    /// Paints the overview before foreground canvas editors and hints.
    pub(super) fn paint_map(&self, state: &CanvasInput, canvas: Rect, painter: &mut dyn TextPainter) {
        let Some(map) = self.map else { return };
        let Some(project) = map.project(self.scene, state.camera, canvas) else {
            return;
        };
        painter.begin_layer(project.area);
        // A sunk well with no outline: its tone sets it apart, and the
        // outline comes back only with increased contrast, as a tile's does
        // (canvas-accessibility.md, The map).
        let edge = |width: f32| {
            if self.style.canvas.tile.outline > 0.0 {
                width
            } else {
                0.0
            }
        };
        painter.quad(Quad {
            relief: kudelma_ui::paint::Relief::sunk(self.style.canvas.controls.well_shade),
            angle: 0.0,
            rect: project.area,
            fill: self.style.surfaces.face_well,
            border: self.style.surfaces.control_track,
            border_width: edge(self.style.canvas.map.border),
            radius: self.style.canvas.map.radius,
        });
        let mut cache = state.map_artwork.borrow_mut();
        let generation = (
            map.generation,
            map.graph.swaps,
            self.scene.generation(),
            self.scene.overlay_generation(),
        );
        if cache.as_ref().is_none_or(|art| {
            art.generation != generation || art.area != project.area || art.style_key != self.style_key
        }) {
            *cache = Some(self.map_artwork(map, project, generation));
        }
        let art = cache.as_ref().expect("the map artwork was built");
        for &segment in &art.segments {
            painter.segment(segment);
        }
        for &shape in &art.boxes {
            painter.quad(shape);
        }
        for icon in &art.icons {
            painter.icon(icon);
        }
        for &mark in &art.marks {
            painter.quad(mark);
        }
        let view = project.rect(state.camera.visible(canvas.size()));
        painter.quad(Quad {
            relief: Default::default(),
            angle: 0.0,
            rect: view,
            // The one line the map keeps, since it marks what is seen.
            fill: Color::TRANSPARENT,
            border: self.style.chrome.text,
            border_width: self.style.canvas.map.view_edge,
            radius: 0.0,
        });
        painter.end_layer();
    }
    /// The side of every icon on the map: the largest at which no two touch
    /// and none runs out of the map, up to the token's. `None` where that is
    /// too small to tell them apart, so the map draws no icon at all.
    fn map_icon_side(&self, project: Projection) -> Option<f32> {
        let tokens = &self.style.canvas.map;
        let side = icon_room(self.scene, project, tokens.icon);
        (side >= tokens.icon_least).then_some(side)
    }

    /// Builds the static marks of the map apart from the moving view rectangle.
    fn map_artwork(&self, map: MapView<'_>, project: Projection, generation: (u64, u64, u64, u64)) -> Artwork {
        let mut segments = Vec::new();
        let mut boxes = Vec::new();
        let mut icons = Vec::new();
        let mut marks = Vec::new();
        let side = self.map_icon_side(project);
        for line in &map.graph.lines {
            let (Some(a), Some(b)) = (self.scene.module(line.from), self.scene.module(line.to)) else {
                continue;
            };
            line_marks(
                &mut segments,
                project.point(a.bounds().center()),
                project.point(b.bounds().center()),
                *line,
                self.style,
            );
        }
        for tile in self.scene.modules() {
            let tokens = &self.style.canvas.map;
            // The icon's square, or the tile's own shape on a map with no
            // icons.
            let rect = map_mark(project, tile, side);
            // A filled shape in the tile colour, as on the canvas: no family
            // has a colour (visual-system.md, What stays of the family
            // colours), and no outline but with increased contrast.
            boxes.push(Quad {
                relief: Default::default(),
                rect,
                fill: self.style.surfaces.tile,
                border: self.style.surfaces.tile_edge,
                border_width: if self.style.canvas.tile.outline > 0.0 {
                    tokens.tile_edge
                } else {
                    0.0
                },
                radius: tokens.tile_radius,
                angle: 0.0,
            });
            if map.graph.loops.contains(&tile.id) {
                // On the corner, so it covers as little of the icon as it can.
                let half = tokens.loop_mark / 2.0;
                marks.push(Quad::filled(
                    Rect::new(
                        rect.position() - Vector::new(half, half),
                        Size::new(tokens.loop_mark, tokens.loop_mark),
                    ),
                    self.style.surfaces.text,
                    tokens.tile_radius,
                ));
            }
            if let (Some(_), Some(&(stroke, fill))) = (side, map.graph.icons.get(&tile.id)) {
                icons.push(IconRun {
                    icon: VectorIcon { stroke, fill },
                    grid: kudelma_style::Icons::GRID,
                    rect,
                    stroke: tokens.icon_stroke,
                    colour: self.style.icons.colour,
                    clip: project.area,
                });
            }
        }
        Artwork {
            generation,
            area: project.area,
            style_key: self.style_key,
            segments,
            boxes,
            icons,
            marks,
        }
    }
}

/// The largest side, up to `most`, at which no two icons on the map touch
/// and none runs out of it.
fn icon_room(scene: &Scene, project: Projection, most: f32) -> f32 {
    let middles: Vec<Point> = scene
        .modules()
        .iter()
        .map(|tile| project.point(tile.bounds().center()))
        .collect();
    let area = project.area;
    let mut side = most;
    for (at, a) in middles.iter().enumerate() {
        let edge = (a.x - area.x)
            .min(area.x + area.width - a.x)
            .min(a.y - area.y)
            .min(area.y + area.height - a.y);
        side = side.min(2.0 * edge);
        for b in &middles[at + 1..] {
            side = side.min((a.x - b.x).abs().max((a.y - b.y).abs()));
        }
    }
    side
}

/// Where the map draws `tile`: a square of `side` on the middle of its place,
/// for its icon, or its own shape made small on a map with no icons.
fn map_mark(project: Projection, tile: &crate::ModuleView, side: Option<f32>) -> Rect {
    let rect = project.rect(tile.bounds());
    match side {
        Some(side) => Rect::new(
            rect.center() - Vector::new(side / 2.0, side / 2.0),
            Size::new(side, side),
        ),
        None => rect,
    }
}

/// Builds one mark per solid line or dash.
fn line_marks(segments: &mut Vec<Segment>, a: Point, b: Point, line: MapLine, style: &Style) {
    let colour = line.kind.colour(style);
    let (width, dash) = (line.width(style), line.dash(style));
    let delta = b - a;
    let length = delta.x.hypot(delta.y);
    if length == 0.0 {
        return;
    }
    let mut push = |from, to| {
        segments.push(Segment {
            from,
            to,
            width,
            colour,
        })
    };
    if dash <= 0.0 {
        push(a, b);
        return;
    }
    let mut start = 0.0;
    while start < length {
        let end = (start + dash).min(length);
        push(a + delta * (start / length), a + delta * (end / length));
        start += 2.0 * dash;
    }
}

#[cfg(test)]
mod tests;
