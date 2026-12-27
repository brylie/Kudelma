//! A response curve that moves by itself (module-faces.md, A curve that moves
//! by itself): the faint curves it moves between, the lines where it is now,
//! and on a sweep the strip of the phase that makes its notches.

use super::taps::Side;
use super::{FaceLayout, Picture, curve_points, cut, line_style};
use crate::trace::Segment;
use kudelma_style::{DARK, SignalRole, Style};
use kudelma_ui_core::{Point, Rect, Size};

/// What a response curve that moves by itself draws beyond its curves.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MovingPicture {
    /// The faint curves behind.
    pub faint: Vec<Vec<[f32; 2]>>,
    /// The way the curve's corner takes as it opens; empty on a sweep.
    pub path: Vec<[f32; 2]>,
    /// A sweep's lines while nothing is read, or motion is reduced. `None`
    /// on a curve that opens, whose own curve is the one set.
    pub rest: Option<MovingLines>,
    /// What the strip says at its left and at its right end.
    pub words: [String; 2],
}

/// Where a sweep is.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MovingLines {
    /// The left side's curve, then the right side's where it is another.
    pub curves: Vec<Vec<[f32; 2]>>,
    /// The left side's phase across the strip, from 1 with no turn to 0 at
    /// its whole turn.
    pub phase: Vec<[f32; 2]>,
    /// The points on it where the turned copy is opposite.
    pub opposite: Vec<[f32; 2]>,
}

/// How much of a swept face's height the strip and its words take.
pub(crate) const BAND: f32 = DARK.faces.motion.strip + DARK.faces.motion.words;

/// The strip of the phase: over the plot, as wide. `None` at the Reduced
/// step, whose plot takes its room.
fn strip(layout: &FaceLayout) -> Option<Rect> {
    let look = DARK.faces.motion;
    (layout.archetype == super::Archetype::SweptResponse).then(|| {
        let top = layout.area.y + super::HANDLE_MARGIN * 0.5;
        Rect::new(Point::new(layout.plot.x, top), Size::new(layout.plot.width, look.strip))
    })
}

/// The faint curves and the corner's way, under the curve that is set.
pub(super) fn build(layout: &FaceLayout, picture: &MovingPicture, full: bool, style: &Style, out: &mut Picture<'_>) {
    let thin = style.canvas.controls.live_shape_line;
    let faint = style.trace_faint(SignalRole::Audio);
    let lines = picture.faint.iter().map(|line| (line, faint));
    let path = full.then_some((&picture.path, style.surfaces.text_dim));
    for (line, colour) in lines.chain(path) {
        let pieces: Vec<_> = curve_points(layout, line, 0.0).collect();
        let min_px = style.canvas.trace.min_px;
        out.lines.extend(
            cut(&pieces, &[], thin)
                .into_iter()
                .map(|(from, to)| Segment::with_width(from, to, colour, layout.area, thin, min_px)),
        );
    }
}

/// The lines of a sweep where it is: the left side's curve solid, the right
/// side's dashed as a second output's is, and the phase over them.
pub(crate) fn lines(layout: &FaceLayout, now: &MovingLines, style: &Style) -> Vec<Segment> {
    if !layout.fits {
        return Vec::new();
    }
    let (audio, width) = (style.signal(SignalRole::Audio), style.faces.curve.width);
    let min_px = style.canvas.trace.min_px;
    let touches = width * 0.5 / layout.plot.height;
    let mut drawn = Vec::new();
    // The left side's last, so it is on top.
    for (side, line) in now.curves.iter().enumerate().rev() {
        let pieces: Vec<_> = curve_points(layout, line, touches).collect();
        drawn.extend(
            cut(&pieces, line_style(side, style), width)
                .into_iter()
                .map(|(from, to)| Segment::with_width(from, to, audio, layout.area, width, min_px)),
        );
    }
    let Some(strip) = strip(layout) else {
        return drawn;
    };
    let at = |[x, y]: [f32; 2]| Point::new(strip.x + x * strip.width, strip.y + (1.0 - y) * strip.height);
    let (grey, thin) = (style.surfaces.text_dim, style.canvas.controls.live_shape_line);
    drawn.extend(
        now.phase
            .windows(2)
            .map(|pair| Segment::with_width(at(pair[0]), at(pair[1]), grey, layout.area, thin, min_px)),
    );
    // A piece of no length draws its two round ends: a dot.
    let dot = style.faces.motion.dot;
    drawn.extend(
        now.opposite
            .iter()
            .map(|&place| Segment::with_width(at(place), at(place), grey, layout.area, dot, min_px)),
    );
    drawn
}

/// The strip's words, under its line.
pub(crate) fn labels<'a>(layout: &FaceLayout, picture: &'a MovingPicture) -> Vec<(&'a str, Point, Side)> {
    let Some(strip) = strip(layout) else {
        return Vec::new();
    };
    let y = strip.y + strip.height + DARK.faces.motion.words * 0.5;
    vec![
        (picture.words[0].as_str(), Point::new(strip.x, y), Side::Start),
        (
            picture.words[1].as_str(),
            Point::new(strip.x + strip.width, y),
            Side::End,
        ),
    ]
}

#[cfg(test)]
mod tests;
