//! A level turned into squares, lines, and text, in finished pixels
//! (patch-library.md, The picture).

use crate::curve::{self, CLEAR, Gate};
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
/// The space between two lines that pass in one free place.
const APART: f32 = 7.0;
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
        places.lift_returns(&columns, &covered);
        let ways = places.forward_ways(&columns, &covered, size.height);
        let lines = links.iter().filter_map(|(pair, link)| {
            let (start, steps) = places.way(&columns, *pair, &ways)?;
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

    /// Where a line between two tiles starts and ends.
    fn ends(&self, pair: Pair) -> (Point, Point) {
        let (from, to) = (self.middles[pair.0], self.middles[pair.1]);
        let half = self.across.square / 2.0;
        (Point::new(from.x + half, from.y), Point::new(to.x - half, to.y))
    }

    /// The way of each forward line: its plain curve where that is clear, and
    /// otherwise the gentlest line through the nearest free places.
    fn forward_ways(&self, columns: &Columns, covered: &[Rect], height: f32) -> Vec<Vec<Step>> {
        let free: Vec<Vec<(f32, f32)>> = (0..columns.count())
            .map(|column| free(columns, column, covered, height))
            .collect();
        let mut ways: Vec<Vec<Step>> = Vec::new();
        // Each line with no plain curve, with its first column and its place
        // in each.
        let mut bound: Vec<(usize, usize, Vec<usize>)> = Vec::new();
        // How high the straight way between a line's ends is in a column.
        let straight = |line: usize, column: usize| {
            let (start, end) = self.ends(columns.forward[line]);
            let x = self.across.left(column) + self.across.square / 2.0;
            start.y + (end.y - start.y) * (x - start.x) / (end.x - start.x)
        };
        for (line, &pair) in columns.forward.iter().enumerate() {
            let (start, end) = self.ends(pair);
            ways.push(match curve::plain(start, end, covered, pair) {
                Some(_) if start.y == end.y => vec![Step::Line(end)],
                Some([a, b]) => vec![Step::Curve([a, b, end])],
                None => {
                    let first = columns.of[pair.0].map_or(0, |of| of + 1);
                    let last = columns.of[pair.1].unwrap_or(first);
                    let places: Vec<&[(f32, f32)]> = free[first..last].iter().map(Vec::as_slice).collect();
                    let heights: Vec<f32> = (first..last).map(|column| straight(line, column)).collect();
                    bound.push((line, first, curve::channels(start.y, end.y, &places, &heights)));
                    Vec::new()
                }
            });
        }
        for (line, first, chosen) in &bound {
            let gates: Vec<Gate> = chosen
                .iter()
                .enumerate()
                .map(|(passed, &place)| {
                    let column = first + passed;
                    let (top, bottom) = free[column][place];
                    // The lines that share this place keep their order in it.
                    let here = |other: usize| (straight(other, column), other);
                    let shares = bound.iter().filter(|(_, first, chosen)| {
                        column.checked_sub(*first).and_then(|passed| chosen.get(passed)) == Some(&place)
                    });
                    let (mut over, mut under) = (0.0, 0.0);
                    for (other, ..) in shares.filter(|(other, ..)| other != line) {
                        if here(*other) < here(*line) {
                            over += 1.0;
                        } else {
                            under += 1.0;
                        }
                    }
                    let apart = APART.min((bottom - top) / (over + under + 1.0));
                    Gate {
                        across: (self.across.left(column), self.across.right(column)),
                        between: (top + over * apart, bottom - under * apart),
                    }
                })
                .collect();
            let (start, end) = self.ends(columns.forward[*line]);
            ways[*line] = curve::eased(start, end, &gates).into_iter().map(Step::Curve).collect();
        }
        ways
    }

    /// A line's start and its way to its end, from `ways` for a forward line.
    fn way(&self, columns: &Columns, pair: Pair, ways: &[Vec<Step>]) -> Option<(Point, Vec<Step>)> {
        let (start, end) = self.ends(pair);
        if let Ok(at) = columns.forward.binary_search(&pair) {
            return Some((start, ways[at].clone()));
        }
        let at = columns.back.binary_search(&pair).ok()?;
        Some((start, under(start, end, self.low(pair, at), self.bend())))
    }

    /// How far a line that goes back reaches into a gap.
    fn bend(&self) -> f32 {
        BEND.min(self.across.gap / 2.0 - 2.0)
    }

    /// How low the line of the pair `at` in `columns.back` runs.
    fn low(&self, pair: Pair, at: usize) -> f32 {
        self.heights.back[at].unwrap_or(self.middles[pair.0].y + self.across.square / 2.0 + OWN_LOOP)
    }

    /// Moves each line that goes back up to the first free place under the
    /// two tiles it joins, the shortest line first. One with no such place
    /// keeps its lane under everything.
    fn lift_returns(&mut self, columns: &Columns, covered: &[Rect]) {
        let mut lines: Vec<usize> = (0..columns.back.len())
            .filter(|&at| self.heights.back[at].is_some())
            .collect();
        let length = |at: usize| {
            let (start, end) = self.ends(columns.back[at]);
            start.x - end.x
        };
        lines.sort_by(|&a, &b| length(a).total_cmp(&length(b)).then(a.cmp(&b)));
        // A module's own loop does not move, so the others keep off it.
        let own = (0..columns.back.len()).filter(|&at| self.heights.back[at].is_none());
        let mut taken: Vec<(f32, f32, f32)> = own
            .map(|at| {
                let (start, end) = self.ends(columns.back[at]);
                (end.x, start.x, self.low(columns.back[at], at))
            })
            .collect();
        for at in lines {
            let pair = columns.back[at];
            let (start, end) = self.ends(pair);
            let lane = self.low(pair, at);
            let first = start.y.max(end.y) + self.across.square / 2.0 + OWN_LOOP;
            let apart = |low: f32| {
                let beside = |&(left, right, other): &(f32, f32, f32)| {
                    left < start.x && end.x < right && (other - low).abs() < APART
                };
                !taken.iter().any(beside)
            };
            let clear = |low: f32| {
                let mut now = start;
                under(start, end, low, self.bend()).into_iter().all(|step| {
                    let (a, b, to) = match step {
                        Step::Line(to) => (now, to, to),
                        Step::Curve([a, b, to]) => (a, b, to),
                    };
                    let from = std::mem::replace(&mut now, to);
                    curve::clears([from, a, b, to], covered, pair)
                })
            };
            let tried = (0..).map(|step| first + step as f32).take_while(|&low| low < lane);
            let low = tried.into_iter().find(|&low| apart(low) && clear(low)).unwrap_or(lane);
            taken.push((end.x, start.x, low));
            self.heights.back[at] = Some(low);
        }
    }
}

/// The places in a column where a line can pass, from the top: between its
/// squares and names, and over and under them all. There is always one.
fn free(columns: &Columns, column: usize, covered: &[Rect], height: f32) -> Vec<(f32, f32)> {
    let here = covered.iter().zip(&columns.of).filter(|(_, of)| **of == Some(column));
    let mut rects: Vec<&Rect> = here.map(|(rect, _)| rect).collect();
    rects.sort_by(|a, b| a.y.total_cmp(&b.y));
    let mut top = CLEAR;
    let mut places = Vec::new();
    for rect in rects {
        places.push((top, rect.y - CLEAR));
        top = rect.y + rect.height + CLEAR;
    }
    places.push((top, height - CLEAR));
    places.retain(|(top, bottom)| top <= bottom);
    if places.is_empty() {
        // Only a style with almost no room comes here. The line goes as low
        // as the picture allows.
        places.push((height, height));
    }
    places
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
