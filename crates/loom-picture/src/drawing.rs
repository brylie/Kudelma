//! A level turned into squares, lines, and text, in finished pixels
//! (patch-library.md, The picture).

use crate::arc::{Field, bends};
use crate::layout::{Columns, Edge, Heights, Pair, Room, Spaces};
use crate::{Level, LevelTile, Link, LinkKind, TileIcon};
use loom_style::text::{fit_label, text_width};
use loom_style::{Icon, Picture, Style};
use loom_ui_core::{Color, Point, Rect, Size};
use std::collections::BTreeMap;

/// The width of the library site's column of text, which a picture fits
/// when it can.
pub const SITE_WIDTH: f32 = 928.0;
/// From a square's top edge up to the baseline of its name.
const UNDER_NAME: f32 = 6.0;
/// The least space between two names side by side.
const BETWEEN_NAMES: f32 = 4.0;
/// How much wider a name may be than its estimate. Whole names in the app's
/// font are up to a tenth over.
const WIDER: f32 = 1.1;
/// The most lines a name takes.
const MOST_LINES: usize = 2;
/// How far under its square a module's line to itself runs.
const OWN_LOOP: f32 = 8.0;
/// The furthest a line that goes back reaches into a gap.
const BEND: f32 = 16.0;

/// A tile as drawn.
#[derive(Debug, Clone, PartialEq)]
pub struct DrawnTile {
    /// Its square.
    pub square: Rect,
    /// Its whole name.
    pub title: String,
    /// The name's lines as they fit, each with the middle of its baseline.
    pub lines: Vec<(Point, String)>,
    /// Its icon and the place it fills. `None` for an empty slot, whose
    /// square is a dashed outline.
    pub icon: Option<(Rect, Icon)>,
}

/// One step of a line, from where the step before it ended.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Step {
    /// Straight to a point.
    Line(Point),
    /// A curve with two control points, to the third.
    Curve([Point; 3]),
}

/// A line from one tile to another.
#[derive(Debug, Clone, PartialEq)]
pub struct DrawnLine {
    /// Where it starts.
    pub start: Point,
    /// Its way from there.
    pub steps: Vec<Step>,
    /// Its colour.
    pub colour: Color,
    /// Its thickness.
    pub width: f32,
    /// The length of its marks and of the gaps between them, or `None` for
    /// a solid line.
    pub dash: Option<f32>,
}

/// A picture, ready to draw: the lines, then the squares over them, then
/// the names and icons.
#[derive(Debug, Clone, PartialEq)]
pub struct Drawing {
    /// Its size in pixels.
    pub size: Size,
    /// The size of every name.
    pub text_size: f32,
    /// The lines.
    pub lines: Vec<DrawnLine>,
    /// The tiles, in the order of the level's.
    pub tiles: Vec<DrawnTile>,
}

/// The places of columns.
#[derive(Clone, Copy)]
struct Across {
    /// The left edge of the first column.
    start: f32,
    /// A square's side.
    square: f32,
    /// The space between two columns.
    gap: f32,
}

impl Across {
    /// The columns of a picture of `count`, with the widest gap that fits
    /// `width`, and the least one when none does. In whole pixels.
    fn new(count: usize, picture: &Picture, width: f32) -> Self {
        let between = count.saturating_sub(1).max(1) as f32;
        let square = picture.square;
        // A name may reach half a gap out on each side of the picture.
        let room = width - 2.0 * picture.margin - count as f32 * square;
        let gap = (room / (between + 1.0)).floor();
        let gap = gap.min(picture.column_gap).max(picture.least_column_gap);
        Self {
            start: (picture.margin + gap / 2.0).floor(),
            square,
            gap,
        }
    }

    /// From one column's left edge to the next.
    fn pitch(self) -> f32 {
        self.square + self.gap
    }

    /// A column's left edge.
    fn left(self, column: usize) -> f32 {
        self.start + column as f32 * self.pitch()
    }

    /// A column's right edge.
    fn right(self, column: usize) -> f32 {
        self.left(column) + self.square
    }

