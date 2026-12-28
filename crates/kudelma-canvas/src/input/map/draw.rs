//! How the patch map is drawn (canvas-accessibility.md, The map).
//!
//! From back to front: the well, the ground of the part in view, the
//! cables, the tiles with their icons, the edge of the part in view, and
//! the tile under the pointer. The places and the curves of the cables are
//! kept ([`Artwork`]). Only their colours follow the camera and the pointer.

use super::*;
use kudelma_ui::paint::Relief;

/// The share of the way across that a cable leaves and arrives level.
const REACH: f32 = 0.45;

/// The least of that, in logical pixels.
const LEAST_REACH: f32 = 5.0;

/// How a cable that goes back turns round: at least so far, more with the
/// distance, and never farther.
const TURN: (f32, f32, f32) = (8.0, 0.1, 16.0);

/// The length of one straight piece of a cable's curve.
const PIECE: f32 = 6.0;

/// Static map drawings, rebuilt for new places, line styles, or a new map size.
#[derive(Debug)]
pub(in crate::input) struct Artwork {
    /// The map data, the icon swaps, and the line styles it was drawn from.
    pub(super) generation: (u64, u64, u64),
    /// The map it was drawn on.
    on: Projection,
    /// The fingerprint of the style it was drawn with.
    style_key: u64,
    /// Each line, with its marks in its own full colour.
    lines: Vec<(MapLine, Vec<Segment>)>,
    /// Each tile.
    tiles: Vec<Tile>,
}

/// One module on the map.
#[derive(Debug)]
struct Tile {
    /// The module.
    id: u32,
    /// Its square, or its own shape on a map with no icons.
    rect: Rect,
    /// Its icon, if it has one and there is room for it.
    icon: Option<IconRun>,
    /// The mark of a feedback loop, if it is in one.
    mark: Option<Quad>,
}

