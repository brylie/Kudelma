//! A contour face: the shape a gate starts, whose parts a player drags, and
//! a white dot where each playing voice is (module-faces.md, The contour
//! form, One voice). The app lays the shape out and gives its points as the
//! face's one curve; the dots are live, drawn by the overlay.

use super::{FaceLayout, FaceValue, Picture};
use crate::trace::Segment;
use kudelma_style::{DARK, SignalRole, Style};
use kudelma_ui::paint::Shape;
use kudelma_ui_core::{Color, Point, Rect, Size};

/// What a contour face draws beyond its curve: the colour of its line,
/// the parts of it that a player drags, and the outline of the part that
/// repeats.
#[derive(Debug, Clone, PartialEq)]
pub struct ContourPicture {
    /// The signal colour of the module's output, which the line takes.
    pub signal: SignalRole,
    /// The part of the line that each handle moves, in the order of the
    /// face's handles, as the curve's points. Empty for a part of no length
    /// (module-faces.md, The contour form, The parts).
    pub parts: Vec<Vec<[f32; 2]>>,
    /// The shape at the values the module plays now, while a parameter is
    /// modulated, on the set shape's axis: drawn dashed over the solid
    /// line. Empty draws none (module-faces.md, The contour form, A
    /// modulated parameter).
    pub live: Vec<[f32; 2]>,
    /// Where 0 stands up the plot, from 0 to 1: its foot, but for a shape
    /// that falls to a level under 0.
    pub zero: f32,
    /// Where the shape's own 0 and its 1 stand up the plot, from 0 to 1: the
    /// plot's foot and its top, but for a shape that falls to an input.
    pub ends: [f32; 2],
    /// The name of the level the shape starts and ends at, for a shape that
    /// falls to an input: a dashed line at its height with its name at its
    /// left (module-faces.md, The contour form, A rise and a fall).
    pub rest: Option<&'static str>,
    /// The part that repeats, for a shape that loops.
    pub repeat: Option<RepeatPicture>,
}

/// The part of a contour that repeats, `[x, y]` on the plot from 0 to 1
/// (module-faces.md, The contour form, The part that repeats).
#[derive(Debug, Clone, PartialEq)]
pub struct RepeatPicture {
    /// Its left and its foot, then its right and its top. A dotted outline
    /// stands round it.
    pub corners: [[f32; 2]; 2],
    /// The handle that sets its lower level, whose part is a level with no
    /// line of its own, and the points of the fall that ends there.
    pub level: Option<(usize, Vec<[f32; 2]>)>,
}

impl Default for ContourPicture {
    fn default() -> Self {
        Self {
            signal: SignalRole::Modulation,
            parts: Vec::new(),
            live: Vec::new(),
            zero: 0.0,
            ends: [0.0, 1.0],
            rest: None,
            repeat: None,
        }
    }
}

/// The most dots a contour face draws; past them it says "+N"
/// (module-faces.md, One voice).
pub const CONTOUR_DOTS: usize = 8;

/// Where the contour's voices are now, which the overlay draws, so that a
/// playing note builds no tile again (module-faces.md, The contour form,
/// Drawing). A fixed list, so it stays a copy.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ContourLive {
    /// A dot for each of the first [`CONTOUR_DOTS`] playing voices, `[x, y]`
    /// on the axes from 0 to 1, in voice order, then `None`. An idle voice
    /// has no dot and takes no place.
    pub dots: [Option<[f32; 2]>; CONTOUR_DOTS],
    /// How many voices play past the dots, said as "+N".
    pub more: usize,
    /// True when the dots come from every voice; false when the module
    /// publishes voice 1 only, whose one dot is labelled "voice 1".
    pub every_voice: bool,
}

impl ContourLive {
    /// True when any voice has a dot.
    pub fn any(&self) -> bool {
        self.dots.iter().any(Option::is_some)
    }
}

