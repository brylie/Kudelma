//! The circle face (module-faces.md, The circle face): two outputs a quarter
//! cycle apart are the two coordinates of one dot, which goes round a circle
//! as wide as the sound is loud. The largest circle and the axes are still.
//! The circle, its dot, and the dot's lines to the axes are live, drawn by
//! the overlay.

use super::taps::Side;
use super::{FaceLayout, Picture};
use kudelma_style::{DARK, FaceCircle, SignalRole, Style};
use kudelma_ui::paint::Shape;
use kudelma_ui_core::{Color, Point, Rect, Size};

/// The face's geometry: layout, read from `DARK`.
const CIRCLE: FaceCircle = DARK.faces.circle;

/// The most dashes from the dot to one axis: a longer way has them farther
/// apart, so the overlay's count never grows.
const MOST_DASHES: f32 = 8.0;

/// What a circle face shows live.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct CircleLive {
    /// The circle's radius, from 0 in silence to 1 at the largest circle.
    pub level: f32,
    /// How far round its dot is, from 0 to 1, against the clock from the
    /// right.
    pub turn: f32,
}

/// The circle's centre and the radius of the largest one.
fn largest(layout: &FaceLayout) -> (Point, f32) {
    let area = layout.area;
    let radius = area.width.min(area.height) * 0.5 - CIRCLE.room;
    (Point::new(area.center_x(), area.center_y()), radius.max(0.0))
}

/// A circle's outline of `radius` round `centre`.
fn ring(centre: Point, radius: f32, line: f32, colour: Color) -> Shape {
    let rect = Rect::new(
        Point::new(centre.x - radius, centre.y - radius),
        Size::new(2.0 * radius, 2.0 * radius),
    );
    Shape::new(rect, radius, Color::TRANSPARENT, colour, line)
}

/// A plain filled box from `from` to `to`.
fn filled(from: Point, to: Point, colour: Color) -> Shape {
    let rect = Rect::new(from, Size::new(to.x - from.x, to.y - from.y));
    Shape::new(rect, 0.0, colour, Color::TRANSPARENT, 0.0)
}

/// The still picture: the largest circle and the two axes through its middle.
pub(crate) fn build(layout: &FaceLayout, style: &Style, out: &mut Picture<'_>) {
    let (centre, radius) = largest(layout);
    let (line, dim) = (style.faces.grid_width, style.faces.grid);
    let half = line * 0.5;
    out.shapes.push(filled(
        Point::new(centre.x - radius, centre.y - half),
        Point::new(centre.x + radius, centre.y + half),
        dim,
    ));
    out.shapes.push(filled(
        Point::new(centre.x - half, centre.y - radius),
        Point::new(centre.x + half, centre.y + radius),
        dim,
    ));
    out.shapes.push(ring(centre, radius, line, dim));
}

/// Where the dot is.
pub(crate) fn dot(layout: &FaceLayout, live: &CircleLive) -> Point {
    let (centre, largest) = largest(layout);
    let radius = largest * live.level.clamp(0.0, 1.0);
    let (up, across) = (live.turn * std::f32::consts::TAU).sin_cos();
    Point::new(centre.x + radius * across, centre.y - radius * up)
}

/// The dashes from `from` towards an axis `length` away, as boxes: down or up
/// where `upright`, and else across. A negative length goes the other way.
fn dashes(from: Point, length: f32, upright: bool, style: &Style) -> impl Iterator<Item = Shape> {
    let [dash, gap] = CIRCLE.dash;
    let (half, colour) = (style.faces.grid_width * 0.5, style.surfaces.text_dim);
    let count = ((length.abs() / (dash + gap)).ceil()).min(MOST_DASHES);
    // A long way takes the same number of dashes, farther apart.
    let step = if count > 0.0 { length.abs() / count } else { 0.0 };
    (0..count as usize).map(move |index| {
        let start = step * index as f32;
        let end = (start + dash).min(length.abs());
        let (near, far) = (start * length.signum(), end * length.signum());
        let (low, high) = (near.min(far), near.max(far));
        if upright {
            filled(
                Point::new(from.x - half, from.y + low),
                Point::new(from.x + half, from.y + high),
                colour,
            )
        } else {
            filled(
                Point::new(from.x + low, from.y - half),
                Point::new(from.x + high, from.y + half),
                colour,
            )
        }
    })
}

/// The moving part: the circle as wide as the sound is loud, the dot on it,
/// and the dot's dashed lines to both axes. In silence there is none.
pub(crate) fn marks(layout: &FaceLayout, live: &CircleLive, style: &Style) -> Vec<Shape> {
    let (centre, largest) = largest(layout);
    let radius = largest * live.level.clamp(0.0, 1.0);
    if radius <= 0.0 {
        return Vec::new();
    }
    let at = dot(layout, live);
    let mut shapes = vec![ring(centre, radius, CIRCLE.line, style.signal(SignalRole::Audio))];
    shapes.extend(dashes(at, centre.y - at.y, true, style));
    shapes.extend(dashes(at, centre.x - at.x, false, style));
    let half = CIRCLE.dot * 0.5;
    shapes.push(Shape::new(
        Rect::new(Point::new(at.x - half, at.y - half), Size::new(CIRCLE.dot, CIRCLE.dot)),
        half,
        style.faces.now,
        Color::TRANSPARENT,
        0.0,
    ));
    shapes
}

/// The outputs' names at the ends of their axes.
pub fn labels(layout: &FaceLayout, names: [&'static str; 3]) -> Vec<(&'static str, Point, Side)> {
    let (centre, radius) = largest(layout);
    let pad = super::WELL_PADDING;
    let [across, up, _] = names;
    vec![
        (across, Point::new(centre.x + radius + pad, centre.y), Side::Start),
        (
            up,
            Point::new(centre.x, centre.y - radius - CIRCLE.room * 0.5),
            Side::Centre,
        ),
    ]
}

/// What the circle's size is, by the output that carries it, with its value
/// now, and where the words start: the lower corner. In silence it is 0.00.
pub fn size_words(layout: &FaceLayout, names: [&'static str; 3], live: Option<&CircleLive>) -> (String, Point) {
    let level = live.map_or(0.0, |live| live.level);
    let at = Point::new(
        layout.area.x + super::WELL_PADDING,
        layout.area.y + layout.area.height - CIRCLE.room * 0.5,
    );
    (format!("{} {level:.2}", names[2]), at)
}

#[cfg(test)]
mod tests;
