//! A time trace face: the last seconds of a module's signals, newest at the
//! right (module-faces.md, The time trace). What goes in is faint and
//! thin, what comes out is bright, a gate is lit in a lane under the plot,
//! and the levels and bands its settings make are dashed or filled in the
//! Modulation tint.
//!
//! Every mark moves with the signal, so the whole picture is the face's
//! trace, which the app sends from the telemetry thread and the canvas
//! draws in the trace buffer. A scrolling trace builds no tile again.

use super::{FaceLayout, sweep, taps::Side};
use crate::trace::{PathLook, Segment, Trace};
use kudelma_style::{DARK, SignalRole, Style};
use kudelma_ui::paint::Shape;
use kudelma_ui_core::{Color, Point, Rect, Size};

/// How many boxes, one inside the other, fill a span that is brighter in its
/// middle: enough that the steps read as one slope of light.
const MIDDLE_STEPS: usize = 8;

/// What a time trace draws beside its trace: its scale, and a level its
/// handle does not show.
#[derive(Debug, Clone, PartialEq)]
pub struct TimeTracePicture {
    /// The signal colour of its main line, which its handles take at rest.
    pub signal: SignalRole,
    /// The names on its scale, left of the plot, and how far up the plot each
    /// stands, from 0 to 1. Empty for a plot fitted to its lines.
    pub scale: Vec<(String, f32)>,
    /// Each level that a modulated parameter plays at now, `[handle,
    /// height]`: drawn dashed in the assignment colour beside the set one.
    pub live: Vec<[f32; 2]>,
}

impl Default for TimeTracePicture {
    fn default() -> Self {
        Self {
            signal: SignalRole::Audio,
            scale: Vec::new(),
            live: Vec::new(),
        }
    }
}

/// The plot of a trace of `archetype` in `area`: over its lane when it has
/// one.
pub(crate) fn plot(area: Rect, archetype: super::Archetype) -> Rect {
    let lane = matches!(archetype, super::Archetype::TimeTrace { lane: true, .. });
    split(area, lane, &DARK).0
}

/// The world point at `x` across and `y` up a trace's plot, each from 0 to
/// 1, over its lane when it has one.
pub(crate) fn point(layout: &FaceLayout, [x, y]: [f32; 2]) -> Point {
    let plot = plot(layout.plot, layout.archetype);
    Point::new(
        plot.x + x.clamp(0.0, 1.0) * plot.width,
        plot.y + (1.0 - y.clamp(0.0, 1.0)) * plot.height,
    )
}

/// The still picture under the trace: each level a modulated parameter plays
/// at, dashed in the assignment colour.
pub(crate) fn build(layout: &FaceLayout, picture: &TimeTracePicture, style: &Style, lines: &mut Vec<Segment>) {
    let (colour, width) = (style.roles.assignment, style.canvas.controls.live_shape_line);
    for &[_, height] in &picture.live {
        let ends = [0.0, 1.0].map(|x| point(layout, [x, height]));
        lines.extend(
            crate::controls::live_dashes(&ends, style)
                .into_iter()
                .map(|(from, to)| Segment::with_width(from, to, colour, layout.area, width, style.canvas.trace.min_px)),
        );
    }
}

/// The names of the scale, each left of the plot at its height.
pub(crate) fn labels<'a>(layout: &FaceLayout, picture: &'a TimeTracePicture) -> Vec<(&'a str, Point, Side)> {
    let x = layout.plot.x - sweep::LABEL_GAP;
    let names = picture.scale.iter();
    names
        .map(|(name, height)| {
            let y = point(layout, [0.0, *height]).y;
            (name.as_str(), Point::new(x, y), Side::End)
        })
        .collect()
}

/// True when band edge `edge` runs nearer than `clear` pixels to a
/// threshold in `paths`, in a plot `height` pixels high: then its dashes
/// and the threshold's would read as hatching, and the band shows the edge
/// alone. An edge follows its threshold at a fixed offset, so the first
/// column they share tells.
fn crowds(edge: &crate::trace::TracePath, paths: &[crate::trace::TracePath], height: f32, clear: f32) -> bool {
    let Some(&[x, y]) = edge.points.first() else {
        return false;
    };
    paths
        .iter()
        .filter(|path| matches!(path.look, PathLook::Threshold | PathLook::SetLevel))
        .flat_map(|path| path.points.iter().filter(|p| (p[0] - x).abs() < 1e-6))
        .any(|p| (p[1] - y).abs() * height * 0.5 < clear)
}