/// The still picture: a baseline at 0 in the grid colour, the shape in its
/// signal colour.
pub(crate) fn build(
    layout: &FaceLayout,
    value: &FaceValue,
    picture: &ContourPicture,
    style: &Style,
    pictures: &mut Picture<'_>,
) {
    let plot = layout.plot;
    let width = style.faces.grid_width;
    let floor = layout.at(0.0, picture.zero).y;
    pictures.shapes.push(Shape::new(
        Rect::new(Point::new(plot.x, floor - width * 0.5), Size::new(plot.width, width)),
        0.0,
        style.faces.grid,
        Color::TRANSPARENT,
        0.0,
    ));
    let colour = style.signal(picture.signal);
    let (line, min_px) = (style.faces.curve.width, style.canvas.trace.min_px);
    rest_line(layout, picture, style, pictures);
    outline(layout, picture, style, pictures);
    // While a drag holds the axis, the shape can run past the plot's right
    // edge. It is cut where it crosses the edge, keeping its slope, and its
    // last stretch fades out, so it reads as going on (module-faces.md, The
    // contour form, The axis holds still during a drag).
    let fade = style.faces.curve.fade.min(plot.width);
    let over = value.curves.iter().any(|curve| curve.points.iter().any(|p| p[0] > 1.0));
    for curve in &value.curves {
        let points = cut_at_edge(&curve.points);
        let points: Vec<Point> = points.iter().map(|&[x, y]| layout.at(x, y)).collect();
        for pair in points.windows(2) {
            for (a, b) in faded(pair[0], pair[1], plot.x + plot.width, if over { fade } else { 0.0 }) {
                let shade = 1.0 - ((a.x + b.x) * 0.5 - (plot.x + plot.width - fade)).max(0.0) / fade.max(1.0);
                let colour = if over {
                    colour.faded(shade.clamp(0.0, 1.0))
                } else {
                    colour
                };
                pictures
                    .lines
                    .push(Segment::with_width(a, b, colour, layout.area, line, min_px));
            }
        }
    }
    // The shape at the modulated values: a thin dashed line in the
    // assignment colour, as a shape preview's live shape, as the
    // hand is on the set shape.
    if !picture.live.is_empty() {
        let points: Vec<Point> = cut_at_edge(&picture.live)
            .iter()
            .map(|&[x, y]| layout.at(x, y))
            .collect();
        let controls = &style.canvas.controls;
        let (colour, width) = (style.roles.assignment, controls.live_shape_line);
        pictures.lines.extend(
            crate::controls::live_dashes(&points, style)
                .into_iter()
                .map(|(from, to)| Segment::with_width(from, to, colour, layout.area, width, min_px)),
        );
    }
}

/// The dashed line behind the shape of a module that falls to an input, at the
/// input's level.
fn rest_line(layout: &FaceLayout, picture: &ContourPicture, style: &Style, pictures: &mut Picture<'_>) {
    let (min_px, trace) = (style.canvas.trace.min_px, &style.faces.trace);
    let height = picture.ends[0];
    if picture.rest.is_some() {
        let ends = [layout.at(0.0, height), layout.at(1.0, height)];
        pictures.lines.extend(
            crate::controls::dashes::dashes(&ends, trace.edge_dash)
                .into_iter()
                .map(|(from, to)| {
                    let dim = style.surfaces.text_dim;
                    Segment::with_width(from, to, dim, layout.area, trace.edge_width, min_px)
                }),
        );
    }
}

/// How far the sum of the stages' shares can come out past the axis's end: far
/// less than a pixel.
const ROUNDING: f32 = 1e-4;

/// The outline of the part that repeats: round light dots, a little outside it
/// on every side. Dots, because each dashed line on a face means something else.
/// It never takes a player's colour, so it does not look like a control. Past
/// the plot's right edge, which a held axis can give, it has no right side: the
/// part goes on (module-faces.md, The contour form, The part that repeats).
fn outline(layout: &FaceLayout, picture: &ContourPicture, style: &Style, pictures: &mut Picture<'_>) {
    let Some([[left, foot], [right, top]]) = picture.repeat.as_ref().map(|repeat| repeat.corners) else {
        return;
    };
    if left > 1.0 + ROUNDING {
        return;
    }
    let look = &style.faces.contour;
    let gap = look.repeat_gap;
    let (goes_on, right) = (right > 1.0 + ROUNDING, right.min(1.0));
    let (low, high) = (layout.at(left, foot), layout.at(right, top));
    let beyond = if goes_on { 0.0 } else { gap };
    let corners = [
        Point::new(high.x + beyond, low.y + gap),
        Point::new(low.x - gap, low.y + gap),
        Point::new(low.x - gap, high.y - gap),
        Point::new(high.x + beyond, high.y - gap),
    ];
    let mut dots = vec![corners[0]];
    let sides = if goes_on { 3 } else { 4 };
    for side in 0..sides {
        let (from, to) = (corners[side], corners[(side + 1) % 4]);
        let steps = (from.distance(to) / look.repeat_step).round().max(1.0) as usize;
        // The outline ends where it began, on a dot that is there already.
        let last = if side == 3 { steps - 1 } else { steps };
        dots.extend((1..=last).map(|n| from + (to - from) * (n as f32 / steps as f32)));
    }
    let size = look.repeat_dot;
    pictures.shapes.extend(dots.into_iter().map(|at| {
        Shape::new(
            Rect::new(Point::new(at.x - size * 0.5, at.y - size * 0.5), Size::new(size, size)),
            size * 0.5,
            style.canvas.port_label,
            Color::TRANSPARENT,
            0.0,
        )
    }));
}