impl CanvasModel<'_> {
    /// Paints the overview before foreground canvas editors and hints.
    pub(in crate::input) fn paint_map(&self, state: &CanvasInput, canvas: Rect, painter: &mut dyn TextPainter) {
        let Some(map) = self.map else { return };
        map.graph.places.hold(matches!(
            state.interaction,
            Interaction::Moving { .. } | Interaction::Resizing { .. }
        ));
        let Some(project) = map.project(self.scene, state.camera, canvas) else {
            return;
        };
        let mut cache = state.map_artwork.borrow_mut();
        let generation = (map.generation, map.graph.swaps, self.scene.overlay_generation());
        if cache
            .as_ref()
            .is_none_or(|art| art.generation != generation || !art.on.same(&project) || art.style_key != self.style_key)
        {
            *cache = Some(self.map_artwork(map, &project, generation));
        }
        let art = cache.as_ref().expect("the map artwork was built");
        let (style, tokens) = (self.style, &self.style.canvas.map);
        let flat = |rect: Rect, fill: Color, radius: f32| Quad::filled(rect, fill, radius);

        painter.begin_layer(project.area);
        // A sunk well with no outline: its tone sets it apart, and the
        // outline comes back only with increased contrast, as a tile's does.
        painter.quad(Quad {
            relief: Relief::sunk(style.canvas.controls.well_shade),
            border: style.surfaces.control_track,
            border_width: if self.map_contrast() { tokens.border } else { 0.0 },
            ..flat(project.area, style.surfaces.face_well, tokens.radius)
        });
        let visible = state.camera.visible(canvas.size());
        let view = project.window(visible);
        painter.quad(flat(view, tokens.view_ground, tokens.view_radius));

        // Every cable is behind every tile, a lit one too, as a module on
        // the canvas stands on the cables.
        let hover = state.map_hover.filter(|id| self.scene.module(*id).is_some());
        let own = |line: &MapLine| hover.is_some_and(|id| line.from == id || line.to == id);
        for lit in [false, true] {
            for (line, marks) in art.lines.iter().filter(|(line, _)| own(line) == lit) {
                let colour = self.map_line_colour(line, hover.map(|_| lit));
                let width = if lit { tokens.line_lit } else { tokens.line };
                for &mark in marks {
                    painter.segment(Segment { colour, width, ..mark });
                }
            }
        }

        let near: BTreeSet<u32> = art
            .lines
            .iter()
            .filter(|(line, _)| own(line))
            .flat_map(|(line, _)| [line.from, line.to])
            .collect();
        for tile in &art.tiles {
            // What the canvas shows is told by the module, not by the
            // edge of the view, so an icon the edge cuts is right too.
            let bright = match hover {
                Some(_) => near.contains(&tile.id),
                None => (self.scene.module(tile.id)).is_some_and(|tile| visible.contains(tile.bounds().center())),
            };
            self.paint_map_tile(tile.rect, style.surfaces.tile, tokens.tile_radius, painter);
            if let Some(icon) = tile.icon {
                let colour = if bright { style.surfaces.text } else { tokens.icon_away };
                painter.icon(&IconRun { colour, ..icon });
            }
            if let Some(mark) = tile.mark {
                painter.quad(mark);
            }
            self.paint_map_selection(tile.id, tile.rect, tokens.view_radius, painter);
        }
        // In front of the tiles: behind them it breaks into pieces that
        // cannot be read as one edge.
        painter.quad(Quad {
            border: style.surfaces.text_dim,
            border_width: tokens.view_edge,
            ..flat(view, Color::TRANSPARENT, tokens.view_radius)
        });
        // An empty slot has no icon, and stands large as well: a press finds
        // its large tile.
        if let Some(tile) = hover.and_then(|id| art.tiles.iter().find(|tile| tile.id == id)) {
            let rect = project.pointed(tile.rect.center());
            self.paint_map_tile(rect, tokens.point_ground, tokens.point_radius, painter);
            self.paint_map_selection(tile.id, rect, tokens.point_radius, painter);
            if let Some(icon) = tile.icon {
                painter.icon(&IconRun {
                    rect: rect.expand((tokens.point_icon - tokens.point_tile) / 2.0),
                    stroke: tokens.point_stroke,
                    colour: style.surfaces.text,
                    ..icon
                });
            }
        }
        painter.end_layer();
    }

    /// The white edge around `module`'s tile at `rect`, if it is selected.
    fn paint_map_selection(&self, module: u32, rect: Rect, radius: f32, painter: &mut dyn TextPainter) {
        if self.selection.contains(&module) {
            let edge = self.style.canvas.selection.edge;
            painter.quad(Quad {
                border: self.style.roles.selection,
                border_width: edge,
                ..Quad::filled(rect.expand(edge / 2.0), Color::TRANSPARENT, radius)
            });
        }
    }

    /// True when the system asks for more contrast, so parts take an edge.
    fn map_contrast(&self) -> bool {
        self.style.canvas.tile.outline > 0.0
    }

    /// A small raised tile at `rect`, as a module's tile on the canvas: its
    /// shadow, its body with the light on its top edge, and a thin rim.
    fn paint_map_tile(&self, rect: Rect, fill: Color, radius: f32, painter: &mut dyn TextPainter) {
        let (style, tokens) = (self.style, &self.style.canvas.map);
        painter.quad(Quad::filled(
            Rect::new(rect.position() + Vector::new(0.0, tokens.tile_drop), rect.size()),
            tokens.tile_shadow,
            radius,
        ));
        let (border, border_width) = if self.map_contrast() {
            (style.surfaces.tile_edge, tokens.tile_edge)
        } else {
            (tokens.tile_rim_colour, tokens.tile_rim)
        };
        painter.quad(Quad {
            relief: Relief::raised(0.0, style.canvas.tile.light),
            border,
            border_width,
            ..Quad::filled(rect, fill, radius)
        });
    }

    /// The colour of `line`: a trace of its signal's on the well, so notes
    /// can be told from sound at a glance. While the pointer is on a module,
    /// its own lines are lighter (`lit`), and the others are fainter.
    fn map_line_colour(&self, line: &MapLine, lit: Option<bool>) -> Color {
        let tokens = &self.style.canvas.map;
        let share = match lit {
            Some(true) if self.map_contrast() => return self.style.surfaces.text,
            _ if self.map_contrast() => return self.style.surfaces.text_dim,
            None if line.kind == MapLineKind::Signal(kudelma_style::SignalRole::Phase) => tokens.line_dark_share,
            None => tokens.line_share,
            Some(true) => tokens.line_lit_share,
            Some(false) => tokens.line_faint_share,
        };
        kudelma_style::colours::mix(self.style.surfaces.face_well, line.kind.colour(self.style), share)
    }

    /// Builds the parts of the map that no camera and no pointer changes.
    fn map_artwork(&self, map: MapView<'_>, project: &Projection, generation: (u64, u64, u64)) -> Artwork {
        let tokens = &self.style.canvas.map;
        let lines = map.graph.lines.iter().filter_map(|line| {
            let (from, to) = (self.scene.module(line.from)?, self.scene.module(line.to)?);
            let (from, to) = (project.mark(from), project.mark(to));
            // From just inside the right side of the source to just inside
            // the left side of the target.
            let a = Point::new(from.x + from.width - 1.0, from.center_y());
            let b = Point::new(to.x + 1.0, to.center_y());
            let mut marks = Vec::new();
            line_marks(&mut marks, &curve(a, b), *line, self.style);
            Some((*line, marks))
        });
        let tiles = self.scene.modules().iter().map(|module| {
            let rect = project.mark(module);
            let icon = project
                .bend
                .side
                .and_then(|_| map.graph.icons.get(&module.id))
                .map(|&(stroke, fill)| IconRun {
                    icon: VectorIcon { stroke, fill },
                    grid: kudelma_style::Icons::GRID,
                    rect: rect.expand(-tokens.icon_pad),
                    stroke: tokens.icon_stroke,
                    colour: tokens.icon_away,
                    clip: project.area,
                });
            // On the corner, so it covers as little of the icon as it can.
            let mark = map.graph.loops.contains(&module.id).then(|| {
                let half = tokens.loop_mark / 2.0;
                Quad::filled(
                    Rect::new(
                        rect.position() - Vector::new(half, half),
                        Size::new(tokens.loop_mark, tokens.loop_mark),
                    ),
                    self.style.surfaces.text,
                    tokens.loop_radius,
                )
            });
            Tile {
                id: module.id,
                rect,
                icon,
                mark,
            }
        });
        Artwork {
            generation,
            on: project.clone(),
            style_key: self.style_key,
            lines: lines.collect(),
            tiles: tiles.collect(),
        }
    }
}

