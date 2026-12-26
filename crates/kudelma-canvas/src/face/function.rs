//! A function curve: an output as a function of one input, at the second
//! input the module reads now, and a white dot where the first one is
//! (module-faces.md, The function curve). The axes and their names are the
//! still picture. The curve, the dot, and the words are live and come
//! together, so the dot never leaves its curve and a moving input builds no
//! tile again.

use super::taps::Side;
use super::{FaceLayout, capsule};
use kudelma_style::{DARK, SignalRole, Style};
use kudelma_ui::paint::Shape;
use kudelma_ui_core::{Color, Point, Rect, Size};

/// The space between the axes' words and the plot.
const LABEL_GAP: f32 = DARK.chrome.space.gap;

/// The height of a line of an axis's words.
const TEXT: f32 = crate::tile_text::LABEL_SIZE * super::LINE_HEIGHT;

/// The row under the plot for the ends of the axis across.
pub const LABEL_BAND: f32 = DARK.faces.handle.apart + TEXT;

/// The width kept left of the plot for the ends of the axis up, "Out 1" the
/// widest.
pub(crate) fn label_column() -> f32 {
    crate::scene::text_width("Out 3", crate::tile_text::LABEL_SIZE) + LABEL_GAP
}

/// The space kept free round the plot, so a flat curve at an end is drawn
/// at its whole width.
const EDGE: f32 = DARK.faces.curve.width * 0.5 + DARK.faces.curve.lines.edge_gap;

/// `plot` with [`EDGE`] taken off each side.
pub(crate) fn clear(plot: Rect) -> Rect {
    Rect::new(
        Point::new(plot.x + EDGE, plot.y + EDGE),
        Size::new((plot.width - 2.0 * EDGE).max(0.0), (plot.height - 2.0 * EDGE).max(0.0)),
    )
}

/// The still picture: the axes.
#[derive(Debug, Clone, PartialEq)]
pub struct FunctionPicture {
    /// The colour of the output's signal.
    pub signal: SignalRole,
    /// The two ends of the axis across, low then high: "−1" and "A 1".
    pub across: [String; 2],
    /// The two ends of the axis up, low then high: "−1" and "Out 1".
    pub up: [String; 2],
    /// The place of 0 across and up, from 0 to 1, where a thin line stands.
    /// `None` for an axis with no 0 inside it.
    pub zero: [Option<f32>; 2],
}

/// What a function curve shows now.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FunctionLive {
    /// The curve, as lines through places on the axes from 0 to 1. More than
    /// one where it leaves the plot or has a gap.
    pub curve: Vec<Vec<[f32; 2]>>,
    /// What the curve was worked out from: the module's parameters, then the
    /// second input. The app compares with it, and the canvas never reads it.
    pub drawn: Vec<f32>,
    /// The dot, at the input across and the output up. `None` before both
    /// inputs have a value.
    pub dot: Option<[f32; 2]>,
    /// Which end each axis's value is past: -1 for its low end, 1 for its
    /// high one, 0 for neither.
    pub past: [f32; 2],
    /// The row under the plot: "A 0.64, B 2.00, Out 0.41".
    pub words: String,
}

impl FunctionLive {
    /// About how many shapes it builds: one for each piece of the curve, the
    /// dot, and the line and the arrow by it.
    pub(crate) fn units(&self) -> u32 {
        let pieces: usize = self.curve.iter().map(|line| line.len().saturating_sub(1)).sum();
        u32::try_from(pieces + DOT_UNITS).unwrap_or(u32::MAX)
    }
}

/// About how many shapes the dot builds, with its dashed line and an arrow.
const DOT_UNITS: usize = 20;

