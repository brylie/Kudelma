//! The keyboard under a chain: the range its notes come from as a band over
//! the keys, a handle on each end, and the key of the note now
//! (module-faces.md, The chain form, The range).

use super::Side;
use crate::face::chord_keys::{key_count, key_rect};
use crate::face::{FaceLayout, HANDLE_SIZE, HandlePlace};
use crate::keys::{KEYS, is_black};
use kudelma_style::{DARK, SignalRole, Style};
use kudelma_ui::paint::Shape;
use kudelma_ui_core::{Color, Point, Rect, Size};

/// How many octaves the keyboard shows.
const OCTAVES: u8 = 6;

/// How many keys it has: C1 to C7.
pub const STRIP_KEYS: usize = key_count(OCTAVES);

/// The names under the keys, each with its key.
const NAMES: [(&str, usize); 4] = [("C1", 0), ("C3", 2 * KEYS), ("C5", 4 * KEYS), ("C7", 6 * KEYS)];

/// What the keyboard shows. Keys are counted from C1.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChainStrip {
    /// The range's lowest and highest key. The highest may be past the last
    /// key: the band then runs to the edge with an arrow.
    pub range: [usize; 2],
    /// The key of the note now, where it is on the keyboard.
    pub now: Option<usize>,
}

/// The keyboard's whole height: the band's row, the keys, and their names.
/// Layout, so a handle sits where the band is drawn.
pub(super) fn height() -> f32 {
    let chain = &DARK.faces.chain;
    chain.strip_band + chain.strip_keys + DARK.faces.readout_row
}

/// The keys' area, at the plot's foot over their names. Past the last key it
/// leaves a handle's room, so the handle of a range that goes on past C7
/// stands beside the handle on C7.
fn keys_area(layout: &FaceLayout) -> Rect {
    let plot = layout.plot;
    let top = plot.y + plot.height - height() + DARK.faces.chain.strip_band;
    let room = HANDLE_SIZE + DARK.faces.handle.gap;
    Rect::new(
        Point::new(plot.x, top),
        Size::new((plot.width - room).max(0.0), DARK.faces.chain.strip_keys),
    )
}

/// A handle's place on key `key`: its share of the keyboard, over 1 past
/// the last key.
pub fn strip_place(key: usize) -> HandlePlace {
    HandlePlace {
        x: key as f32 / (STRIP_KEYS - 1) as f32,
        y: 0.0,
        shown: true,
        lifted: None,
    }
}

/// The middle of key `key` across, or the plot's right edge past the last.
fn across(layout: &FaceLayout, key: usize) -> f32 {
    if key >= STRIP_KEYS {
        return layout.plot.x + layout.plot.width;
    }
    key_rect(keys_area(layout), OCTAVES, key, &DARK).center_x()
}

/// The point of the band over key `key`.
fn over(layout: &FaceLayout, key: usize) -> Point {
    let row = keys_area(layout).y - DARK.faces.chain.strip_band * 0.5;
    Point::new(across(layout, key), row)
}

/// The centre of a handle at `place`, on the band.
pub(in crate::face) fn handle_centre(layout: &FaceLayout, place: HandlePlace) -> Point {
    over(layout, (place.x * (STRIP_KEYS - 1) as f32).round().max(0.0) as usize)
}

/// The keys, the key of the note now lit, and the band over them, with an
/// arrow where the range goes on past the last key.
pub(super) fn build(layout: &FaceLayout, strip: &ChainStrip, style: &Style, shapes: &mut Vec<Shape>) {
    let area = keys_area(layout);
    // The black keys stand over the white ones.
    for black in [false, true] {
        for key in (0..STRIP_KEYS).filter(|key| is_black(key % KEYS) == black) {
            let colour = if strip.now == Some(key) {
                style.faces.now
            } else if black {
                style.surfaces.slot
            } else {
                style.faces.keys.chord_white
            };
            let rect = key_rect(area, OCTAVES, key, style);
            shapes.push(Shape::new(rect, 0.0, colour, Color::TRANSPARENT, 0.0));
        }
    }
    let [from, to] = strip.range.map(|key| over(layout, key));
    shapes.push(super::segment(
        from,
        to,
        style.faces.line.dot,
        style.trace_faint(SignalRole::Pitch),
    ));
    if strip.range[1] >= STRIP_KEYS {
        // On the inner side of the handle at the edge, which would cover it.
        let line = &style.faces.line;
        let tip = to.x - HANDLE_SIZE * 0.5 - style.faces.handle.gap - line.arrow_width;
        super::super::number_line::head(Point::new(tip, to.y), 1.0, style.signal(SignalRole::Pitch), shapes);
    }
}

/// The names of every second C, centred under its key.
pub(super) fn labels(layout: &FaceLayout, style: &Style, out: &mut Vec<(&str, Point, Side)>) {
    let area = keys_area(layout);
    let y = area.y + area.height + style.faces.readout_row * 0.5;
    out.extend(NAMES.map(|(name, key)| {
        // The first name starts at the keys' left end, inside the well.
        let (x, side) = match key {
            0 => (area.x, Side::Start),
            _ => (across(layout, key), Side::Centre),
        };
        (name, Point::new(x, y), side)
    }));
}
