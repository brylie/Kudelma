//! The body form of the State space face: what rings, how far it swings now,
//! and where it is struck (module-faces.md, The body form). The app turns the
//! module's display values into a [`BodyPicture`]; this file only places and
//! draws it.

use super::{FaceLayout, FacePicture, FaceValue, HandlePlace};
use loom_style::{SignalRole, Style};
use loom_ui::paint::Shape;
use loom_ui_core::{Color, Point, Rect, Size, Vector};

/// Pieces along a body: enough to look smooth at the largest face.
const PIECES: usize = 48;

/// Where a free bar's first mode stands still, as a share of its length from
/// each end: where its cords hold it.
const CORD: f32 = 0.2242;

/// `β L` of the first mode of a bar free at both ends, and its `σ`: the roots
/// in P. M. Morse, *Vibration and Sound*, 2nd ed., 1948.
const FREE: [f32; 2] = [4.730_041, 0.982_502_2];

/// `β L` of the first mode of a bar held at one end, and its `σ`, from the
/// same source.
const HELD: [f32; 2] = [1.875_104, 0.734_095_5];

/// What rings: its outline, and how it swings. Mirrors `loom_core::BodyShape`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum BodyShape {
    /// A bar free at both ends, over two cords.
    #[default]
    Bar,
    /// A tube hung by its top.
    Tube,
    /// A bowl on its foot.
    Bowl,
    /// A tine held at one end.
    Tine,
    /// A string from its bridge, on the left, to its nut, over a body.
    String,
}

/// What a body face draws.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BodyPicture {
    /// What rings.
    pub shape: BodyShape,
    /// How much of the sound comes from the body behind a string, from 0 to 1.
    pub glow: f32,
    /// The words at the top right: "Rings 0.7 s". Empty before the
    /// module has run.
    pub corner: String,
}

/// How a body moves now, which the overlay draws, so that a swing never builds
/// the tile's picture again (module-faces.md, The body form, Drawing).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct BodyLive {
    /// How far it swings, from 0 at rest to 1 for the widest swing.
    pub swing: f32,
}

/// One point along a body: where it rests, which way it swings, and its share
/// of the swing.
struct Station {
    at: Point,
    out: Vector,
    share: f32,
}

/// How far a free bar's first mode moves at `x` from 0 to 1, beside its end.
fn free_bar(x: f32) -> f32 {
    let [root, sigma] = FREE;
    let at = root * x;
    0.5 * (at.cosh() + at.cos() - sigma * (at.sinh() + at.sin()))
}

/// How far the first mode of a bar held at 0 moves at `x`, beside its free
/// end.
fn held_bar(x: f32) -> f32 {
    let [root, sigma] = HELD;
    let at = root * x;
    0.5 * (at.cosh() - at.cos() - sigma * (at.sinh() - at.sin()))
}

/// The points along `shape` in `plot`, left to right.
fn stations(plot: Rect, shape: BodyShape) -> Vec<Station> {
    (0..=PIECES)
        .map(|n| {
            let t = n as f32 / PIECES as f32;
            match shape {
                BodyShape::Bar | BodyShape::Tube | BodyShape::Tine | BodyShape::String => Station {
                    at: Point::new(plot.x + t * plot.width, plot.y + plot.height * 0.5),
                    out: Vector::new(0.0, -1.0),
                    share: match shape {
                        BodyShape::Tine => held_bar(t).abs(),
                        // Still at both ends, and widest in the middle.
                        BodyShape::String => (std::f32::consts::PI * t).sin().abs(),
                        _ => free_bar(t).abs(),
                    },
                },
                // Half an ellipse, open at the top. Its rim swings the most,
                // and its foot stands still.
                BodyShape::Bowl => {
                    let angle = std::f32::consts::PI * (1.0 - t);
                    let (across, down) = (plot.width * 0.18, plot.height * 0.8);
                    let out = Vector::new(angle.cos() / across, angle.sin() / down);
                    let length = out.x.hypot(out.y).max(f32::EPSILON);
                    Station {
                        at: Point::new(
                            plot.x + plot.width * 0.5 + across * angle.cos(),
                            plot.y + plot.height * 0.1 + down * angle.sin(),
                        ),
                        out: Vector::new(out.x / length, out.y / length),
                        share: angle.cos().powi(2),
                    }
                }
            }
        })
        .collect()
}

/// `station`'s place when it swings out by `by` px.
fn moved(station: &Station, by: f32) -> Point {
    Point::new(station.at.x + station.out.x * by, station.at.y + station.out.y * by)
}

/// The widest swing in px: up to the plot's edge for a straight body, and
/// less for a bowl, whose sides swing towards each other.
fn widest(plot: Rect, shape: BodyShape) -> f32 {
    match shape {
        BodyShape::Bar | BodyShape::Tube | BodyShape::Tine | BodyShape::String => plot.height * 0.45,
        BodyShape::Bowl => plot.height * 0.3,
    }
}

/// The body behind a string, in `plot`: round, from the bridge to a little past
/// the middle of the string, as a guitar's is.
fn sounding_body(plot: Rect) -> Rect {
    Rect::new(
        Point::new(plot.x, plot.y + plot.height * 0.1),
        Size::new(plot.width * 0.55, plot.height * 0.8),
    )
}