/// The points of a cable's curve from `a` to `b`: it leaves to the right
/// and arrives from the left, as on the canvas.
pub(super) fn curve(a: Point, b: Point) -> Vec<Point> {
    let across = b.x - a.x;
    let reach = if across > 0.0 {
        (across * REACH).max(LEAST_REACH)
    } else {
        (TURN.0 - across * TURN.1).min(TURN.2)
    };
    let (c, d) = (a + Vector::new(reach, 0.0), b - Vector::new(reach, 0.0));
    let straight = (b.y - a.y).abs() < 0.5 && across > 0.0;
    let pieces = if straight {
        1
    } else {
        (((b - a).x.hypot((b - a).y) + reach) / PIECE).ceil().max(4.0) as usize
    };
    let at = |step: usize| {
        let t = step as f32 / pieces as f32;
        let s = 1.0 - t;
        let shares = [s * s * s, 3.0 * s * s * t, 3.0 * s * t * t, t * t * t];
        let sum = |axis: fn(Point) -> f32| {
            [a, c, d, b]
                .iter()
                .zip(shares)
                .map(|(point, share)| axis(*point) * share)
                .sum()
        };
        Point::new(sum(|p| p.x), sum(|p| p.y))
    };
    (0..=pieces).map(at).collect()
}

/// Builds one mark for each piece of a solid line along `points`, or for
/// each dash of a dashed one.
pub(super) fn line_marks(segments: &mut Vec<Segment>, points: &[Point], line: MapLine, style: &Style) {
    let (colour, dash) = (line.kind.colour(style), line.dash(style));
    let mut push = |from, to| {
        segments.push(Segment {
            from,
            to,
            width: style.canvas.map.line,
            colour,
        })
    };
    // How far along the whole line the pair starts, so the dashes go on
    // from one piece to the next.
    let mut before = 0.0;
    for pair in points.windows(2) {
        let (a, delta) = (pair[0], pair[1] - pair[0]);
        let length = delta.x.hypot(delta.y);
        if length == 0.0 {
            continue;
        }
        if dash <= 0.0 {
            push(a, pair[1]);
            continue;
        }
        let whole = 2.0 * dash;
        let mut start = -(before % whole);
        while start < length {
            let (from, to) = (start.max(0.0), (start + dash).min(length));
            if to > from {
                push(a + delta * (from / length), a + delta * (to / length));
            }
            start += whole;
        }
        before += length;
    }
}