    /// The width of a picture of `count` columns.
    fn width(self, count: usize) -> f32 {
        self.right(count.saturating_sub(1)) + self.start
    }
}

impl Drawing {
    /// Draws `level` in `style`, no wider than `width` where the least gap
    /// between columns allows it.
    pub fn new(level: &Level, style: &Style, width: f32) -> Self {
        let picture = &style.picture;
        let ids: BTreeMap<u32, usize> = level.tiles.iter().enumerate().map(|(at, tile)| (tile.id, at)).collect();
        let pair = |link: &Link| -> Option<Pair> { Some((*ids.get(&link.from)?, *ids.get(&link.to)?)) };
        let links: Vec<(Pair, &Link)> = level
            .links
            .iter()
            .filter_map(|link| Some((pair(link)?, link)))
            .collect();
        let edges: Vec<Edge> = links
            .iter()
            .map(|(pair, link)| Edge {
                pair: *pair,
                cable: matches!(link.kind, LinkKind::Cable { .. }),
            })
            .collect();
        let sinks: Vec<bool> = level.tiles.iter().map(|tile| tile.sink).collect();
        let columns = Columns::new(&sinks, &edges);
        let across = Across::new(columns.count(), picture, width);

        let text_size = style.type_scale.small;
        let line_height = (text_size * style.type_scale.line_height).ceil();
        let room = across.pitch() - BETWEEN_NAMES;
        let names: Vec<Vec<String>> = level
            .tiles
            .iter()
            .map(|tile| wrap(&tile.name, tile.number, room, text_size * WIDER, MOST_LINES))
            .collect();
        let half = picture.square / 2.0;
        let mut rooms: Vec<Room> = names
            .iter()
            .map(|lines| Room {
                above: (half + UNDER_NAME + lines.len() as f32 * line_height).ceil(),
                below: half.ceil(),
            })
            .collect();
        for &(from, _) in columns.back.iter().filter(|(from, to)| from == to) {
            rooms[from].below = (half + OWN_LOOP).ceil();
        }
        let spaces = Spaces {
            row: picture.row,
            lane: picture.lane,
            clear: picture.clear,
        };
        let heights = Heights::new(&columns, &rooms, spaces);
        let mut places = Places::new(&columns, heights, &rooms, across, picture, width);
        places.shift(picture.margin);

        let size = Size::new(places.width, places.bottom + picture.margin);
        let covered: Vec<Rect> = places
            .middles
            .iter()
            .zip(&rooms)
            .map(|(middle, room)| {
                let at = Point::new(middle.x - half, middle.y - room.above);
                Rect::new(at, Size::new(picture.square, room.above + half))
            })
            .collect();
        let field = Field {
            tiles: &covered,
            size,
            row: picture.row,
            gap: across.gap,
        };
        let bends = bends();
        let lines = links.iter().filter_map(|(pair, link)| {
            let (start, steps) = places.way(&columns, *pair, &field, &bends)?;
            let (colour, width, dash) = look(link, style);
            Some(DrawnLine {
                start,
                steps,
                colour,
                width,
                dash,
            })
        });
        let tiles = level.tiles.iter().zip(names).zip(&places.middles);
        Self {
            size,
            text_size,
            lines: lines.collect(),
            tiles: tiles
                .map(|((tile, name), middle)| draw_tile(tile, name, *middle, line_height, style))
                .collect(),
        }
    }
}

/// A line's colour, thickness, and dash.
fn look(link: &Link, style: &Style) -> (Color, f32, Option<f32>) {
    let (picture, map) = (&style.picture, &style.canvas.map);
    match link.kind {
        LinkKind::Cable { stereo } => {
            let width = if stereo { picture.stereo_line } else { picture.line };
            (style.signal(link.signal), width, None)
        }
        LinkKind::Modulation { enabled } => {
            let dash = if enabled { map.dash } else { map.off_dash };
            (style.roles.assignment, picture.line, Some(dash))
        }
    }
}

/// Where everything is, in the picture's own pixels.
struct Places {
    across: Across,
    heights: Heights,
    /// The middle of each tile's square.
    middles: Vec<Point>,
    top: f32,
    bottom: f32,
    width: f32,
}