/// The name of the level the shape falls to, at the left of its line.
pub(crate) fn label(layout: &FaceLayout, picture: &ContourPicture) -> Option<(&'static str, Point)> {
    let x = layout.plot.x - DARK.faces.contour.repeat_room - super::sweep::LABEL_GAP;
    picture
        .rest
        .map(|name| (name, Point::new(x, layout.at(0.0, picture.ends[0]).y)))
}

/// Where the corner words stand: the middle of the title band, or of the
/// face's top row when it has no band.
pub fn words_place(layout: &FaceLayout) -> Point {
    let band = match layout.archetype {
        super::Archetype::Contour { band, .. } => f32::from(band.max(1)) * kudelma_style::tile::GRID,
        _ => kudelma_style::tile::GRID,
    };
    Point::new(layout.area.center_x(), layout.area.y + band * 0.5)
}

/// The points of a shape up to x = 1, with the point where it crosses 1 in
/// place of the ones past it.
pub(crate) fn cut_at_edge(points: &[[f32; 2]]) -> Vec<[f32; 2]> {
    cut_at(points, 1.0)
}

/// The points of a shape up to x = `limit`, with the point where it crosses
/// `limit` in place of the ones past it.
pub(crate) fn cut_at(points: &[[f32; 2]], limit: f32) -> Vec<[f32; 2]> {
    let mut out = Vec::with_capacity(points.len());
    for (i, &p) in points.iter().enumerate() {
        if p[0] <= limit {
            out.push(p);
            continue;
        }
        if let Some(&q) = i.checked_sub(1).and_then(|j| points.get(j))
            && q[0] < limit
        {
            let t = (limit - q[0]) / (p[0] - q[0]);
            out.push([limit, q[1] + (p[1] - q[1]) * t]);
        }
        break;
    }
    out
}

/// Where a thickened line stops: at the plot's edge, or where the fade
/// starts when the shape runs past the edge, so the fade shows under it.
pub(crate) fn emphasis_limit(layout: &FaceLayout, points: &[[f32; 2]], style: &Style) -> f32 {
    if points.iter().any(|p| p[0] > 1.0) && layout.plot.width > 0.0 {
        1.0 - style.faces.curve.fade.min(layout.plot.width) / layout.plot.width
    } else {
        1.0
    }
}

/// A segment split at the start of the fade, so the stretch inside it can
/// take its own shade. One piece when there is no fade.
fn faded(a: Point, b: Point, edge: f32, fade: f32) -> Vec<(Point, Point)> {
    let start = edge - fade;
    if fade <= 0.0 || b.x <= start || a.x >= start || (b.x - a.x).abs() < f32::EPSILON {
        return vec![(a, b)];
    }
    let t = (start - a.x) / (b.x - a.x);
    let mid = Point::new(start, a.y + (b.y - a.y) * t);
    let mut pieces = vec![(a, mid)];
    // The fading stretch in short steps, so the shade falls smoothly.
    let steps = 6;
    for k in 0..steps {
        let (t0, t1) = (k as f32 / steps as f32, (k + 1) as f32 / steps as f32);
        let p = |t: f32| Point::new(mid.x + (b.x - mid.x) * t, mid.y + (b.y - mid.y) * t);
        pieces.push((p(t0), p(t1)));
    }
    pieces
}

/// The live marks: a white dot where each voice is, ringed in the well's
/// colour so it reads over the line, a handle, and another dot. A later
/// voice draws over an earlier one.
pub(crate) fn marks(layout: &FaceLayout, live: &ContourLive, style: &Style) -> Vec<Shape> {
    let size = style.faces.contour.dot;
    live.dots
        .iter()
        .flatten()
        .map(|&[x, y]| {
            let centre = layout.at(x, y);
            Shape::new(
                Rect::new(
                    Point::new(centre.x - size * 0.5, centre.y - size * 0.5),
                    Size::new(size, size),
                ),
                size * 0.5,
                style.faces.now,
                style.surfaces.face_well,
                style.faces.contour.dot_edge,
            )
        })
        .collect()
}

/// The words at the face's top right: "+N" past the dots, or "voice 1"
/// while a module that publishes one voice plays more (module-faces.md,
/// One voice).
pub fn corner_words(live: &ContourLive, voices: usize) -> Option<String> {
    if live.every_voice {
        (live.more > 0).then(|| format!("+{}", live.more))
    } else {
        (voices > 1 && live.any()).then(|| super::number_line::VOICE_ONE.to_string())
    }
}

#[cfg(test)]
mod tests;

/// The plot of a face that names its level, moved clear of the name, so that
/// the outline of a part that repeats does not touch it. It moves with Loop
/// off too, so that the switch does not move the plot.
pub(super) fn clear(plot: Rect) -> Rect {
    let room = DARK.faces.contour.repeat_room.min(plot.width);
    Rect::new(
        Point::new(plot.x + room, plot.y),
        Size::new(plot.width - room, plot.height),
    )
}