/// The plot and the lane under it, in `area`: the lane is
/// `faces.trace.lane` high at the bottom, `faces.trace.lane_gap` under the
/// plot, when the trace has one; otherwise the plot is the whole area.
pub fn split(area: Rect, lane: bool, style: &Style) -> (Rect, Option<Rect>) {
    let trace = &style.faces.trace;
    let room = trace.lane + trace.lane_gap;
    if !lane || area.height <= 2.0 * room {
        return (area, None);
    }
    let plot = Rect::new(Point::new(area.x, area.y), Size::new(area.width, area.height - room));
    let lane = Rect::new(
        Point::new(area.x, area.y + area.height - trace.lane),
        Size::new(area.width, trace.lane),
    );
    (plot, Some(lane))
}

/// The pieces of `trace` in `area`: its lines, edges and thresholds as
/// segments, and its lane, zones and spans as fills. What it draws at the
/// Reduced step is the app's choice: the app sends only the output there
/// (visual-system.md, Level of detail).
pub fn geometry(area: Rect, trace: &Trace, style: &Style, segments: &mut Vec<Segment>, fills: &mut Vec<Shape>) {
    let lane = trace.paths.iter().any(|path| matches!(path.look, PathLook::Lane(_)));
    let (plot, lane_rect) = split(area, lane, style);
    let at = |[x, y]: [f32; 2]| {
        Point::new(
            plot.x + x.clamp(0.0, 1.0) * plot.width,
            plot.center_y() - y.clamp(-1.0, 1.0) * plot.height * 0.5,
        )
    };
    let t = &style.faces.trace;
    let min_px = style.canvas.trace.min_px;
    let tint = style.roles.modulation_text;
    // Fills and the zero line first, then inputs and edges, so the output
    // reads over them, and a threshold last, so its dashes show over an
    // output's band, as Multiply's B over the product.
    let order = |look: &PathLook| match look {
        PathLook::Span | PathLook::Middle => 0,
        PathLook::Zone => 1,
        PathLook::Zero => 2,
        PathLook::Lane(_) => 3,
        PathLook::Faint(_) => 4,
        PathLook::Edge => 5,
        PathLook::Bright(_) => 6,
        PathLook::Threshold | PathLook::SetLevel => 7,
    };
    let mut paths: Vec<_> = trace.paths.iter().collect();
    paths.sort_by_key(|path| order(&path.look));
    for path in paths {
        match path.look {
            PathLook::Lane(signal) => {
                let Some(lane) = lane_rect else {
                    continue;
                };
                let base = Point::new(lane.x, lane.y + lane.height);
                let end = Point::new(lane.x + lane.width, base.y);
                segments.push(Segment::with_width(
                    base,
                    end,
                    style.faces.grid,
                    area,
                    style.faces.grid_width,
                    min_px,
                ));
                for [from, to] in lit_runs(&path.points) {
                    // At least `lane_min` wide, grown leftward at the
                    // lane's right end, so it never leaves the lane.
                    let right = lane.x + lane.width;
                    let x1 = (lane.x + to * lane.width)
                        .max(lane.x + from * lane.width + t.lane_min)
                        .min(right);
                    let x0 = (lane.x + from * lane.width).min(x1 - t.lane_min).max(lane.x);
                    let rect = Rect::new(Point::new(x0, lane.y), Size::new(x1 - x0, lane.height));
                    fills.push(Shape::new(rect, 0.0, style.signal(signal), Color::TRANSPARENT, 0.0));
                }
            }
            PathLook::Zone | PathLook::Span => {
                let colour = if path.look == PathLook::Zone {
                    style.trace_zone()
                } else {
                    style.trace_span()
                };
                for [from, to] in path.points.as_chunks::<2>().0 {
                    let (a, b) = (at(*from), at(*to));
                    let rect = Rect::new(
                        Point::new(a.x.min(b.x), a.y.min(b.y)),
                        Size::new((a.x - b.x).abs(), (a.y - b.y).abs()),
                    );
                    if rect.width > 0.0 && rect.height > 0.0 {
                        fills.push(Shape::new(rect, 0.0, colour, Color::TRANSPARENT, 0.0));
                    }
                }
            }
            PathLook::Middle => {
                let [from, to] = path.points.as_slice() else {
                    continue;
                };
                let (a, b) = (at(*from), at(*to));
                fills.extend(middle(a, b, style));
            }
            PathLook::Zero => {
                segments.extend(line(
                    &path.points,
                    &at,
                    style.faces.grid,
                    plot,
                    style.faces.grid_width,
                    min_px,
                ));
            }
            PathLook::Edge if crowds(path, &trace.paths, plot.height, t.edge_clear) => {}
            PathLook::Threshold | PathLook::Edge => {
                let (dash, width) = if path.look == PathLook::Threshold {
                    (t.threshold_dash, t.threshold_width)
                } else {
                    (t.edge_dash, t.edge_width)
                };
                let points: Vec<Point> = path.points.iter().map(|&p| at(p)).collect();
                segments.extend(
                    crate::controls::dashes::dashes(&points, dash)
                        .into_iter()
                        .map(|(a, b)| Segment::with_width(a, b, tint, plot, width, min_px)),
                );
            }
            PathLook::SetLevel => {
                segments.extend(line(&path.points, &at, style.surfaces.text_dim, plot, t.input, min_px));
            }
            PathLook::Faint(signal) => {
                segments.extend(line(
                    &path.points,
                    &at,
                    style.trace_faint(signal),
                    plot,
                    t.input,
                    min_px,
                ));
            }
            PathLook::Bright(signal) => {
                let width = style.faces.curve.width;
                segments.extend(line(&path.points, &at, style.signal(signal), plot, width, min_px));
            }
        }
    }
}

