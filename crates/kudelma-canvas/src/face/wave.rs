//! A waveform face: one cycle of a module's output at its settings, its
//! handles, and a white dot where the cycle is now (module-faces.md, The
//! Waveform face). The app lays the cycle out and gives its points as the
//! face's one curve, heights from 0 at the axis's bottom to 1 at its top;
//! the dot is live, drawn by the overlay as a contour's is.

pub mod stack;

use super::{FaceLayout, FaceValue, Picture};
use crate::trace::Segment;
use kudelma_style::{SignalRole, Style};
use kudelma_ui::paint::Shape;
use kudelma_ui_core::{Color, Point, Rect, Size};

/// What a waveform face draws beyond its curve.
#[derive(Debug, Clone, PartialEq)]
pub struct WavePicture {
    /// The signal colour of the output it draws, which the line takes.
    pub signal: SignalRole,
    /// The height of the axis's 0, from 0 at the bottom to 1 at the top,
    /// where a faint line runs across.
    pub zero: f32,
    /// What goes in, a thin faint line under the cycle on the same axis;
    /// empty for none.
    pub under: Vec<[f32; 2]>,
    /// Whether `notes` are the module's own readout, which starts at the
    /// left of the row under the picture.
    pub words_left: bool,
    /// The words at the right of the row under the picture: the voices'
    /// notes, "C4, E4, G4", or the module's own words, as the LFO's table.
    /// Empty for none.
    pub notes: String,
    /// Where the cycle is now, in words at the left of the row, for one
    /// too slow to see move: "1 h 12 min into 3 h". Empty for none.
    pub place: String,
    /// The cycle at the modulated values, dashed over the set one in the
    /// assignment colour, as a contour's; empty while it lies on it.
    pub live: Vec<[f32; 2]>,
    /// A table's waves and its words, for a face that draws them one behind
    /// another; its one curve is then the wave that plays. `None` for a face
    /// that draws one cycle.
    pub stack: Option<stack::StackPicture>,
}

impl Default for WavePicture {
    fn default() -> Self {
        Self {
            signal: SignalRole::Modulation,
            zero: 0.5,
            under: Vec::new(),
            words_left: false,
            notes: String::new(),
            place: String::new(),
            live: Vec::new(),
            stack: None,
        }
    }
}

impl WavePicture {
    /// The colour of the face's one curve: its output's signal colour, or
    /// among a table's waves, white, for the one that plays.
    pub(crate) fn colour(&self, style: &Style) -> Color {
        if self.stack.is_some() {
            style.faces.now
        } else {
            style.signal(self.signal)
        }
    }
}

/// The still picture: the 0 line in the grid colour,
/// and the cycle in its signal colour.
pub(crate) fn build(
    layout: &FaceLayout,
    value: &FaceValue,
    picture: &WavePicture,
    style: &Style,
    pictures: &mut Picture<'_>,
) {
    let plot = layout.plot;
    let width = style.faces.grid_width;
    match &picture.stack {
        Some(waves) => {
            let playing = value.curves.first().map_or(&[][..], |curve| &curve.points);
            stack::build(layout, waves, playing, style, pictures);
        }
        None => {
            let zero = layout.at(0.0, picture.zero).y;
            pictures.shapes.push(Shape::new(
                Rect::new(Point::new(plot.x, zero - width * 0.5), Size::new(plot.width, width)),
                0.0,
                style.faces.grid,
                Color::TRANSPARENT,
                0.0,
            ));
        }
    }
    // What goes in, under what comes out: thin and faint, as a time trace's
    // input is, so the two differ by more than their colour.
    let faint = style.trace_faint(picture.signal);
    for run in inside_runs(&picture.under) {
        let points: Vec<Point> = run.iter().map(|&[x, y]| layout.at(x, y)).collect();
        pictures.lines.extend(points.windows(2).map(|pair| {
            Segment::with_width(
                pair[0],
                pair[1],
                faint,
                layout.area,
                style.faces.trace.input,
                style.canvas.trace.min_px,
            )
        }));
    }
    let colour = picture.colour(style);
    let (line, min_px) = (style.faces.curve.width, style.canvas.trace.min_px);
    for curve in &value.curves {
        for run in inside_runs(&curve.points) {
            let points: Vec<Point> = run.iter().map(|&[x, y]| layout.at(x, y)).collect();
            for pair in points.windows(2) {
                pictures
                    .lines
                    .push(Segment::with_width(pair[0], pair[1], colour, layout.area, line, min_px));
            }
        }
    }
    // The cycle at the modulated values: a thin dashed line in the
    // assignment colour.
    let (colour, width) = (style.roles.assignment, style.canvas.controls.live_shape_line);
    for run in inside_runs(&picture.live) {
        let points: Vec<Point> = run.iter().map(|&[x, y]| layout.at(x, y)).collect();
        pictures.lines.extend(
            crate::controls::live_dashes(&points, style)
                .into_iter()
                .map(|(from, to)| Segment::with_width(from, to, colour, layout.area, width, min_px)),
        );
    }
}

/// The parts of a curve, in unit places, that lie inside the plot's
/// height, 0 to 1. Each segment is cut where it crosses an edge, so a wave
/// that runs past the plot keeps its slope up to the edge and is not drawn
/// beyond it. Contiguous parts join into one run.
pub(crate) fn inside_runs(points: &[[f32; 2]]) -> Vec<Vec<[f32; 2]>> {
    let mut runs: Vec<Vec<[f32; 2]>> = Vec::new();
    let mut joined = false;
    for pair in points.windows(2) {
        let Some((from, to)) = clip_height(pair[0], pair[1]) else {
            joined = false;
            continue;
        };
        match runs.last_mut() {
            Some(run) if joined && run.last() == Some(&from) => run.push(to),
            _ => runs.push(vec![from, to]),
        }
        // A cut end leaves the plot, so the next part starts a new run.
        joined = to == pair[1];
    }
    runs
}

/// The part of the segment from `a` to `b` whose height is 0 to 1, or
/// `None` when it lies wholly outside.
fn clip_height(a: [f32; 2], b: [f32; 2]) -> Option<([f32; 2], [f32; 2])> {
    let (dy, (mut t0, mut t1)) = (b[1] - a[1], (0.0_f32, 1.0_f32));
    if dy == 0.0 {
        return (0.0..=1.0).contains(&a[1]).then_some((a, b));
    }
    // Where the segment meets height 0 and height 1, along it.
    let (low, high) = ((0.0 - a[1]) / dy, (1.0 - a[1]) / dy);
    let (enter, leave) = if low < high { (low, high) } else { (high, low) };
    t0 = t0.max(enter);
    t1 = t1.min(leave);
    if t0 > t1 {
        return None;
    }
    let at = |t: f32| [a[0] + (b[0] - a[0]) * t, a[1] + dy * t];
    let from = if t0 == 0.0 { a } else { at(t0) };
    let to = if t1 == 1.0 { b } else { at(t1) };
    Some((from, to))
}

#[cfg(test)]
mod tests;
