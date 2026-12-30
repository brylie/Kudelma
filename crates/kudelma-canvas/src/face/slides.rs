//! The slide rows: a row for each voice on its way to a new note
//! (module-faces.md, The slide rows). The upright line in the middle is each
//! voice's own note, and the dot is where the voice is. The rows are the
//! still picture; the dots and the time are live, drawn by the overlay and
//! the paint list, so a slide builds no tile again. With no cable in, an
//! example stands there instead: three voices that go to one note, with time
//! to the right.

use super::taps::Side;
use super::{FaceLayout, Picture};
use crate::trace::Segment;
use kudelma_style::{DARK, Style};
use kudelma_ui::paint::Shape;
use kudelma_ui_core::{Color, Point, Rect, Size};

/// The most rows a face shows: as many voices as a cable carries.
pub const MAX_SLIDE_ROWS: usize = 16;

/// Where the axis bends, in semitones: nearly even under it, and closer and
/// closer past it, so a semitone shows and an octave fits.
const BEND: f32 = 3.0;

/// The end of the axis, in semitones: an octave. A longer way stands there
/// too.
const END: f32 = 12.0;

/// The still picture.
#[derive(Debug, Clone, PartialEq)]
pub enum SlidesPicture {
    /// A row for each of this many voices.
    Rows(usize),
    /// With no cable in, what the settings make of three slides.
    Example {
        /// Each slide's start, from 0 at the note to 1 at the top, and where
        /// it arrives, from 0 at the left to 1 at the right.
        slides: [[f32; 2]; 3],
        /// What takes the time: "new note".
        word: &'static str,
        /// The time that is set: "300 ms".
        time: String,
    },
}

/// What the rows show now.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SlidesLive {
    /// How far each voice is above its note, in semitones: 0 once it has
    /// arrived.
    pub gaps: [f32; MAX_SLIDE_ROWS],
    /// How long the last voice still needs: "5.0 s to go".
    pub words: String,
}

/// How far from the middle a voice `semitones` above its note stands: -1 at
/// the left end, 0 at its note, and 1 at the right end.
pub fn place(semitones: f32) -> f32 {
    let far = (semitones.abs() / BEND).ln_1p() / (END / BEND).ln_1p();
    far.min(1.0).copysign(semitones)
}

/// The room for the rows: all of the well over the row of words.
pub(super) fn plot(layout: &FaceLayout) -> Rect {
    let pad = DARK.faces.slides.pad;
    let area = layout.area;
    let foot = layout.readouts.map_or(area.y + area.height - pad, |row| row.y);
    Rect::new(
        Point::new(area.x + pad, area.y + pad),
        Size::new((area.width - 2.0 * pad).max(0.0), (foot - area.y - pad).max(0.0)),
    )
}

/// How tall each of `count` rows is.
fn row(layout: &FaceLayout, count: usize) -> f32 {
    (layout.plot.height / count.max(1) as f32).min(DARK.faces.slides.row)
}

/// The middle of each of `count` rows, from the top.
fn rows(layout: &FaceLayout, count: usize) -> impl Iterator<Item = f32> {
    let (plot, row) = (layout.plot, row(layout, count));
    let top = plot.center_y() - row * count as f32 * 0.5;
    (0..count).map(move |voice| top + (voice as f32 + 0.5) * row)
}

/// The rows' left end, past the column of numbers, and their width.
fn track(layout: &FaceLayout) -> (f32, f32) {
    let names = DARK.faces.slides.names;
    (layout.plot.x + names, (layout.plot.width - names).max(0.0))
}

/// The width of a dot in a row `row` high: it never touches the next one.
fn dot(row: f32, style: &Style) -> f32 {
    style.faces.slides.dot.min(row)
}

/// A bar of `size` centred on `at`.
fn bar(at: Point, [width, height]: [f32; 2], colour: Color) -> Shape {
    let corner = Point::new(at.x - width * 0.5, at.y - height * 0.5);
    let rect = Rect::new(corner, Size::new(width, height));
    Shape::new(rect, 0.0, colour, Color::TRANSPARENT, 0.0)
}

/// A dot `across` wide on `at`, with an edge of the well.
fn round(at: Point, across: f32, colour: Color, style: &Style) -> Shape {
    let half = across * 0.5;
    let rect = Rect::new(Point::new(at.x - half, at.y - half), Size::new(across, across));
    Shape::new(rect, half, colour, style.surfaces.face_well, style.faces.slides.edge)
}

