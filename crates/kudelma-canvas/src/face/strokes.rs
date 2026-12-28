//! A face's strokes: a line cut into marks and spaces, where a piece crosses
//! the plot's floor and top, how the curve that is set looks, the thicker line of a focused curve, and the
//! dashed line through a handle.

use super::{
    Archetype, FaceCurve, FaceLayout, FacePicture, FaceValue, HandlePlace, WELL_PADDING, contour, curve_pieces,
};
use kudelma_style::Style;
use kudelma_ui::paint::Shape;
use kudelma_ui_core::{Color, Point, Rect, Size};

/// A joined line's pieces (each with whether it is drawn) cut by `pattern`,
/// marks and spaces in turn, along the line's length from its start. An
/// undrawn piece still has its length, so a pattern keeps its place.
///
/// A piece draws as a capsule, which reaches half of `width` past each end,
/// so a mark is shortened by `width` and shows at its own length. A mark no
/// longer than `width` is a dot.
pub(crate) fn cut(pieces: &[(Point, Point, bool)], pattern: &[f32], width: f32) -> Vec<(Point, Point)> {
    let period: f32 = pattern.iter().sum();
    // A pattern shorter than the line is wide shows no space.
    if pattern.is_empty() || !period.is_finite() || period < width {
        return pieces
            .iter()
            .filter(|(.., drawn)| *drawn)
            .map(|&(from, to, _)| (from, to))
            .collect();
    }
    // Where each mark's capsule starts and ends in one period.
    let mut at = 0.0;
    let marks: Vec<(f32, f32)> = pattern
        .chunks(2)
        .map(|pair| {
            let (start, end) = (at, at + pair[0]);
            at += pair.iter().sum::<f32>();
            if pair[0] > width {
                (start + width * 0.5, end - width * 0.5)
            } else {
                let middle = (start + end) * 0.5;
                (middle, middle)
            }
        })
        .collect();
    let mut out = Vec::new();
    let mut start = 0.0;
    for &(from, to, drawn) in pieces {
        let delta = to - from;
        let length = delta.x.hypot(delta.y);
        let end = start + length;
        if drawn && length > 0.0 {
            let along = |at: f32| {
                let t = (at - start) / length;
                Point::new(from.x + delta.x * t, from.y + delta.y * t)
            };
            let mut base = (start / period).floor() * period;
            while base < end {
                for &(a, b) in &marks {
                    let (a, b) = (base + a, base + b);
                    if a == b {
                        // A dot belongs to the one piece its centre is on.
                        if start <= a && a < end {
                            out.push((along(a), along(a)));
                        }
                    } else if a.max(start) < b.min(end) {
                        out.push((along(a.max(start)), along(b.min(end))));
                    }
                }
                base += period;
            }
        }
        start = end;
    }
    out
}

/// Where a piece from height `y0` to height `y1` crosses the floor and the
/// top, in order, from 0 at the piece's start to 1 at its end. An edge it
/// does not cross is at one of its ends.
pub(super) fn crossings(y0: f32, y1: f32) -> [f32; 2] {
    let at = |edge: f32| {
        if y0 == y1 {
            0.0
        } else {
            ((edge - y0) / (y1 - y0)).clamp(0.0, 1.0)
        }
    };
    let (floor, top) = (at(0.0), at(1.0));
    [floor.min(top), floor.max(top)]
}

impl FaceValue {
    /// True for a still picture that a measured face shows in its trace's
    /// place, as a step answer: it is no snapshot, so it has no age and is not
    /// silent (module-faces.md, The step answer).
    pub fn stands_for_a_trace(&self) -> bool {
        matches!(self.picture, FacePicture::Wave(_))
    }

    /// The colour of the picture's main line, which its curves and its
    /// handles at rest take (module-faces.md, The look of a handle).
    pub(super) fn line_colour(&self, style: &Style) -> Color {
        match &self.picture {
            FacePicture::Contour(picture) => style.signal(picture.signal),
            FacePicture::Wave(picture) if picture.stack.is_some() => style.faces.now,
            FacePicture::Wave(picture) => picture.colour(style),
            FacePicture::StateSpace(picture) => style.signal(picture.signal),
            FacePicture::ValueBars(picture) => style.signal(picture.signal),
            FacePicture::Lane(_) => style.signal(kudelma_style::SignalRole::Gate),
            FacePicture::Bar(picture) if picture.span => style.signal(kudelma_style::SignalRole::Phase),
            FacePicture::Response
            | FacePicture::Moving(_)
            | FacePicture::Phase
            | FacePicture::Transfer(_)
            | FacePicture::LevelCurve(_)
            | FacePicture::Sweep(_)
            | FacePicture::Circle(_)
            | FacePicture::Field(_)
            | FacePicture::Decay(_)
            | FacePicture::Split(_)
            | FacePicture::Taps(_)
            | FacePicture::Stems(_)
            | FacePicture::Slopes(_)
            | FacePicture::Blend(_)
            | FacePicture::TimeTrace(_) => style.signal(kudelma_style::SignalRole::Audio),
            _ => style.surfaces.text,
        }
    }

