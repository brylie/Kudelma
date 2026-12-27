//! The stereo field face (module-faces.md, The stereo field face): where a
//! sound sits between left and right, over a meter for each side, or how
//! wide it is, as a band round a centre line. The settings are still. The
//! place now, the meters, and the side part's level are live, drawn by the
//! overlay.

use super::taps::Side;
use super::{FaceLayout, HandlePlace, Picture};
use crate::controls::slot;
use crate::trace::Segment;
use kudelma_style::{DARK, FaceField, SignalRole, Style};
use kudelma_ui::paint::Shape;
use kudelma_ui_core::{Color, Point, Rect, Size};

/// The face's geometry: layout, read from `DARK`, so a handle and its press
/// target sit on the picture.
const FIELD: FaceField = DARK.faces.field;

/// The two meters' letters, left then right.
const SIDES: [&str; 2] = ["L", "R"];

/// What a stereo field face draws from the settings.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum FieldPicture {
    /// A track from left to right over a meter for each side.
    #[default]
    Place,
    /// A band round a centre line.
    Wide {
        /// How far the band reaches from the centre line, from 0 to 1.
        reach: f32,
        /// How far it reaches at the modulated width, as its top edge's two
        /// ends, dashed; empty while that is what is set.
        live: Vec<[f32; 2]>,
    },
}

/// What a stereo field face shows live.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct FieldLive {
    /// Where the sound sits now, from 0 at the left to 1 at the right; `None`
    /// on a band.
    pub now: Option<f32>,
    /// The meters: left and right, or the mid part and the side part, each
    /// from 0 to 1.
    pub levels: [f32; 2],
    /// True while a sound with no side part passes.
    pub mono: bool,
}

/// The height of the band's centre line: the face's middle.
fn centre(layout: &FaceLayout) -> f32 {
    layout.area.center_y()
}

/// How far the widest band reaches from the centre line, in world units.
fn full_reach(layout: &FaceLayout) -> f32 {
    (layout.area.height * 0.5 - FIELD.clear).max(0.0)
}

/// The word on a band while the sound has no side part.
const MONO: &str = "Mono";

/// Where the word stands from left to right: near the band's left end, clear
/// of the handle in the middle.
fn across_word(layout: &FaceLayout) -> [f32; 2] {
    let left = layout.plot.x + FIELD.word;
    [left, left + crate::text_width(MONO, DARK.canvas.text.label)]
}

/// The breaks in the lines the word would touch, each as wide as the word
/// with a gap on both sides, in the well's colour: the centre line, and the
/// band's edges and dashes while they are as near to it as the word is high.
/// The lines are still and the word is not, so the breaks go over them.
fn breaks(layout: &FaceLayout, reach: f32, live: &[[f32; 2]], style: &Style) -> Vec<Shape> {
    let (middle, full) = (centre(layout), full_reach(layout));
    let [from, to] = across_word(layout);
    let line = style.faces.field.line;
    let near = DARK.canvas.text.label * 0.5 + line;
    let up = [reach.clamp(0.0, 1.0)].into_iter().chain(live.first().map(|&[_, y]| y));
    std::iter::once(0.0)
        .chain(up.map(|up| up * full).filter(|&up| up > 0.0 && up < near))
        .flat_map(|up| [middle - up, middle + up])
        .map(|y| {
            // A pixel more than the line, so no soft edge of it is left.
            let high = line + 1.0;
            let rect = Rect::new(
                Point::new(from - FIELD.word_gap, y - high * 0.5),
                Size::new(to - from + 2.0 * FIELD.word_gap, high),
            );
            filled(rect, 0.0, style.surfaces.face_well)
        })
        .collect()
}

/// Where a handle at `place` stands: on the track, or on the band's top edge,
/// where its `y` is how far the band reaches.
pub(crate) fn handle_centre(layout: &FaceLayout, place: HandlePlace, wide: bool) -> Point {
    let along = place.x.clamp(0.0, 1.0);
    let x = layout.plot.x + along * layout.plot.width;
    if wide {
        Point::new(x, centre(layout) - place.y.clamp(0.0, 1.0) * full_reach(layout))
    } else {
        Point::new(x, layout.area.y + FIELD.track)
    }
}

/// The meter of side `index` when full, 0 for left and 1 for right.
fn meter(layout: &FaceLayout, index: usize) -> Rect {
    let middle = layout.area.y + FIELD.meters + FIELD.pitch * index as f32;
    let left = layout.area.x + FIELD.letters;
    let right = layout.area.x + layout.area.width - super::WELL_PADDING;
    Rect::new(
        Point::new(left, middle - FIELD.bar * 0.5),
        Size::new((right - left).max(0.0), FIELD.bar),
    )
}

/// A plain filled box.
fn filled(rect: Rect, radius: f32, colour: Color) -> Shape {
    Shape::new(rect, radius, colour, Color::TRANSPARENT, 0.0)
}