/// The still picture: the rows under the line of the new notes, or the
/// example.
pub(crate) fn build(layout: &FaceLayout, picture: &SlidesPicture, style: &Style, out: &mut Picture<'_>) {
    let look = &style.faces.slides;
    let (plot, dim) = (layout.plot, style.surfaces.text_dim);
    match picture {
        SlidesPicture::Rows(count) => {
            let (left, width) = track(layout);
            let middle = left + width * 0.5;
            let axis = &style.faces.line;
            for y in rows(layout, (*count).min(MAX_SLIDE_ROWS)) {
                let row = bar(Point::new(middle, y), [width, axis.axis_width], axis.axis);
                out.shapes.push(row);
            }
            let goal = Point::new(middle, plot.center_y());
            out.shapes.push(bar(goal, [look.goal, plot.height], dim));
        }
        SlidesPicture::Example { slides, .. } => {
            let colour = style.roles.pitch;
            // The dots stand on the note's line, inside the plot.
            let inside = look.arrival * 0.5;
            let (note, high) = (plot.y + plot.height - inside, plot.height - inside);
            let (left, width) = (plot.x + inside, plot.width - look.arrival);
            let foot = Point::new(plot.center_x(), note);
            out.shapes.push(bar(foot, [plot.width, look.goal], dim));
            for &[start, arrives] in slides {
                let from = Point::new(left, note - start * high);
                let to = Point::new(left + arrives * width, note);
                out.lines.push(Segment::with_width(
                    from,
                    to,
                    colour,
                    layout.area,
                    style.faces.curve.width,
                    style.canvas.trace.min_px,
                ));
                out.over.push(round(to, look.arrival, colour, style));
            }
        }
    }
}

/// Where each voice is now: its dot, and a bar from there to its note. The
/// example has none.
pub(crate) fn marks(layout: &FaceLayout, picture: &SlidesPicture, live: &SlidesLive, style: &Style) -> Vec<Shape> {
    let &SlidesPicture::Rows(count) = picture else {
        return Vec::new();
    };
    let count = count.min(MAX_SLIDE_ROWS);
    let look = &style.faces.slides;
    let across = dot(row(layout, count), style);
    let (left, width) = track(layout);
    let (middle, reach) = (left + width * 0.5, (width - across) * 0.5);
    let mut shapes = Vec::new();
    for (y, &gap) in rows(layout, count).zip(&live.gaps) {
        let far = place(gap) * reach;
        if far != 0.0 {
            let between = Point::new(middle + far * 0.5, y);
            let size = [far.abs(), look.bar.min(across)];
            shapes.push(bar(between, size, style.roles.pitch));
        }
        shapes.push(round(Point::new(middle + far, y), across, style.faces.now, style));
    }
    shapes
}

/// One word of the face.
#[derive(Debug, Clone, PartialEq)]
pub struct SlideWord {
    /// The text.
    pub text: String,
    /// Its anchor.
    pub at: Point,
    /// Where the anchor is on the text.
    pub side: Side,
    /// True for a value, which is brighter than a name.
    pub value: bool,
}

/// The rows' numbers, while there is room for them, and the words under the
/// picture.
pub(crate) fn labels(layout: &FaceLayout, picture: &SlidesPicture, live: Option<&SlidesLive>) -> Vec<SlideWord> {
    let word = |text: &str, at: Point, side: Side, value: bool| SlideWord {
        text: text.to_string(),
        at,
        side,
        value,
    };
    let mut words = Vec::new();
    if let &SlidesPicture::Rows(count) = picture
        && row(layout, count) >= DARK.faces.slides.named
    {
        let x = layout.plot.x + DARK.faces.slides.names * 0.5;
        let numbers = rows(layout, count).enumerate();
        words.extend(numbers.map(|(voice, y)| word(&(voice + 1).to_string(), Point::new(x, y), Side::Centre, false)));
    }
    let Some(under) = layout.readouts else {
        return words;
    };
    let y = under.center_y();
    let ends = [Point::new(under.x, y), Point::new(under.x + under.width, y)];
    match picture {
        SlidesPicture::Rows(_) => {
            words.push(word("low", ends[0], Side::Start, false));
            words.push(word("high", ends[1], Side::End, false));
            if let Some(live) = live {
                let (left, width) = track(layout);
                let middle = Point::new(left + width * 0.5, y);
                words.push(word(&live.words, middle, Side::Centre, true));
            }
        }
        SlidesPicture::Example { word: name, time, .. } => {
            words.push(word(name, ends[0], Side::Start, false));
            words.push(word(time, ends[1], Side::End, true));
        }
    }
    words
}

#[cfg(test)]
mod tests;