impl Places {
    /// Places the columns' tiles, then the tiles with no lines in rows
    /// under everything.
    fn new(columns: &Columns, heights: Heights, rooms: &[Room], across: Across, picture: &Picture, width: f32) -> Self {
        let (mut top, mut bottom) = (f32::INFINITY, f32::NEG_INFINITY);
        let mut cover = |above: f32, below: f32| {
            top = top.min(above);
            bottom = bottom.max(below);
        };
        let half = across.square / 2.0;
        let mut middles = vec![Point::ORIGIN; rooms.len()];
        let mut loose = Vec::new();
        for (tile, column) in columns.of.iter().enumerate() {
            let Some(column) = column else {
                loose.push(tile);
                continue;
            };
            let y = heights.tiles[tile];
            middles[tile] = Point::new(across.left(*column) + half, y);
            cover(y - rooms[tile].above, y + rooms[tile].below);
        }
        for &lane in heights.lanes.iter().flatten().chain(heights.back.iter().flatten()) {
            cover(lane, lane);
        }
        let fits = ((width - 2.0 * across.start + across.gap) / across.pitch())
            .floor()
            .max(1.0) as usize;
        let per_row = columns.count().max(fits);
        for row in loose.chunks(per_row) {
            let above = row.iter().map(|&tile| rooms[tile].above).fold(0.0, f32::max);
            let y = if bottom.is_finite() {
                bottom + 2.0 * picture.clear + above
            } else {
                0.0
            };
            for (column, &tile) in row.iter().enumerate() {
                middles[tile] = Point::new(across.left(column) + half, y);
            }
            top = top.min(y - above);
            bottom = y + half;
        }
        if !top.is_finite() {
            (top, bottom) = (0.0, 0.0);
        }
        Self {
            across,
            heights,
            middles,
            top,
            bottom,
            width: across.width(columns.count().max(loose.len().min(per_row))),
        }
    }

    /// Moves everything so that the picture starts `margin` from its top.
    fn shift(&mut self, margin: f32) {
        let by = margin - self.top;
        self.middles.iter_mut().for_each(|middle| middle.y += by);
        self.heights.lanes.iter_mut().flatten().for_each(|lane| *lane += by);
        self.heights.back.iter_mut().flatten().for_each(|lane| *lane += by);
        self.top += by;
        self.bottom += by;
    }

    /// A line's start and its way to its end: one arc where one is clear, and
    /// otherwise the way the layout keeps free for it.
    fn way(&self, columns: &Columns, pair: Pair, field: &Field, bends: &[(f32, f32)]) -> Option<(Point, Vec<Step>)> {
        let (from, to) = (self.middles[pair.0], self.middles[pair.1]);
        let half = self.across.square / 2.0;
        let (start, end) = (Point::new(from.x + half, from.y), Point::new(to.x - half, to.y));
        if pair.0 != pair.1
            && let Some([a, b]) = field.arc(start, end, pair, bends)
        {
            let flat = a.y == start.y && b.y == start.y && end.y == start.y;
            return Some((
                start,
                vec![if flat {
                    Step::Line(end)
                } else {
                    Step::Curve([a, b, end])
                }],
            ));
        }
        if let Ok(at) = columns.forward.binary_search(&pair) {
            let first = columns.of[pair.0]? + 1;
            let mut steps = Vec::new();
            let mut now = start;
            for (passed, &lane) in self.heights.lanes[at].iter().enumerate() {
                let column = first + passed;
                steps.push(bend(now, Point::new(self.across.left(column), lane)));
                now = Point::new(self.across.right(column), lane);
                steps.push(Step::Line(now));
            }
            steps.push(bend(now, end));
            return Some((start, steps));
        }
        let at = columns.back.binary_search(&pair).ok()?;
        let low = self.heights.back[at].unwrap_or(from.y + half + OWN_LOOP);
        Some((start, under(start, end, low, BEND.min(self.across.gap / 2.0 - 2.0))))
    }
}

