//! The split face (module-faces.md, The split face): an example tone and
//! the difference and the sum it splits into, as stems on a linear
//! frequency axis. The app places each stem from 0 at the axis start to 1 at
//! its end; the canvas draws them and finds the words that have room. It is
//! a still picture, built on change.

use super::taps::Side;
use super::{FaceLayout, Picture};
use crate::trace::Segment;
use kudelma_style::{DARK, FaceLine, SignalRole, Style};
use kudelma_ui::paint::Shape;
use kudelma_ui_core::{Color, Point, Rect, Size};

/// The axis is the number line's: layout.
const LINE: FaceLine = DARK.faces.line;
/// A stem's width, the taps face's: layout.
const STEM: f32 = DARK.faces.taps.stem_width;
/// The height of a line of the face's words.
const TEXT: f32 = crate::tile_text::LABEL_SIZE * super::LINE_HEIGHT;

/// The row over the plot for the tone's name.
pub const TOP_BAND: f32 = TEXT;
/// The row under the plot for the words on the spacing, with a gap that
/// keeps them off the axis.
pub const LABEL_BAND: f32 = DARK.faces.handle.apart + TEXT;

/// What a split face draws, from the module's own levels.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SplitPicture {
    /// The axis's end in Hz: it starts at 0 Hz.
    pub end: f32,
    /// The example tone's place along the axis, from 0 to 1.
    pub tone: f32,
    /// How much of the tone is left, from 0 to 1.
    pub kept: f32,
    /// The places of the difference and of the sum.
    pub sides: [f32; 2],
    /// How loud each of them is, from 0 to 1.
    pub level: f32,
    /// True when the difference passed 0 Hz and turned back, so it is
    /// drawn faint where it sounds.
    pub folded: bool,
    /// True when the spacing is not known, as with a cable in the
    /// modulator: the side stems are dashed.
    pub unknown: bool,
    /// The names over the tone, the difference, and the sum.
    pub names: [String; 3],
    /// What the row under the axis says; empty for nothing.
    pub under: String,
    /// The sum at the values the module plays now, while Frequency or Mix is
    /// modulated: its stem's foot and top, each in Hz and by its level.
    /// Empty draws none.
    pub live: Vec<[f32; 2]>,
}

/// The x of the tone's stem, the difference's, and the sum's.
fn stems(layout: &FaceLayout, picture: &SplitPicture) -> [f32; 3] {
    let [difference, sum] = picture.sides;
    [picture.tone, difference, sum].map(|place| layout.at(place, 0.0).x)
}

/// The arrow of a part past the axis's right end, its tip just inside the
/// end at height `level`, pointing out: the number line's.
fn past_end(layout: &FaceLayout, level: f32, colour: Color, shapes: &mut Vec<Shape>) {
    let end = layout.at(1.0, level);
    let tip = Point::new(end.x - STEM * 0.5 - LINE.arrow_width, end.y);
    super::number_line::head(tip, 1.0, colour, shapes);
}

/// An upright rectangle round `x`, from `top` to `bottom`.
fn upright(x: f32, top: f32, bottom: f32, colour: Color) -> Shape {
    Shape::new(
        Rect::new(
            Point::new(x - STEM * 0.5, top),
            Size::new(STEM, (bottom - top).max(0.0)),
        ),
        0.0,
        colour,
        Color::TRANSPARENT,
        0.0,
    )
}

/// The still picture: the axis; the tone's stem faint at the level it goes
/// in at, and what is left of it bright; and the difference and the
/// sum. At the Reduced step (`full` false) no modulated sum.
pub(crate) fn build(layout: &FaceLayout, picture: &SplitPicture, full: bool, style: &Style, out: &mut Picture<'_>) {
    let plot = layout.plot;
    let axis = plot.y + plot.height;
    out.shapes.push(Shape::new(
        Rect::new(
            Point::new(plot.x, axis - LINE.axis_width * 0.5),
            Size::new(plot.width, LINE.axis_width),
        ),
        0.0,
        style.faces.line.axis,
        Color::TRANSPARENT,
        0.0,
    ));
    let (bright, faint) = (style.signal(SignalRole::Audio), style.trace_faint(SignalRole::Audio));
    let top = |level: f32| layout.at(0.0, level).y;
    let [tone, difference, sum] = stems(layout, picture);
    out.shapes.push(upright(tone, top(1.0), axis, faint));
    let mut stem = |x: f32, level: f32, colour: Color, dashed: bool| {
        if level <= 0.0 {
            return;
        }
        if !dashed {
            out.shapes.push(upright(x, top(level), axis, colour));
            return;
        }
        // Dashes from the axis up, the last one cut at the stem's top.
        let [dash, gap] = LINE.dash;
        let mut from = axis;
        while from > top(level) && dash > 0.0 {
            out.shapes.push(upright(x, (from - dash).max(top(level)), from, colour));
            from -= dash + gap;
        }
    };
    stem(tone, picture.kept, bright, false);
    let turned = if picture.folded { faint } else { bright };
    stem(difference, picture.level, turned, picture.unknown);
    stem(sum, picture.level, bright, picture.unknown);
    if !full {
        return;
    }
    if let &[foot, tip] = &picture.live[..] {
        // A cable's frequency is not known, so the sum stays in its place.
        let place = |hz: f32| {
            if picture.unknown {
                picture.sides[1]
            } else {
                hz / picture.end
            }
        };
        let (controls, colour) = (&style.canvas.controls, style.roles.assignment);
        let points = [foot, tip].map(|[hz, level]| layout.at(place(hz), level));
        out.lines.extend(
            crate::controls::live_dashes(&points, style)
                .into_iter()
                .map(|(from, to)| {
                    Segment::with_width(
                        from,
                        to,
                        colour,
                        layout.area,
                        controls.live_shape_line,
                        style.canvas.trace.min_px,
                    )
                }),
        );
        if place(tip[0]) > 1.0 {
            past_end(layout, tip[1], colour, out.shapes);
        }
    }
}

