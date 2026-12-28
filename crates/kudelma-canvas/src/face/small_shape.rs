//! The small shape of a response, in its output's port row between the name
//! and the jack (module-faces.md, Multimode Filter's responses): what tells
//! the lines of one graph apart with no hue.

use super::FaceValue;
use super::phase_ring::segment;
use crate::scene::ModuleView;
use kudelma_style::{DARK, Style};
use kudelma_ui::paint::Shape;
use kudelma_ui_core::Point;

/// What a response keeps, as its small shape says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResponseShape {
    /// What is below a frequency.
    LowPass,
    /// A narrow band, with a round top.
    BandPass,
    /// What is above a frequency.
    HighPass,
    /// All but a narrow band.
    Notch,
    /// What is between two frequencies, with a flat top.
    Between,
}

/// One of several responses in one graph, as its output's row shows it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PortResponse {
    /// Its small shape.
    pub shape: ResponseShape,
    /// Its place on the scale of hues, from 0 to 1, as its curve has.
    pub hue: f32,
}

/// Lines that each bend is drawn with.
const STEPS: u8 = 6;

/// A piece of a shape: a line's two ends, or a bend's two ends with its two
/// control points between them, in a box 1 wide and 1 high from its top left.
type Piece = &'static [[f32; 2]];

impl ResponseShape {
    /// Its line, from left to right.
    fn pieces(self) -> &'static [Piece] {
        match self {
            Self::LowPass => &[
                &[[0.0, 0.2], [0.45, 0.2]],
                &[[0.45, 0.2], [0.65, 0.2], [0.7, 0.5], [0.8, 1.0]],
            ],
            Self::BandPass => &[
                &[[0.05, 1.0], [0.25, 0.9], [0.35, 0.1], [0.5, 0.1]],
                &[[0.5, 0.1], [0.65, 0.1], [0.75, 0.9], [0.95, 1.0]],
            ],
            Self::HighPass => &[
                &[[0.2, 1.0], [0.3, 0.5], [0.35, 0.2], [0.55, 0.2]],
                &[[0.55, 0.2], [1.0, 0.2]],
            ],
            Self::Notch => &[
                &[[0.0, 0.2], [0.25, 0.2]],
                &[[0.25, 0.2], [0.45, 0.2], [0.45, 0.5], [0.5, 1.0]],
                &[[0.5, 1.0], [0.55, 0.5], [0.55, 0.2], [0.75, 0.2]],
                &[[0.75, 0.2], [1.0, 0.2]],
            ],
            Self::Between => &[
                &[[0.1, 1.0], [0.2, 0.4], [0.25, 0.2], [0.4, 0.2]],
                &[[0.4, 0.2], [0.6, 0.2]],
                &[[0.6, 0.2], [0.75, 0.2], [0.8, 0.4], [0.9, 1.0]],
            ],
        }
    }

    /// Its line's points, from left to right.
    fn points(self) -> Vec<[f32; 2]> {
        let mut points = Vec::new();
        for piece in self.pieces() {
            match *piece {
                [a, b, c, d] => points.extend((0..=STEPS).map(|i| {
                    let t = f32::from(i) / f32::from(STEPS);
                    let u = 1.0 - t;
                    let share = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
                    let along =
                        |axis: usize| share[0] * a[axis] + share[1] * b[axis] + share[2] * c[axis] + share[3] * d[axis];
                    [along(0), along(1)]
                })),
                _ => points.extend(piece.iter().copied()),
            }
        }
        points.dedup();
        points
    }
}

/// The room it takes in a port row, with the gap to the name.
pub(super) fn room() -> f32 {
    DARK.faces.small_shape.size[0] + DARK.faces.small_shape.gap
}

/// The small shapes of a tile's outputs: each in its curve's hue while
/// `value` draws that curve as heard, and else thin and grey, as the curve
/// is.
pub(crate) fn shapes(module: &ModuleView, value: Option<&FaceValue>, style: &Style) -> Vec<Shape> {
    let look = &style.faces.small_shape;
    let [width, height] = look.size;
    let mut shapes = Vec::new();
    for (index, port) in module.outputs.iter().enumerate() {
        let Some(response) = port.response else { continue };
        let heard = value.is_some_and(|value| value.curves.iter().any(|curve| curve.output == index));
        let (colour, line) = if heard {
            (style.scale(response.hue), look.line)
        } else {
            (style.faces.curve.unheard, style.canvas.controls.live_shape_line)
        };
        let jack = module.output_position(index);
        let left = jack.x - DARK.label_start(port.shape) - width;
        let at = |[x, y]: [f32; 2]| Point::new(left + x * width, jack.y + (y - 0.5) * height);
        let points: Vec<Point> = response.shape.points().into_iter().map(at).collect();
        shapes.extend(points.windows(2).map(|ends| segment(ends[0], ends[1], line, colour)));
    }
    shapes
}

#[cfg(test)]
mod tests;
