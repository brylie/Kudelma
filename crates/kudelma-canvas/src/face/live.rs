//! What a response curve draws at the values in use now (module-faces.md, The
//! live curve; A curve that moves by itself), over the picture of what is
//! set.

use super::{
    FaceLayout, FacePicture, FaceValue, FaceView, Picture, build_moved, curve_points, cut, moving, small_shapes, teeth,
};
use crate::controls::{LiveLine, PanelValues};
use crate::scene::ModuleView;
use crate::trace::Segment;
use kudelma_style::Style;
use kudelma_ui_core::{Color, Point};

/// A face as it is now: its picture at what is set, the lines that move over
/// it, and at the Full step (`full`) the small shapes in the port rows of
/// `module`'s outputs.
pub(crate) fn draw(
    layout: &FaceLayout,
    (module, widget, face): (&ModuleView, usize, &FaceView),
    (values, bands): (&PanelValues, &[[f32; 2]]),
    full: bool,
    style: &Style,
    picture: &mut Picture<'_>,
) {
    let at = (module.id, widget);
    let value = values.get(module.id, widget).and_then(|value| value.face.as_ref());
    let moved = !values.live_curves(module.id, widget).is_empty();
    build_moved(layout, face, value, (bands, moved), full, style, picture);
    if layout.fits {
        for curve in values.live_curves(module.id, widget) {
            picture
                .shapes
                .extend(teeth::fill(layout, &curve.columns, style.face_band(), style));
        }
    }
    picture.lines.extend(live_lines(layout, values, at, style));
    if full {
        picture.shapes.extend(small_shapes(module, value, style));
    }
}

/// How a live curve's line runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Run {
    /// Unbroken: a module that moves by itself.
    Solid,
    /// In the thin dashes of every live shape.
    Thin,
    /// In the longer dashes of a line as wide as a set curve, whose round
    /// ends would close the thin pattern's gaps.
    Strong,
}

/// How a live curve is drawn.
#[derive(Debug, Clone, Copy)]
pub(crate) struct LiveLook {
    /// Its colour.
    colour: Color,
    /// Its width.
    width: f32,
    /// How it runs: dashed for a value that a cable or an assignment moves.
    run: Run,
}

impl LiveLook {
    /// The live curve's look on `value`'s picture. A module that moves by
    /// itself is drawn where it is now, white and solid (visual-system.md, A
    /// scale of hues). Else it is dashed in the assignment colour, as every
    /// live shape is, and as strong as a set curve where that one falls back
    /// behind it.
    pub(crate) fn of(value: Option<&FaceValue>, style: &Style) -> Self {
        if value.is_some_and(|value| matches!(value.picture, FacePicture::Moving(_))) {
            return Self {
                colour: style.faces.now,
                width: style.faces.scale.now,
                run: Run::Solid,
            };
        }
        let (width, run) = if value.is_some_and(FaceValue::falls_back) {
            (style.faces.curve.width, Run::Strong)
        } else {
            (style.canvas.controls.live_shape_line, Run::Thin)
        };
        Self {
            colour: style.roles.assignment,
            width,
            run,
        }
    }
}

/// The live curves of a response curve, the values in use now, over its solid
/// ones (module-faces.md, The live curve). Each is cut where it leaves the
/// graph, as a solid curve is.
pub(crate) fn live_curve_lines(
    layout: &FaceLayout,
    curves: &[LiveLine],
    look: LiveLook,
    style: &Style,
) -> Vec<Segment> {
    if !layout.fits {
        return Vec::new();
    }
    let LiveLook {
        colour,
        width,
        run: look,
    } = look;
    let touches = width * 0.5 / layout.plot.height;
    let mut lines = Vec::new();
    for curve in curves {
        // The line, and the foot of the band where its teeth crowd.
        let line: Vec<_> = curve_points(layout, &curve.points, touches).collect();
        let foot = teeth::foot(layout, &curve.columns, width, style);
        let runs = [&line, &foot]
            .into_iter()
            .flat_map(|pieces| pieces.chunk_by(|a, b| a.2 == b.2));
        for run in runs.filter(|run| run[0].2) {
            let points: Vec<Point> = [run[0].0].into_iter().chain(run.iter().map(|piece| piece.1)).collect();
            let drawn = match look {
                Run::Solid => points.windows(2).map(|ends| (ends[0], ends[1])).collect(),
                Run::Thin => crate::controls::live_dashes(&points, style),
                Run::Strong => cut(run, &style.faces.curve.dash, width),
            };
            let min_px = style.canvas.trace.min_px;
            lines.extend(
                drawn
                    .into_iter()
                    .map(|(from, to)| Segment::with_width(from, to, colour, layout.area, width, min_px)),
            );
        }
    }
    lines
}

/// What the response curve `(module, widget)` draws at the values in use now:
/// its live curves, and its live marks (module-faces.md, The live curve).
/// Nothing on a face of another kind.
fn live_lines(
    layout: &FaceLayout,
    values: &PanelValues,
    (module, widget): (u32, usize),
    style: &Style,
) -> Vec<Segment> {
    let picture = values.get(module, widget).and_then(|value| value.face.as_ref());
    if picture.is_none_or(|value| !value.picture.is_response()) {
        return Vec::new();
    }
    let mut lines = Vec::new();
    // A sweep is drawn where it is now, and where it starts before the
    // module has run.
    if let Some(FacePicture::Moving(moving)) = picture.map(|value| &value.picture)
        && let Some(rest) = &moving.rest
    {
        let now = values.moving_lines(module, widget).unwrap_or(rest);
        lines.extend(moving::lines(layout, now, style));
    }
    let look = LiveLook::of(picture, style);
    lines.extend(live_curve_lines(
        layout,
        values.live_curves(module, widget),
        look,
        style,
    ));
    lines.extend(live_mark_lines(layout, values.live_marks(module, widget), style));
    lines
}

/// The live marks of a response curve: a solid line over the graph's height
/// at each frequency in use now, in the assignment colour (module-faces.md,
/// The live curve). A mark is solid, for the knob's cutoff line is dotted.
pub(crate) fn live_mark_lines(layout: &FaceLayout, marks: &[f32], style: &Style) -> Vec<Segment> {
    if !layout.fits {
        return Vec::new();
    }
    let (colour, width) = (style.roles.assignment, style.canvas.controls.live_shape_line);
    marks
        .iter()
        .map(|&x| {
            let (from, to) = (layout.at(x, 0.0), layout.at(x, 1.0));
            Segment::with_width(from, to, colour, layout.area, width, style.canvas.trace.min_px)
        })
        .collect()
}

#[cfg(test)]
mod tests;
