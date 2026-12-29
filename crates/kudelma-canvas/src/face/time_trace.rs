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
use kudelma_style::{DARK, Style};
use kudelma_ui::paint::Shape;
use kudelma_ui_core::{Color, Point, Rect, Size};

/// How many boxes, one inside the other, fill a span that is brighter in its
/// middle: enough that the steps read as one slope of light.
const MIDDLE_STEPS: usize = 8;

/// What a time trace draws beside its trace: its scale, and a level
/// that something moves.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TimeTracePicture {
    /// The names on its scale, left of the plot, and how far up the plot each
    /// stands, from 0 to 1. Empty for a plot fitted to its lines.
    pub scale: Vec<(String, f32)>,
    /// The name of the row over the plot, if it has one.
    pub above: Option<String>,
    /// The names of the lanes, top first; empty for one lane, whose signal's
    /// colour says it.
    pub lanes: Vec<String>,
    /// Each level that a modulated parameter plays at now, `[level,
    /// height]`: drawn dashed in the assignment colour beside the set one.
    pub live: Vec<[f32; 2]>,
}

/// The rows of a trace of `archetype` in `area`, which its lines, its levels,
/// and its names all stand in.
fn rows(area: Rect, archetype: super::Archetype, style: &Style) -> Rows {
    let (lanes, above) = match archetype {
        super::Archetype::TimeTrace { lanes, alone: true, .. } => return shared(area, usize::from(lanes), style),
        super::Archetype::TimeTrace { lanes, above, .. } => (usize::from(lanes), above),
        _ => (0, false),
    };
    split(area, lanes, above, style)
}

/// The rows of a trace whose lines are all gates: its `count` lanes share the
/// height of `area` evenly, and there is no plot (module-faces.md, Gates
/// alone).
fn shared(area: Rect, count: usize, style: &Style) -> Rows {
    let (share, height) = (area.height / count.max(1) as f32, style.faces.trace.lane);
    let top = |i: usize| area.y + (i as f32 + 0.5) * share - height * 0.5;
    Rows {
        above: None,
        plot: area,
        lanes: (0..count)
            .map(|i| Rect::new(Point::new(area.x, top(i)), Size::new(area.width, height)))
            .collect(),
    }
}

/// The plot of a trace of `archetype` in `area`: over its lanes and under
/// the row above it, when it has them.
pub(crate) fn plot(area: Rect, archetype: super::Archetype) -> Rect {
    rows(area, archetype, &DARK).plot
}

/// The width of the column left of a trace of `archetype` that names its
/// scale or its lanes:
/// wider where it holds the names of rows too.
pub(crate) fn column(archetype: super::Archetype) -> f32 {
    match archetype {
        super::Archetype::TimeTrace { lanes, above, .. } if lanes > 1 || above => DARK.faces.trace.names,
        super::Archetype::Function => super::function::label_column(),
        _ => sweep::label_column(),
    }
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

/// The names of the scale, each left of the plot at its height, and those of
/// the row above and the lanes, each beside its row.
pub(crate) fn labels<'a>(layout: &FaceLayout, picture: &'a TimeTracePicture) -> Vec<(&'a str, Point, Side)> {
    let x = layout.plot.x - sweep::LABEL_GAP;
    let rows = rows(layout.plot, layout.archetype, &DARK);
    let named = |names: &'a [String], rows: &[Rect]| -> Vec<_> {
        let each = names.iter().zip(rows);
        each.map(|(name, row)| (name.as_str(), Point::new(x, row.center_y()), Side::End))
            .collect()
    };
    let scale = picture.scale.iter().map(|(name, height)| {
        let y = point(layout, [0.0, *height]).y;
        (name.as_str(), Point::new(x, y), Side::End)
    });
    let mut all: Vec<_> = scale.collect();
    all.extend(named(picture.above.as_slice(), rows.above.as_slice()));
    all.extend(named(&picture.lanes, &rows.lanes));
    all
}

/// The gap between two clocks, which a trace that follows a clock says under
/// its lane (module-faces.md, A clock's gap).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Gap {
    /// No clock runs.
    #[default]
    Stopped,
    /// One clock has come, so there is no gap yet.
    Measuring,
    /// The time between the last two, as every time is written. It is kept
    /// as it is said, so a gap that reads the same asks for no frame.
    Every(String),
}

