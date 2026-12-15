//! A step grid's keys layout: one octave of a piano, each key a cell of its
//! own (panel-widgets.md, Step grid, Layouts, Keys). Five upper keys stand
//! over seven taller lower keys, and no key lies over another, so every key
//! is a whole rectangle to see and to press.

use super::{GridPlace, GridView};
use crate::scene::GRID;
use loom_style::Style;
use loom_ui::paint::Shape;
use loom_ui_core::{Point, Rect, Size};

/// Keys in the octave, as loom-core's `KEYS`.
const KEYS: u8 = 12;

/// Width and height of the keys and the rows of marks over and under them,
/// in grid units, as loom-core's `KEYS_UNITS`.
pub(super) const KEYS_UNITS: (u8, u8) = (14, 7);

/// Each key's left edge, in grid units, and whether it is an upper key,
/// in pitch order from C.
const PLACES: [(u8, bool); KEYS as usize] = [
    (0, false),
    (1, true),
    (2, false),
    (3, true),
    (4, false),
    (6, false),
    (7, true),
    (8, false),
    (9, true),
    (10, false),
    (11, true),
    (12, false),
];

/// The set of notes a keys grid shows: what its cells are called, and which
/// one is the root.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GridNotes {
    /// Each cell's name in words, such as "E flat", from the first.
    pub names: Vec<String>,
    /// The cell that is the root, which can be off, if the grid shows one.
    pub root: Option<usize>,
}

/// What a root cell adds to its words: "E flat, on, root".
pub const ROOT_WORD: &str = "root";

/// True for a key of the upper row: its outer side is its top, and a lower
/// key's is its bottom.
pub(crate) fn is_upper(key: usize) -> bool {
    PLACES.get(key).is_some_and(|(_, upper)| *upper)
}

/// A mark on the outer side of `key`, whose drawn rectangle is `drawn`:
/// `size`, centred on the key and `gap` away from it.
pub(crate) fn outside(key: usize, drawn: Rect, size: Size, gap: f32) -> Rect {
    let y = if is_upper(key) {
        drawn.y - gap - size.height
    } else {
        drawn.y + drawn.height + gap
    };
    Rect::new(Point::new(drawn.center_x() - size.width * 0.5, y), size)
}

/// The square or rectangle that takes a press of `key`, on keys whose top
/// left corner is at `origin`. A key past the octave is placed at the last.
pub(super) fn key_rect(origin: Point, key: usize) -> Rect {
    let (left, upper) = PLACES[key.min(PLACES.len() - 1)];
    // Row 0 is for marks, then two rows of upper keys and three of lower.
    let (top, height) = if upper { (1.0, 2.0) } else { (3.0, 3.0) };
    Rect::new(
        Point::new(origin.x + f32::from(left) * GRID, origin.y + top * GRID),
        Size::new(2.0 * GRID, height * GRID),
    )
}

/// The key whose rectangle holds `point`.
pub(super) fn key_at(origin: Point, point: Point) -> Option<usize> {
    (0..PLACES.len()).find(|&key| key_rect(origin, key).contains(point))
}

/// The keys a pointer passes over on its way from `from` to `to`, in the
/// order it meets them, once for each visit: a fast drag skips none.
pub(crate) fn passed(view: &GridView, place: GridPlace, from: Point, to: Point) -> Vec<usize> {
    let way = to - from;
    // Less than a third of a key's width between two looks.
    let looks = (way.x.hypot(way.y) / (GRID * 0.5)).ceil().clamp(1.0, 1000.0) as usize;
    let mut keys = Vec::new();
    for look in 0..=looks {
        let part = look as f32 / looks as f32;
        let at = Point::new(from.x + way.x * part, from.y + way.y * part);
        let key = key_at(place.origin, at).filter(|&key| key < usize::from(view.across));
        if let Some(key) = key
            && keys.last() != Some(&key)
        {
            keys.push(key);
        }
    }
    keys
}

/// The root's bar, on the outer side of the key `root`: a small bar in
/// `text_dim`, clear of the playing strip, so it never moves when the root
/// plays.
pub(super) fn root_bar(view: &GridView, place: GridPlace, root: usize, style: &Style) -> Shape {
    let controls = &style.canvas.controls;
    let drawn = view.cell_rect(place, 0, root).expand(-controls.cell_inset);
    let [width, height] = controls.root_bar;
    let bar = outside(root, drawn, Size::new(width, height), controls.root_bar_gap);
    let colour = style.surfaces.text_dim;
    Shape::new(bar, 0.0, colour, colour, 0.0)
}