/// The step from one column to the next: straight when the heights are the
/// same, and otherwise a curve that leaves and arrives level.
fn bend(from: Point, to: Point) -> Step {
    if from.y == to.y {
        return Step::Line(to);
    }
    let middle = (from.x + to.x) / 2.0;
    Step::Curve([Point::new(middle, from.y), Point::new(middle, to.y), to])
}

/// The way back from a tile's right edge to a left edge: round in the gap
/// after the first, level at `low`, and round in the gap before the second.
/// It goes `r` out into each gap.
fn under(from: Point, to: Point, low: f32, r: f32) -> Vec<Step> {
    // A curve with both control points this far out reaches three quarters
    // of the way to them.
    let out = r / 0.75;
    let p = Point::new;
    vec![
        Step::Curve([p(from.x + out, from.y), p(from.x + out, low), p(from.x, low)]),
        Step::Line(p(to.x, low)),
        Step::Curve([p(to.x - out, low), p(to.x - out, to.y), to]),
    ]
}

/// A tile's square around `middle`, with its name above it and its icon
/// inside.
fn draw_tile(tile: &LevelTile, name: Vec<String>, middle: Point, line_height: f32, style: &Style) -> DrawnTile {
    let picture = &style.picture;
    let around = |side: f32| {
        Rect::new(
            Point::new(middle.x - side / 2.0, middle.y - side / 2.0),
            Size::new(side, side),
        )
    };
    let square = around(picture.square);
    let icon = match tile.icon {
        TileIcon::Module(id) => Some(loom_style::module_icon(id).unwrap_or(style.icons.unknown)),
        TileIcon::SubPatch => Some(style.icons.sub_patch),
        TileIcon::Unknown => Some(style.icons.unknown),
        TileIcon::Empty => None,
    };
    let count = name.len();
    let lines = name.into_iter().enumerate().map(|(line, text)| {
        let up = UNDER_NAME + (count - 1 - line) as f32 * line_height;
        (Point::new(middle.x, square.y - up), text)
    });
    DrawnTile {
        square,
        title: tile.title(),
        lines: lines.collect(),
        icon: icon.map(|icon| (around(picture.icon), icon)),
    }
}

/// A name broken at its spaces, and after its hyphens, into at most `most`
/// lines, cut with "…" where it does not fit. The number is always whole.
pub(crate) fn wrap(name: &str, number: Option<u32>, width: f32, size: f32, most: usize) -> Vec<String> {
    let number = number.map(|number| number.to_string());
    let words = name.split_whitespace().chain(number.as_deref());
    // Each part with what joins it to the one before on the same line.
    let mut parts: Vec<(&str, &str)> = Vec::new();
    for word in words {
        let pieces = word.split_inclusive('-').enumerate();
        parts.extend(pieces.map(|(at, piece)| (if at == 0 { " " } else { "" }, piece)));
    }
    let fits = |text: &str| text_width(text, size) <= width;
    let mut lines: Vec<String> = Vec::new();
    let mut rest = String::new();
    for &(join, part) in &parts {
        if !rest.is_empty() {
            rest = rest + join + part;
            continue;
        }
        let more = lines.len() < most;
        match lines.last_mut() {
            Some(line) if fits(&format!("{line}{join}{part}")) => {
                line.push_str(join);
                line.push_str(part);
            }
            _ if more => lines.push(part.to_owned()),
            // What is left joins the last line, which is then cut.
            _ => rest = join.to_owned() + part,
        }
    }
    let Some(mut last) = lines.pop() else { return lines };
    last += &rest;
    let mut lines: Vec<String> = lines
        .iter()
        .map(|line| fit_label(line, width, size).into_owned())
        .collect();
    let end = number.map(|number| format!(" {number}"));
    lines.push(
        match end.as_deref().and_then(|end| Some((last.strip_suffix(end)?, end))) {
            Some((start, end)) if !fits(&last) => {
                fit_label(start, width - text_width(end, size), size).into_owned() + end
            }
            // A number alone on its line is never cut.
            None if end.as_deref().is_some_and(|end| end[1..] == last) => last,
            _ => fit_label(&last, width, size).into_owned(),
        },
    );
    lines
}