/// The span between the corners `a` and `b` as boxes one inside the other,
/// so its middle is the brightest, as the values gather there. Together they
/// are no brighter than a zone's fill or so, which keeps the line over them
/// clear.
fn middle(a: Point, b: Point, style: &Style) -> impl Iterator<Item = Shape> {
    let (top, height) = (a.y.min(b.y), (a.y - b.y).abs());
    let (left, width) = (a.x.min(b.x), (a.x - b.x).abs());
    let share = 2.0 / MIDDLE_STEPS as f32;
    let colour = style.trace_span().faded(share);
    (0..MIDDLE_STEPS).map(move |step| {
        let inset = height * 0.5 * step as f32 / MIDDLE_STEPS as f32;
        let rect = Rect::new(Point::new(left, top + inset), Size::new(width, height - 2.0 * inset));
        Shape::new(rect, 0.0, colour, Color::TRANSPARENT, 0.0)
    })
}

/// A line through `points`, one segment per pair, skipping a pair that
/// stands on one place, as a held value repeats it.
fn line<'a>(
    points: &'a [[f32; 2]],
    at: &'a impl Fn([f32; 2]) -> Point,
    colour: Color,
    clip: Rect,
    width: f32,
    min_px: f32,
) -> impl Iterator<Item = Segment> + 'a {
    points
        .windows(2)
        .filter(|pair| pair[0] != pair[1])
        .map(move |pair| Segment::with_width(at(pair[0]), at(pair[1]), colour, clip, width, min_px))
}

/// The runs of a lane's columns that are high, as spans of its width from 0
/// to 1. A lane's points are one per column, `[x, 1]` where it is high and
/// `[x, 0]` where it is low, each column reaching to the next one's `x`.
pub fn lit_runs(points: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let mut runs: Vec<[f32; 2]> = Vec::new();
    for (i, &[x, high]) in points.iter().enumerate() {
        if high < 0.5 {
            continue;
        }
        let end = points.get(i + 1).map_or(1.0, |next| next[0]);
        match runs.last_mut() {
            Some(run) if (run[1] - x).abs() < 1e-6 => run[1] = end,
            _ => runs.push([x, end]),
        }
    }
    runs
}

#[cfg(test)]
mod tests;
