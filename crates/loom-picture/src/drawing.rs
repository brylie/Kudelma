//! A level turned into boxes, lines, and text, at the scale that fits a
//! given width.

use crate::{Level, LevelTile, LinkKind};
use loom_style::text::{fit_label, text_width};
use loom_style::{Icon, Style};
use loom_ui_core::{Color, Point, Rect, Size};
use std::collections::BTreeMap;

/// The space around the tiles, in finished pixels.
const MARGIN: f32 = 16.0;
/// The space between a tile's edge and its name, in finished pixels.
const INSET: f32 = 4.0;
/// The least space between a name's last baseline and its tile's bottom
/// edge, in finished pixels.
const UNDER_NAME: f32 = 2.0;
/// The most lines a name takes.
const MOST_LINES: usize = 3;
/// The least and the most a line leaves its tile sideways before it turns.
const PULL: (f32, f32) = (12.0, 40.0);

/// How large a picture may be.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fit {
    /// The width to fit, in finished pixels.
    pub width: f32,
    /// The smallest scale. A level too wide for `width` at this scale
    /// gives a wider picture.
    pub least_scale: f32,
}

impl Fit {
    /// The library site's: the width of its pages' text column.
    pub const SITE: Self = Self {
        width: 928.0,
        least_scale: 0.3,
    };
}

/// A tile as drawn.
#[derive(Debug, Clone, PartialEq)]
pub struct DrawnTile {
    /// Its box.
    pub bounds: Rect,
    /// Its whole name.
    pub title: String,
    /// The name's lines as they fit, each with its baseline's left end.
    pub lines: Vec<(Point, String)>,
    /// Its family's icon and the square it fills, where there is room.
    pub icon: Option<(Rect, Icon)>,
}

/// A line from one tile to another: a curve with two control points.
#[derive(Debug, Clone, PartialEq)]
pub struct DrawnLine {
    /// Its start, its two control points, and its end.
    pub points: [Point; 4],
    /// Its colour.
    pub colour: Color,
    /// Its thickness.
    pub width: f32,
    /// The length of its marks and of the gaps between them, or `None` for
    /// a solid line.
    pub dash: Option<f32>,
}

/// How strongly a line shows where it passes behind a tile. Enough to follow
/// it, and little enough that a name over it stays easy to read (at least
/// 4.5:1 in the style's colours).
pub const BEHIND: f32 = 0.35;

/// A picture, ready to draw: the lines, the tiles' boxes over them, the
/// lines again at [`BEHIND`] inside the boxes, then the names and icons.
#[derive(Debug, Clone, PartialEq)]
pub struct Drawing {
    /// Its size in finished pixels.
    pub size: Size,
    /// The size of every name.
    pub text_size: f32,
    /// The lines.
    pub lines: Vec<DrawnLine>,
    /// The tiles.
    pub tiles: Vec<DrawnTile>,
}

impl Drawing {
    /// Draws `level` in `style`, at the largest scale up to 1 that fits.
    pub fn new(level: &Level, style: &Style, fit: Fit) -> Self {
        let world = bounds(&level.tiles);
        let room = (fit.width - 2.0 * MARGIN).max(1.0);
        let scale = (room / world.width.max(1.0)).min(1.0).max(fit.least_scale);
        let project = |rect: Rect| {
            let at = Point::new(MARGIN + (rect.x - world.x) * scale, MARGIN + (rect.y - world.y) * scale);
            Rect::new(at, rect.size() * scale)
        };
        let text_size = style.type_scale.small.max(style.type_scale.control * scale);
        let boxes: BTreeMap<u32, Rect> = level.tiles.iter().map(|tile| (tile.id, project(tile.bounds))).collect();
        let map = &style.canvas.map;
        let lines = level.links.iter().filter_map(|link| {
            let (from, to) = (boxes.get(&link.from)?, boxes.get(&link.to)?);
            let (colour, width, dash) = match link.kind {
                LinkKind::Cable { stereo } => {
                    let width = if stereo { map.stereo_line } else { map.line };
                    (style.signal(link.signal), width, None)
                }
                LinkKind::Modulation { enabled } => {
                    let dash = if enabled { map.dash } else { map.off_dash };
                    (style.roles.assignment, map.line, Some(dash))
                }
            };
            Some(DrawnLine {
                points: curve(*from, *to),
                colour,
                width,
                dash,
            })
        });
        Self {
            size: Size::new(world.width * scale + 2.0 * MARGIN, world.height * scale + 2.0 * MARGIN),
            text_size,
            lines: lines.collect(),
            tiles: level
                .tiles
                .iter()
                .map(|tile| draw_tile(tile, boxes[&tile.id], text_size, style))
                .collect(),
        }
    }
}