    /// Whether the curve that is set falls back behind the live one, so one
    /// line is strong: the one that is heard. The curve of a filter with one
    /// response does (module-faces.md, One strong line). One of several
    /// responses keeps its hue, and a module that moves by itself has its own
    /// look.
    pub(crate) fn falls_back(&self) -> bool {
        matches!(self.picture, FacePicture::Response | FacePicture::Phase)
            && self.resting.is_empty()
            && matches!(self.curves.as_slice(), [only] if only.hue.is_none())
    }

    /// The colour and the width of `curve`, one of the response curves that
    /// are set, with `moved` true while a live curve lies over it. One in a
    /// picture with hues has its own. The curve of a module that moves by
    /// itself is white while the module is where it is set: it is then now
    /// (visual-system.md, A scale of hues).
    pub(super) fn set_look(&self, curve: &FaceCurve, moved: bool, style: &Style) -> (Color, f32) {
        let width = style.faces.curve.width;
        if !moved && matches!(self.picture, FacePicture::Moving(_)) {
            return (style.faces.now, style.faces.scale.now);
        }
        if moved && self.falls_back() {
            let faint = style.trace_faint(kudelma_style::SignalRole::Audio);
            return (faint, style.canvas.controls.live_shape_line);
        }
        let colour = curve
            .hue
            .map_or_else(|| self.line_colour(style), |hue| style.scale(hue));
        (colour, width)
    }

    /// Whether the picture keeps its handle at rest: a table's bar, which
    /// says which of its waves plays (module-faces.md, A table's waves).
    pub(crate) fn keeps_handle(&self) -> bool {
        matches!(&self.picture, FacePicture::Wave(picture) if picture.stack.is_some())
    }
}

/// The thicker line over a curve while its face has focus and it is the
/// response the handles sit on, or while its output's row has focus or the
/// pointer (G13), in its own colour: one turned capsule per piece, for the
/// overlay. None for a curve that falls back behind the live one while
/// `moved`, as the live one is then the strong line.
pub(crate) fn emphasis(
    layout: &FaceLayout,
    value: &FaceValue,
    curve: &FaceCurve,
    moved: bool,
    style: &Style,
) -> Vec<Shape> {
    if moved && value.falls_back() {
        return Vec::new();
    }
    let width = style.faces.curve.focus_width;
    let (colour, _) = value.set_look(curve, moved, style);
    // A contour's line past the plot's edge is cut there, as its picture
    // is (module-faces.md, The contour form).
    let cut;
    let curve = if let FacePicture::Contour(_) = &value.picture {
        cut = FaceCurve {
            points: contour::cut_at(&curve.points, contour::emphasis_limit(layout, &curve.points, style)),
            ..curve.clone()
        };
        &cut
    } else {
        curve
    };
    curve_pieces(layout, curve, width, style)
        .into_iter()
        .map(|(from, to)| capsule(from, to, width, colour))
        .collect()
}

/// A line from `from` to `to` as a shape, for the overlay: a turned capsule
/// `width` wide, whose round ends reach half its width past them.
pub(super) fn capsule(from: Point, to: Point, width: f32, colour: Color) -> Shape {
    let delta = to - from;
    let length = delta.x.hypot(delta.y) + width;
    let centre = Point::new((from.x + to.x) * 0.5, (from.y + to.y) * 0.5);
    Shape::new(
        Rect::new(
            Point::new(centre.x - length * 0.5, centre.y - width * 0.5),
            Size::new(length, width),
        ),
        width * 0.5,
        colour,
        Color::TRANSPARENT,
        0.0,
    )
    .turned(delta.y.atan2(delta.x))
}

/// The dashed line in `colour` through a handle, the face's height, at its
/// frequency (G9). It ties the handle to its frequency when the handle sits
/// off the curve.
pub(super) fn cutoff_line(
    layout: &FaceLayout,
    place: HandlePlace,
    colour: Color,
    style: &Style,
    shapes: &mut Vec<Shape>,
) {
    // A round skin places its handle on its circle.
    let x = if layout.archetype == (Archetype::Body { round: true }) {
        layout.handle_point(place).x
    } else {
        layout.at(place.x, 0.0).x
    };
    let [dash, gap] = style.faces.cutoff_line.dash;
    let width = style.faces.cutoff_line.width;
    let (top, bottom) = (layout.area.y + WELL_PADDING, layout.plot.y + layout.plot.height);
    let mut y = top;
    while y < bottom && dash > 0.0 {
        let length = dash.min(bottom - y);
        shapes.push(Shape::new(
            Rect::new(Point::new(x - width * 0.5, y), Size::new(width, length)),
            0.0,
            colour,
            Color::TRANSPARENT,
            0.0,
        ));
        y += dash + gap;
    }
}
