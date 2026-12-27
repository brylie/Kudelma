//! The value bars: a bar for each value a module stores, in the order they
//! came, and a triangle under the one that leaves next (module-faces.md, The
//! value bars). The size and its handle are the still picture. The places,
//! the bars, and the words are live, so a push builds no tile again.

use super::taps::Side;
use super::{FaceLayout, HANDLE_SIZE, HandlePlace, Picture};
use crate::controls::{Pointing, wedge_in};
use kudelma_style::{DARK, SignalRole, Style};
use kudelma_ui::paint::Shape;
use kudelma_ui_core::{Color, Point, Rect, Size};

/// The row over the bars that the handle stands in.
pub(crate) const TOP_BAND: f32 = HANDLE_SIZE * 0.5 + DARK.faces.stored.raise;

/// The row under the bars for the triangle.
pub(crate) const FOOT_BAND: f32 = DARK.faces.stored.foot;

/// The still picture: what the handle's size says.
#[derive(Debug, Clone, PartialEq)]
pub struct ValueBarsPicture {
    /// The colour of the bars.
    pub signal: SignalRole,
    /// Where the size is as the module plays now, as one point, while an
    /// assignment moves it: its place from 0 to 1, then 1 where it is past
    /// the last place, or 0. Empty draws none.
    pub live: Vec<[f32; 2]>,
}

/// What the bars show now.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ValueBarsLive {
    /// The stored values, oldest first.
    pub bars: Vec<f32>,
    /// The value at the top of the plot.
    pub top: f32,
    /// How many places the row has.
    pub places: usize,
    /// True while the base line is in the middle, so bars can hang down.
    pub middle: bool,
    /// Which bar leaves next, from 0.
    pub next: Option<usize>,
    /// The words at the left of the row under the bars, longest first: the
    /// first that has room shows.
    pub words: Vec<String>,
    /// The words at its right: what the top of the plot is, "top 0.2". Empty
    /// while nothing is stored.
    pub scale: String,
}

impl ValueBarsLive {
    /// About how many shapes it builds: one for each place, and the
    /// triangle's.
    pub(crate) fn units(&self) -> u32 {
        u32::try_from(self.places + TRIANGLE_UNITS).unwrap_or(u32::MAX)
    }
}

/// About how many shapes the triangle builds.
const TRIANGLE_UNITS: usize = 12;

/// The centre of the size's handle: over the bars, so it covers none.
pub(crate) fn handle_centre(layout: &FaceLayout, place: HandlePlace) -> Point {
    let top = layout.at(place.x, 1.0);
    Point::new(top.x, top.y - TOP_BAND)
}

/// The middle of place `place` of `places`, from the plot's left.
fn centre(layout: &FaceLayout, place: usize, places: usize) -> f32 {
    let wide = layout.plot.width / places.max(1) as f32;
    layout.plot.x + (place as f32 + 0.5) * wide
}

/// How wide a bar is with `places` in the row: the place less its gap, up to
/// the widest.
fn width(layout: &FaceLayout, places: usize) -> f32 {
    let look = &DARK.faces.stored;
    let wide = layout.plot.width / places.max(1) as f32;
    let gap = (wide * look.gap).max(look.least_gap);
    (wide - gap).clamp(0.0, look.widest)
}

/// The upright line at the size, from its handle at `place` down to the foot
/// of the plot.
pub(super) fn size_line(layout: &FaceLayout, place: HandlePlace, style: &Style) -> Shape {
    let from = handle_centre(layout, place);
    let foot = layout.plot.y + layout.plot.height;
    let line = style.faces.stored.line;
    Shape::new(
        Rect::new(Point::new(from.x - line * 0.5, from.y), Size::new(line, foot - from.y)),
        0.0,
        style.surfaces.text_dim,
        Color::TRANSPARENT,
        0.0,
    )
}