/// The still picture: the track with its centre tick and the empty meters, or
/// the band with its centre line and the ticks of an unchanged width.
pub(crate) fn build(layout: &FaceLayout, picture: &FieldPicture, style: &Style, out: &mut Picture<'_>) {
    let (plot, line) = (layout.plot, style.faces.field.line);
    let dim = style.surfaces.text_dim;
    match picture {
        FieldPicture::Place => {
            let middle = layout.area.y + FIELD.track;
            let [width, height] = FIELD.centre_tick;
            out.shapes.push(slot(
                Rect::new(
                    Point::new(plot.x, middle - FIELD.track_width * 0.5),
                    Size::new(plot.width, FIELD.track_width),
                ),
                FIELD.track_width * 0.5,
                style,
            ));
            out.shapes.push(filled(
                Rect::new(
                    Point::new(plot.center_x() - width * 0.5, middle - height * 0.5),
                    Size::new(width, height),
                ),
                0.0,
                dim,
            ));
            out.shapes
                .extend((0..SIDES.len()).map(|side| slot(meter(layout, side), FIELD.bar * 0.5, style)));
        }
        FieldPicture::Wide { reach, live } => {
            let (middle, full) = (centre(layout), full_reach(layout));
            let across = |y: f32, from: f32, to: f32, colour: Color| {
                filled(
                    Rect::new(Point::new(from, y - line * 0.5), Size::new(to - from, line)),
                    0.0,
                    colour,
                )
            };
            let (left, right) = (plot.x, plot.x + plot.width);
            out.shapes.push(across(middle, left, right, dim));
            // The band's edges meet the centre line at 0%, where the sound
            // is mono.
            let up = reach.clamp(0.0, 1.0) * full;
            let edge = style.signal(SignalRole::Audio);
            for side in [-1.0, 1.0] {
                out.shapes.push(across(middle + side * up, left, right, edge));
                // An unchanged width is half of the widest.
                let tick = middle + side * 0.5 * full;
                out.shapes.push(across(tick, right, right + FIELD.unity_tick, dim));
            }
            let (thin, min_px) = (style.canvas.controls.live_shape_line, style.canvas.trace.min_px);
            for side in [-1.0, 1.0] {
                let points: Vec<Point> = live
                    .iter()
                    .map(|&[x, y]| Point::new(left + x * (right - left), middle + side * y * full))
                    .collect();
                out.lines.extend(
                    crate::controls::live_dashes(&points, style)
                        .into_iter()
                        .map(|(from, to)| {
                            Segment::with_width(from, to, style.roles.assignment, layout.area, thin, min_px)
                        }),
                );
            }
        }
    }
}

/// The moving part: the sides' levels and the white mark at the place now,
/// or the side part's level inside the band. On a `full` face, one that
/// writes its words, the band's lines break for the word.
pub(crate) fn marks(
    layout: &FaceLayout,
    picture: &FieldPicture,
    live: &FieldLive,
    full: bool,
    style: &Style,
) -> Vec<Shape> {
    let mut shapes = Vec::new();
    match picture {
        FieldPicture::Place => {
            for (side, level) in live.levels.into_iter().enumerate().filter(|(_, level)| *level > 0.0) {
                let full = meter(layout, side);
                shapes.push(filled(
                    Rect::new(
                        full.position(),
                        Size::new(full.width * level.clamp(0.0, 1.0), full.height),
                    ),
                    FIELD.bar * 0.5,
                    style.slot_meter(),
                ));
            }
            if let Some(now) = live.now {
                let [width, height] = FIELD.now;
                let x = layout.plot.x + now.clamp(0.0, 1.0) * layout.plot.width;
                let y = layout.area.y + FIELD.track;
                shapes.push(filled(
                    Rect::new(Point::new(x - width * 0.5, y - height * 0.5), Size::new(width, height)),
                    0.0,
                    style.faces.now,
                ));
            }
        }
        FieldPicture::Wide { reach, live: used } => {
            let up = reach.clamp(0.0, 1.0) * full_reach(layout) * live.levels[1].clamp(0.0, 1.0);
            if up > 0.0 {
                shapes.push(filled(
                    Rect::new(
                        Point::new(layout.plot.x, centre(layout) - up),
                        Size::new(layout.plot.width, 2.0 * up),
                    ),
                    0.0,
                    style.trace_faint(SignalRole::Audio),
                ));
            }
            if full && live.mono {
                shapes.extend(breaks(layout, *reach, used, style));
            }
        }
    }
    shapes
}

/// The meters' letters, each before its meter; none beside a band.
pub fn labels(layout: &FaceLayout, picture: &FieldPicture) -> Vec<(&'static str, Point, Side)> {
    match picture {
        FieldPicture::Place => SIDES
            .into_iter()
            .enumerate()
            .map(|(side, letter)| {
                let at = Point::new(layout.area.x + super::WELL_PADDING, meter(layout, side).center_y());
                (letter, at, Side::Start)
            })
            .collect(),
        FieldPicture::Wide { .. } => Vec::new(),
    }
}

/// The word on a band's centre line while the sound has no side part, and
/// where it starts.
pub fn mono_word(layout: &FaceLayout, picture: &FieldPicture, live: &FieldLive) -> Option<(&'static str, Point)> {
    let wide = matches!(picture, FieldPicture::Wide { .. });
    let at = Point::new(across_word(layout)[0], centre(layout));
    (wide && live.mono).then_some((MONO, at))
}

#[cfg(test)]
mod tests;