/// A word on the face, with its anchor in world units and its side.
type Label<'a> = (&'a str, Point, Side);

/// The words on the face: the tone's name over its stem; the names of the
/// difference and the sum ([`side_names`]); and the row under the axis.
pub fn labels<'a>(layout: &FaceLayout, picture: &'a SplitPicture) -> Vec<Label<'a>> {
    let plot = layout.plot;
    let axis = plot.y + plot.height;
    let tone_name = &picture.names[0];
    let half = crate::scene::text_width(tone_name, crate::tile_text::LABEL_SIZE) * 0.5;
    let tone = stems(layout, picture)[0];
    let over = tone.clamp(plot.x + half, (plot.x + plot.width - half).max(plot.x + half));
    let mut labels = vec![(tone_name.as_str(), Point::new(over, plot.y - TEXT * 0.5), Side::Centre)];
    if !picture.under.is_empty() {
        labels.push((
            picture.under.as_str(),
            Point::new(plot.center_x(), axis + LABEL_BAND - TEXT * 0.5),
            Side::Centre,
        ));
    }
    if picture.level > 0.0 {
        labels.extend(side_names(layout, picture));
    }
    labels
}

/// The names of the sum and the difference. Both stand beside their tops
/// where both have room there, away from the tone or else on the other side,
/// and else both stand over their stems, so the two always look alike. Where
/// neither way holds both, each takes the first place that is free, and one
/// with none is left out: the spoken line says it.
fn side_names<'a>(layout: &FaceLayout, picture: &'a SplitPicture) -> Vec<Label<'a>> {
    let plot = layout.plot;
    let (left, right) = (layout.area.x, layout.area.x + layout.area.width);
    let [tone, difference, sum] = stems(layout, picture);
    let [_, difference_name, sum_name] = &picture.names;
    // A name keeps the gap that handles keep from each other.
    let apart = DARK.faces.handle.apart;
    let width = |text: &str| crate::scene::text_width(text, crate::tile_text::LABEL_SIZE);
    let clear = |[from, to]: [f32; 2], x: f32| to <= x - apart || from >= x + apart;
    let top = layout.at(0.0, picture.level).y;
    let lowest = plot.y + plot.height - TEXT * 0.5 - LINE.axis_width;
    let beside = |name: &'a str, x: f32, leftward: bool| -> Option<Label<'a>> {
        let room = STEM * 0.5 + apart;
        let y = top.min(lowest);
        [leftward, !leftward].into_iter().find_map(|to_left| {
            let at = if to_left { x - room } else { x + room };
            let from = if to_left { at - width(name) } else { at };
            let span = [from, from + width(name)];
            let fits = span[0] >= left && span[1] <= right && [tone, difference, sum].iter().all(|&x| clear(span, x));
            fits.then_some((name, Point::new(at, y), if to_left { Side::End } else { Side::Start }))
        })
    };
    // Over its stem, slid along to stay in the plot and off the tone's
    // stem, the only one so high, and still over its own.
    let over = |name: &'a str, x: f32| -> Option<Label<'a>> {
        let half = width(name) * 0.5;
        let (mut low, mut high) = (plot.x + half, plot.x + plot.width - half);
        if x < tone {
            high = high.min(tone - apart - half);
        } else {
            low = low.max(tone + apart + half);
        }
        let centre = if low <= high { x.clamp(low, high) } else { return None };
        let y = top - LINE.axis_width - TEXT * 0.5;
        ((centre - x).abs() <= half + 0.01).then_some((name, Point::new(centre, y), Side::Centre))
    };
    let span = |&(name, at, side): &Label<'_>| {
        let from = match side {
            Side::Start => at.x,
            Side::Centre => at.x - width(name) * 0.5,
            Side::End => at.x - width(name),
        };
        [from, from + width(name)]
    };
    let meet = |a: &Label<'_>, b: &Label<'_>| {
        let ([a0, a1], [b0, b1]) = (span(a), span(b));
        a0 < b1 + apart && b0 < a1 + apart && (a.1.y - b.1.y).abs() < TEXT
    };
    let (first, second) = (
        (sum_name.as_str(), sum, false),
        (difference_name.as_str(), difference, true),
    );
    let both = |a: Option<Label<'a>>, b: Option<Label<'a>>| Some([a?, b?]).filter(|[a, b]| !meet(a, b));
    let alike = both(beside(first.0, first.1, first.2), beside(second.0, second.1, second.2))
        .or_else(|| both(over(first.0, first.1), over(second.0, second.1)));
    if let Some(pair) = alike {
        return pair.to_vec();
    }
    // The sum first, then the difference: at a fold it gives way.
    let mut placed: Vec<Label<'a>> = Vec::new();
    for (name, x, leftward) in [first, second] {
        // Beside its stem and under its top, a name clears one over the next
        // stem.
        let under = beside(name, x, leftward).map(|(name, at, side)| {
            let y = (top + TEXT * 0.5).min(lowest);
            (name, Point::new(at.x, y), side)
        });
        let places = [beside(name, x, leftward), over(name, x), under];
        if let Some(label) = places
            .into_iter()
            .flatten()
            .find(|label| !placed.iter().any(|other| meet(label, other)))
        {
            placed.push(label);
        }
    }
    placed
}

#[cfg(test)]
mod tests;