/// The box around every tile.
fn bounds(tiles: &[LevelTile]) -> Rect {
    let mut boxes = tiles.iter().map(|tile| tile.bounds);
    let Some(first) = boxes.next() else {
        return Rect::new(Point::ORIGIN, Size::new(0.0, 0.0));
    };
    boxes.fold(first, |all, tile| {
        let (left, top) = (all.x.min(tile.x), all.y.min(tile.y));
        let right = (all.x + all.width).max(tile.x + tile.width);
        let bottom = (all.y + all.height).max(tile.y + tile.height);
        Rect::new(Point::new(left, top), Size::new(right - left, bottom - top))
    })
}

/// From the middle of the source's right edge to the middle of the
/// target's left edge.
fn curve(from: Rect, to: Rect) -> [Point; 4] {
    let start = Point::new(from.x + from.width, from.y + from.height / 2.0);
    let end = Point::new(to.x, to.y + to.height / 2.0);
    let pull = ((end.x - start.x).abs() / 2.0).clamp(PULL.0, PULL.1);
    [
        start,
        Point::new(start.x + pull, start.y),
        Point::new(end.x - pull, end.y),
        end,
    ]
}

/// A tile's box with its name and, where there is room, its icon.
fn draw_tile(tile: &LevelTile, bounds: Rect, text_size: f32, style: &Style) -> DrawnTile {
    let line_height = text_size * style.type_scale.line_height;
    let room = bounds.height - 2.0 * INSET;
    // The last line may reach into the inset, as no letter of it needs the
    // whole line height. At least one: a tile is never without its name.
    let baseline = |line: usize| INSET + line as f32 * line_height + text_size;
    let most = (1..=MOST_LINES)
        .rev()
        .find(|&lines| baseline(lines - 1) <= bounds.height - UNDER_NAME)
        .unwrap_or(1);
    let width = bounds.width - 2.0 * INSET;
    let names = wrap(&tile.name, tile.number, width, text_size, most);
    let used = names.len() as f32 * line_height;
    let side = style.icons.row;
    let icon = tile
        .icon
        .and_then(|name| style.icon(name))
        .filter(|_| used + INSET + side <= room && side <= bounds.width - 2.0 * INSET)
        .map(|icon| {
            let at = Point::new(bounds.x + INSET, bounds.y + INSET + used + INSET);
            (Rect::new(at, Size::new(side, side)), icon)
        });
    let lines = names
        .into_iter()
        .enumerate()
        .map(|(line, text)| (Point::new(bounds.x + INSET, bounds.y + baseline(line)), text));
    DrawnTile {
        bounds,
        title: tile.title(),
        lines: lines.collect(),
        icon,
    }
}

/// A name broken at its spaces into at most `most` lines, cut with "…" where
/// it does not fit. The number is always whole.
pub(crate) fn wrap(name: &str, number: Option<u32>, width: f32, size: f32, most: usize) -> Vec<String> {
    let number = number.map(|number| number.to_string());
    let words: Vec<&str> = name.split_whitespace().chain(number.as_deref()).collect();
    let mut lines: Vec<Vec<&str>> = Vec::new();
    for word in words {
        match lines.last_mut() {
            Some(line) if text_width(&format!("{} {word}", line.join(" ")), size) <= width => line.push(word),
            _ => lines.push(vec![word]),
        }
    }
    let rest = lines.split_off(most.saturating_sub(1).min(lines.len()));
    let mut lines: Vec<String> = lines
        .iter()
        .map(|line| fit_label(&line.join(" "), width, size).into_owned())
        .collect();
    let mut last: Vec<&str> = rest.into_iter().flatten().collect();
    if last.is_empty() {
        return lines;
    }
    let whole = last.join(" ");
    if text_width(&whole, size) <= width {
        lines.push(whole);
        return lines;
    }
    let Some(number) = &number else {
        lines.push(fit_label(&whole, width, size).into_owned());
        return lines;
    };
    last.pop();
    let end = format!(" {number}");
    let start = fit_label(&last.join(" "), width - text_width(&end, size), size).into_owned();
    lines.push(if last.is_empty() { number.clone() } else { start + &end });
    lines
}