impl Gap {
    /// Its words: "Gap 500 ms", "Measuring", or "Stopped".
    pub fn words(&self) -> String {
        match self {
            Self::Stopped => "Stopped".to_string(),
            Self::Measuring => "Measuring".to_string(),
            Self::Every(time) => format!("Gap {time}"),
        }
    }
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

/// Where the parts of a time trace stand in its area.
#[derive(Debug, Clone, PartialEq)]
pub struct Rows {
    /// The row over the plot, if it has one.
    pub above: Option<Rect>,
    /// The plot.
    pub plot: Rect,
    /// The lanes under the plot, top first.
    pub lanes: Vec<Rect>,
}

/// The rows of a trace in `area`: each lane is `faces.trace.lane` high, at
/// the bottom, `faces.trace.lane_gap` under the plot, or `named_gap` under
/// each other and the plot where there are several. The
/// row above is `faces.trace.above` high, `faces.trace.above_gap` over the
/// plot. Where they would take more than the plot keeps, the plot is the
/// whole area.
pub fn split(area: Rect, lanes: usize, above: bool, style: &Style) -> Rows {
    let trace = &style.faces.trace;
    let gap = if lanes > 1 { trace.named_gap } else { trace.lane_gap };
    let pitch = trace.lane + gap;
    let foot = lanes as f32 * pitch;
    let head = if above { trace.above + trace.above_gap } else { 0.0 };
    let row = |y: f32, height: f32| Rect::new(Point::new(area.x, y), Size::new(area.width, height));
    let height = area.height - head - foot;
    if height <= pitch {
        return Rows {
            above: None,
            plot: area,
            lanes: Vec::new(),
        };
    }
    let bottom = area.y + head + height;
    Rows {
        above: above.then(|| row(area.y, trace.above)),
        plot: row(area.y + head, height),
        lanes: (0..lanes)
            .map(|i| row(bottom + gap + i as f32 * pitch, trace.lane))
            .collect(),
    }
}

/// How far up a line of look `look` is drawn: fills and the zero line first,
/// then inputs and edges, so the output reads over them, and a threshold
/// last, so its dashes show over an output's band, as Multiply's B over the
/// product.
fn layer(look: PathLook) -> u8 {
    match look {
        PathLook::Span | PathLook::Middle => 0,
        PathLook::Zone | PathLook::Sound(_) => 1,
        PathLook::Zero => 2,
        PathLook::Lane(_) => 3,
        PathLook::Faint(_) | PathLook::Above(_) => 4,
        PathLook::Edge => 5,
        PathLook::Bright(_) => 6,
        PathLook::Threshold | PathLook::SetLevel => 7,
        PathLook::Now => 8,
    }
}

/// The pieces of `trace` in `area`: its lines, edges and thresholds as
/// segments, and its lane, zones and spans as fills. What it draws at the
/// Reduced step is the app's choice: the app sends only the output there
/// (visual-system.md, Level of detail). The rows are those of `archetype`,
/// not of the lines that came, so the plot stands in the same place at every
/// step, under the levels that `build` draws on it.
pub fn geometry(
    (area, archetype): (Rect, super::Archetype),
    trace: &Trace,
    style: &Style,
    segments: &mut Vec<Segment>,
    fills: &mut Vec<Shape>,
) {
    let Rows { above, plot, lanes } = rows(area, archetype, style);
    // Of gates alone the outputs still come at the Reduced step. They are the
    // last lanes, so each keeps its own place.
    let gates = trace.paths.iter().filter(|path| matches!(path.look, PathLook::Lane(_)));
    let missing = match archetype {
        super::Archetype::TimeTrace { alone: true, .. } => lanes.len().saturating_sub(gates.count()),
        _ => 0,
    };
    let mut lanes = lanes.into_iter().skip(missing);
    let within = |row: Rect| {
        move |[x, y]: [f32; 2]| {
            Point::new(
                row.x + x.clamp(0.0, 1.0) * row.width,
                row.center_y() - y.clamp(-1.0, 1.0) * row.height * 0.5,
            )
        }
    };
    let at = within(plot);
    let t = &style.faces.trace;
    let min_px = style.canvas.trace.min_px;
    let tint = style.roles.modulation_text;
    let mut paths: Vec<_> = trace.paths.iter().collect();
    paths.sort_by_key(|path| layer(path.look));
    for path in paths {
        match path.look {
            PathLook::Lane(signal) => {
                let Some(lane) = lanes.next() else {
                    continue;
                };
                segments.push(base_line(lane, area, style));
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
            PathLook::Zone | PathLook::Span | PathLook::Sound(_) => {
                let colour = match path.look {
                    PathLook::Zone => style.trace_zone(),
                    PathLook::Sound(signal) => style.face_fade(signal, t.sound),
                    _ => style.trace_span(),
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
            PathLook::Above(signal) => {
                let Some(row) = above else {
                    continue;
                };
                segments.push(base_line(row, area, style));
                let colour = style.trace_faint(signal);
                segments.extend(line(&path.points, &within(row), colour, row, t.input, min_px));
            }
            PathLook::Now => {
                // A segment and no fill, so it stands over its line. It is
                // cut at the well and not at the plot, whose right edge is
                // now, so it shows whole on the line's end.
                let (dot, side) = (t.now, crate::face::WELL_PADDING);
                let well = Rect::new(
                    Point::new(area.x - side, area.y - side),
                    Size::new(area.width + 2.0 * side, area.height + 2.0 * side),
                );
                segments.extend(path.points.iter().map(|&point| {
                    let p = at(point);
                    Segment::with_width(p, p, style.faces.now, well, dot, min_px)
                }));
            }
            PathLook::Bright(signal) => {
                let width = style.faces.curve.width;
                segments.extend(line(&path.points, &at, style.signal(signal), plot, width, min_px));
            }
        }
    }
}

/// The thin line that a lane, or the row over the plot, stands on.
fn base_line(row: Rect, clip: Rect, style: &Style) -> Segment {
    let base = Point::new(row.x, row.y + row.height);
    let end = Point::new(row.x + row.width, base.y);
    let (colour, width) = (style.faces.grid, style.faces.grid_width);
    Segment::with_width(base, end, colour, clip, width, style.canvas.trace.min_px)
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