/// The size's line where it divides the row, because more is stored than the
/// size allows, and the dashed one at the size that plays under an
/// assignment. At the row's end the line says nothing at rest, so it comes
/// with its handle.
pub(crate) fn build(
    layout: &FaceLayout,
    picture: &ValueBarsPicture,
    size: Option<HandlePlace>,
    style: &Style,
    pictures: &mut Picture<'_>,
) {
    if let Some(place) = size.filter(|place| place.shown && place.x < 1.0) {
        pictures.shapes.push(size_line(layout, place, style));
    }
    if let Some(&[at, past]) = picture.live.first() {
        super::notes::live_line(layout, at, style, pictures);
        if past != 0.0 {
            // On the line's inner side, where the well has room, and over
            // the bars.
            let clear = style.faces.handle.gap + style.faces.line.arrow_width;
            let tip = Point::new(layout.at(at, 1.0).x - past * clear, layout.plot.y - TOP_BAND);
            super::number_line::head(tip, past, style.roles.assignment, pictures.over);
        }
    }
}

/// The live marks: a bar for each value, a low mark for each empty place,
/// and the triangle under the value that leaves next.
pub(crate) fn marks(
    layout: &FaceLayout,
    picture: &ValueBarsPicture,
    live: &ValueBarsLive,
    style: &Style,
) -> Vec<Shape> {
    let look = &style.faces.stored;
    let plot = layout.plot;
    let foot = plot.y + plot.height;
    let (base, room) = if live.middle {
        (plot.y + plot.height * 0.5, plot.height * 0.5)
    } else {
        (foot, plot.height)
    };
    let wide = width(layout, live.places);
    let colour = style.signal(picture.signal);
    let mut shapes = Vec::with_capacity(live.places + TRIANGLE_UNITS);
    for place in 0..live.places {
        let left = centre(layout, place, live.places) - wide * 0.5;
        let (top, high, colour) = match live.bars.get(place) {
            Some(&value) => {
                let share = value / live.top.max(f32::MIN_POSITIVE);
                let high = (share.abs().min(1.0) * room).max(look.least);
                (if share < 0.0 { base } else { base - high }, high, colour)
            }
            None => (base - look.empty, look.empty, style.surfaces.text_dim),
        };
        shapes.push(Shape::new(
            Rect::new(Point::new(left, top), Size::new(wide, high)),
            0.0,
            colour,
            Color::TRANSPARENT,
            0.0,
        ));
    }
    if let Some(next) = live.next {
        let [base, depth] = look.triangle;
        let area = layout.area;
        let across = centre(layout, next, live.places);
        let across = across.clamp(area.x + base * 0.5, area.x + area.width - base * 0.5);
        let at = Point::new(across, foot + look.triangle_gap + depth * 0.5);
        shapes.extend(wedge_in(
            at,
            Pointing::Up,
            look.triangle,
            style.surfaces.text_dim,
            style,
        ));
    }
    shapes
}

/// The words in the row under the bars: the longest that has room beside
/// the scale's, and the scale's. Where not even the shortest has room, the
/// scale gives way.
pub(crate) fn labels<'a>(layout: &FaceLayout, live: &'a ValueBarsLive) -> Vec<(&'a str, Point, Side)> {
    let Some(row) = layout.readouts else {
        return Vec::new();
    };
    let wide = |text: &str| crate::scene::text_width(text, crate::tile_text::LABEL_SIZE);
    let room = row.width - wide(&live.scale) - DARK.chrome.space.gap;
    let beside = live.words.iter().find(|text| wide(text) <= room);
    let words = beside.or(live.words.last());
    let y = row.center_y();
    let scale = Some(live.scale.as_str()).filter(|text| !text.is_empty() && beside.is_some());
    let mut labels = Vec::from_iter(scale.map(|text| (text, Point::new(row.x + row.width, y), Side::End)));
    labels.extend(words.map(|text| (text.as_str(), Point::new(row.x, y), Side::Start)));
    labels
}

#[cfg(test)]
mod tests;
