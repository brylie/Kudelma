//! The blend face (module-faces.md, The blend face): how loud each of two
//! inputs is at every place of the control that blends them, and an upright
//! line where the control stands. It is a still picture, built on change.

use super::taps::Side;
use super::{FaceLayout, FaceValue, Picture};
use crate::trace::Segment;
use kudelma_style::{DARK, SignalRole, Style};
use kudelma_ui::paint::Shape;
use kudelma_ui_core::{Color, Point, Rect, Size};

/// What a blend face draws beyond its curve, which is the first input's gain.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BlendPicture {
    /// The second input's gain, on the curve's axes: thin, where the first
    /// is thick, so the two part without colour.
    pub second: Vec<[f32; 2]>,
    /// Where the control's line crosses each curve.
    pub crossings: [[f32; 2]; 2],
    /// The two inputs' names, first the one heard with the control at 0.
    pub names: [String; 2],
    /// The control's line where a modulation has moved it, dashed; empty
    /// while it stands on the set one.
    pub live: Vec<[f32; 2]>,
}

/// A round mark `across` wide centred on `at`.
fn round(at: Point, across: f32, fill: Color, line: Color, width: f32) -> Shape {
    let half = across * 0.5;
    let rect = Rect::new(Point::new(at.x - half, at.y - half), Size::new(across, across));
    Shape::new(rect, half, fill, line, width)
}

/// The still picture: the two gains, the upright line where the control
/// stands, and at the Full step the rings where it crosses them. The names
/// are the tile's words ([`labels`]).
pub(crate) fn build(
    layout: &FaceLayout,
    value: &FaceValue,
    picture: &BlendPicture,
    full: bool,
    style: &Style,
    out: &mut Picture<'_>,
) {
    let (audio, min_px) = (style.signal(SignalRole::Audio), style.canvas.trace.min_px);
    let thin = style.canvas.controls.live_shape_line;
    let place = |line: &[[f32; 2]]| -> Vec<Point> { line.iter().map(|&[x, y]| layout.at(x, y)).collect() };
    let mut draw = |points: &[Point], width: f32| {
        out.lines.extend(
            points
                .windows(2)
                .map(|pair| Segment::with_width(pair[0], pair[1], audio, layout.area, width, min_px)),
        );
    };
    for curve in &value.curves {
        draw(&place(&curve.points), style.faces.curve.width);
    }
    draw(&place(&picture.second), thin);
    let [[mix, _], _] = picture.crossings;
    let stands = [layout.at(mix, 0.0), layout.at(mix, 1.0)];
    let white = style.surfaces.text;
    out.lines.push(Segment::with_width(
        stands[0],
        stands[1],
        white,
        layout.area,
        thin,
        min_px,
    ));
    let now = place(&picture.live);
    out.lines.extend(
        crate::controls::live_dashes(&now, style)
            .into_iter()
            .map(|(from, to)| Segment::with_width(from, to, style.roles.assignment, layout.area, thin, min_px)),
    );
    if !full {
        return;
    }
    let look = &style.faces.blend;
    for [x, y] in picture.crossings {
        out.over.push(round(
            layout.at(x, y),
            look.ring,
            Color::TRANSPARENT,
            style.surfaces.text,
            look.ring_line,
        ));
    }
}

/// The two inputs' names, each under the end where its curve is loudest, a
/// ring's width in, so the control's line at that end stands clear.
pub fn labels<'a>(layout: &FaceLayout, picture: &'a BlendPicture) -> Vec<(&'a str, Point, Side)> {
    let plot = layout.plot;
    let look = &DARK.faces.blend;
    let (ring, y) = (look.ring, plot.y + look.name);
    let [first, second] = [picture.names[0].as_str(), picture.names[1].as_str()];
    vec![
        (first, Point::new(plot.x + ring, y), Side::Start),
        (second, Point::new(plot.x + plot.width - ring, y), Side::End),
    ]
}

#[cfg(test)]
mod tests;