/// The body behind a string, which glows with its share of the sound.
fn behind(plot: Rect, picture: &BodyPicture, style: &Style) -> Shape {
    let rect = sounding_body(plot);
    Shape::new(
        rect,
        rect.height * 0.5,
        style.body_glow(picture.glow),
        style.surfaces.text_dim,
        style.faces.body.edge,
    )
}

/// The shapes of a body at rest, and where it is held. `full` is false at the
/// reduced zoom step, where the holds are left out (module-faces.md, The body
/// form, Reduced zoom).
pub(crate) fn build(layout: &FaceLayout, picture: &BodyPicture, full: bool, style: &Style, shapes: &mut Vec<Shape>) {
    if picture.shape == BodyShape::String {
        shapes.push(behind(layout.plot, picture, style));
    }
    rings(layout, picture, full, style, shapes);
}

/// What rings, and where it is held: the part that the overlay draws again over
/// a swing.
fn rings(layout: &FaceLayout, picture: &BodyPicture, full: bool, style: &Style, shapes: &mut Vec<Shape>) {
    let plot = layout.plot;
    let body = &style.faces.body;
    for pair in stations(plot, picture.shape).windows(2) {
        shapes.push(super::chain::segment(
            pair[0].at,
            pair[1].at,
            body.line,
            style.surfaces.text,
        ));
    }
    if !full {
        return;
    }
    let y = plot.y + plot.height * 0.5;
    let at = |x: f32| Point::new(plot.x + x * plot.width, y);
    let dot = |at: Point| {
        super::chain::dot(
            at,
            body.hold,
            style.surfaces.face_well,
            style.surfaces.text_dim,
            body.edge,
        )
    };
    let block = |x: f32| {
        Shape::new(
            Rect::new(
                Point::new(at(x).x - body.hold, y - body.hold * 2.0),
                Size::new(body.hold * 2.0, body.hold * 4.0),
            ),
            body.edge,
            style.surfaces.text_dim,
            Color::TRANSPARENT,
            0.0,
        )
    };
    match picture.shape {
        // Over its two cords.
        BodyShape::Bar => shapes.extend([CORD, 1.0 - CORD].map(|x| dot(at(x)))),
        // Hung by a cord near its top.
        BodyShape::Tube => shapes.push(dot(at(CORD * 0.5))),
        // Held in its bridge at one end.
        BodyShape::Tine => shapes.push(block(0.0)),
        // Tied to its bridge and its nut.
        BodyShape::String => shapes.extend([0.0, 1.0].map(block)),
        // It stands on its foot.
        BodyShape::Bowl => {}
    }
}

/// The overlay's shapes while the body swings, bottom to top: the band with its
/// edges, and then the body, its holds, and its handle again, so that the band
/// lies behind them. Nothing at rest. The edges are left out at the reduced
/// zoom step.
pub(crate) fn marks(layout: &FaceLayout, value: &FaceValue, live: BodyLive, full: bool, style: &Style) -> Vec<Shape> {
    let FacePicture::Body(picture) = &value.picture else {
        return Vec::new();
    };
    let reach = widest(layout.plot, picture.shape) * live.swing.clamp(0.0, 1.0);
    // A swing thinner than the body's line is hidden by it.
    if reach.is_nan() || reach < style.faces.body.line * 0.5 {
        return Vec::new();
    }
    let body = &style.faces.body;
    let stations = stations(layout.plot, picture.shape);
    let mut shapes = Vec::new();
    for pair in stations.windows(2) {
        // A rib across the band, as wide as the step to the next one, so the
        // ribs make one area.
        let step = pair[1].at - pair[0].at;
        let by = reach * (pair[0].share + pair[1].share) * 0.5;
        if step.y == 0.0 {
            // A straight body's ribs stand upright, so they can be square.
            let corner = moved(&pair[0], by);
            shapes.push(Shape::new(
                Rect::new(corner, Size::new(step.x, 2.0 * by)),
                0.0,
                body.band,
                Color::TRANSPARENT,
                0.0,
            ));
            continue;
        }
        // A slanted rib has round ends, which reach half its width past it.
        let width = step.x.hypot(step.y) + body.edge;
        let by = by - width * 0.5;
        if by > 0.0 {
            shapes.push(super::chain::segment(
                moved(&pair[0], -by),
                moved(&pair[0], by),
                width,
                body.band,
            ));
        }
    }
    if full {
        for side in [-1.0, 1.0] {
            for pair in stations.windows(2) {
                let [from, to] = [&pair[0], &pair[1]].map(|at| moved(at, side * reach * at.share));
                shapes.push(super::chain::segment(
                    from,
                    to,
                    body.edge,
                    style.signal(SignalRole::Audio),
                ));
            }
        }
    }
    rings(layout, picture, full, style, &mut shapes);
    if full {
        shapes.extend(super::handle_marks(layout, value, style));
    }
    shapes
}

/// The handle at `share` of a body, from its left end at 0 to its right end at
/// 1.
pub fn handle_place(share: f32, shown: bool) -> HandlePlace {
    HandlePlace {
        x: share.clamp(0.0, 1.0),
        y: 0.5,
        shown,
    }
}

/// Where the corner words go: they end at the plot's top right.
pub fn corner(layout: &FaceLayout) -> Point {
    Point::new(layout.plot.x + layout.plot.width, layout.plot.y)
}

#[cfg(test)]
mod tests;