/// The still picture: a thin line at 0 on each axis that has 0 inside it.
/// At the Reduced step the curve stands alone.
pub(crate) fn build(
    layout: &FaceLayout,
    picture: &FunctionPicture,
    full: bool,
    style: &Style,
    shapes: &mut Vec<Shape>,
) {
    if !full {
        return;
    }
    let plot = layout.plot;
    let width = style.faces.grid_width;
    let mut line = |at: Point, size: Size| {
        shapes.push(Shape::new(
            Rect::new(at, size),
            0.0,
            style.faces.grid,
            Color::TRANSPARENT,
            0.0,
        ));
    };
    let [across, up] = picture.zero;
    if let Some(x) = across {
        let at = Point::new(layout.at(x, 0.0).x - width * 0.5, plot.y);
        line(at, Size::new(width, plot.height));
    }
    if let Some(y) = up {
        let at = Point::new(plot.x, layout.at(0.0, y).y - width * 0.5);
        line(at, Size::new(plot.width, width));
    }
}

/// The live marks: the curve, and at the Full step a dashed line from the
/// dot down to the axis across, the arrow of a value past an end, and the
/// dot on top.
pub(crate) fn marks(
    layout: &FaceLayout,
    picture: &FunctionPicture,
    live: &FunctionLive,
    full: bool,
    style: &Style,
) -> Vec<Shape> {
    let (width, colour) = (style.faces.curve.width, style.signal(picture.signal));
    let mut shapes = Vec::new();
    for line in &live.curve {
        let points: Vec<Point> = line.iter().map(|&[x, y]| layout.at(x, y)).collect();
        shapes.extend(points.windows(2).map(|pair| capsule(pair[0], pair[1], width, colour)));
    }
    let Some([x, y]) = live.dot.filter(|_| full) else {
        return shapes;
    };
    let now = style.faces.now;
    let at = layout.at(x, y);
    let foot = layout.at(x, 0.0);
    let thin = style.canvas.controls.live_shape_line;
    shapes.extend(
        crate::controls::live_dashes(&[at, foot], style)
            .into_iter()
            .map(|(from, to)| capsule(from, to, thin, now)),
    );
    // A value past an end of both axes has the arrow of the input alone.
    let [across, up] = live.past;
    if across != 0.0 {
        arrow(at, [across, 0.0], style, &mut shapes);
    } else if up != 0.0 {
        arrow(at, [0.0, -up], style, &mut shapes);
    }
    let size = style.faces.contour.dot;
    shapes.push(Shape::new(
        Rect::new(Point::new(at.x - size * 0.5, at.y - size * 0.5), Size::new(size, size)),
        size * 0.5,
        now,
        style.surfaces.face_well,
        style.faces.contour.dot_edge,
    ));
    shapes
}

/// An arrow head beside the dot at `at`, on its inner side, where the plot
/// has room, pointing along `[x, y]` to the end that the value is past.
fn arrow(at: Point, [dx, dy]: [f32; 2], style: &Style, shapes: &mut Vec<Shape>) {
    let look = &style.faces.line;
    let clear = style.faces.contour.dot * 0.5 + style.faces.handle.gap + look.arrow_width;
    let tip = Point::new(at.x - dx * clear, at.y - dy * clear);
    for side in [-1.0, 1.0] {
        let back = Point::new(
            tip.x - (dx + side * dy) * look.arrow_head,
            tip.y - (dy + side * dx) * look.arrow_head,
        );
        shapes.push(capsule(back, tip, look.arrow_width, style.faces.now));
    }
}

/// The names and the ends of the axes: across under the plot's corners, and
/// up beside them.
pub fn labels<'a>(layout: &FaceLayout, picture: &'a FunctionPicture) -> Vec<(&'a str, Point, Side)> {
    let plot = layout.plot;
    let (left, right, foot) = (plot.x, plot.x + plot.width, plot.y + plot.height);
    let under = foot + LABEL_BAND - TEXT * 0.5;
    let beside = left - LABEL_GAP;
    let [a_low, a_high] = &picture.across;
    let [out_low, out_high] = &picture.up;
    vec![
        (a_low.as_str(), Point::new(left, under), Side::Start),
        (a_high.as_str(), Point::new(right, under), Side::End),
        (out_low.as_str(), Point::new(beside, foot - TEXT * 0.5), Side::End),
        (out_high.as_str(), Point::new(beside, plot.y + TEXT * 0.5), Side::End),
    ]
}

#[cfg(test)]
mod tests;
