//! A note picture in its phrase form: a clip of notes over its whole length,
//! with its bar lines and the names of its highest and lowest note
//! (module-faces.md, The phrase picture). The notes that sound and the "now"
//! line move, so the overlay draws them.

use super::{Archetype, FaceLayout, FaceView, WELL_PADDING};
use kudelma_style::{DARK, Style};
use kudelma_ui::paint::Shape;
use kudelma_ui_core::{Color, Point, Rect, Size};

impl FaceView {
    /// Where the mark that opens the notes of a phrase picture at `rect` is
    /// drawn: outside the well, its right edge in line with the well's, so it
    /// covers no note. It is under the well, level with the captions of the row
    /// there, or just over it where the letters of its phrases are under it
    /// (note-editor.md, Where it opens). None on any other face.
    pub fn notes_mark(&self, rect: Rect, style: &Style) -> Option<Rect> {
        let Archetype::Phrase { turns } = self.archetype else {
            return None;
        };
        let side = style.canvas.controls.curve_expand;
        let right = rect.x + rect.width - style.faces.well.inset;
        let beyond = style.canvas.tile.grid * 0.5;
        let middle = if turns {
            rect.y - beyond
        } else {
            rect.y + rect.height + beyond
        };
        Some(Rect::new(
            Point::new(right - side, middle - side * 0.5),
            Size::new(side, side),
        ))
    }

    /// The square that takes a press of the mark, centred on it.
    pub fn notes_mark_target(&self, rect: Rect, style: &Style) -> Option<Rect> {
        let controls = &style.canvas.controls;
        let beyond = (controls.curve_expand_target - controls.curve_expand) * 0.5;
        Some(self.notes_mark(rect, style)?.expand(beyond))
    }
}

/// What a phrase picture draws while nothing plays.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PhrasePicture {
    /// The notes that can sound, in the clip's order.
    pub notes: Vec<PhraseNote>,
    /// How many bars the phrase is long.
    pub bars: u32,
    /// How many quarter notes it is long.
    pub beats: f32,
    /// The names of the highest and the lowest note. The second is empty where
    /// all notes have one pitch, and both are for a phrase with no notes.
    pub names: [String; 2],
    /// How many semitones the highest note stands over the lowest.
    pub semitones: f32,
    /// Why there is nothing to see, for a phrase with no note that can sound.
    /// Empty for any other.
    pub empty: String,
}

/// One note of a phrase.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PhraseNote {
    /// Its number in the clip.
    pub index: usize,
    /// Where it starts along the phrase, from 0 to 1.
    pub from: f32,
    /// Where it ends, at most 1.
    pub to: f32,
    /// Where the next note at its pitch starts, if one does.
    pub next: Option<f32>,
    /// Its height, from 0 for the lowest to 1 for the highest.
    pub y: f32,
}

/// What a phrase picture shows live.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PhraseLive {
    /// The place in the phrase, from 0 to 1.
    pub place: f32,
    /// The notes that sound, by their place in [`PhrasePicture::notes`].
    pub sounding: Vec<usize>,
}

/// The plot of a phrase picture: right of a column for the names, with room for
/// half a bar over the highest note and under the lowest.
pub(super) fn plot(layout: &FaceLayout) -> Rect {
    let area = layout.area;
    let phrase = &DARK.faces.phrase;
    let side = WELL_PADDING + DARK.faces.notes.bar * 0.5;
    Rect::new(
        Point::new(area.x + phrase.names, area.y + side),
        Size::new(
            (area.width - phrase.names - WELL_PADDING).max(0.0),
            (area.height - 2.0 * side).max(0.0),
        ),
    )
}

/// How high every note is: a full bar, or less where a semitone is closer than
/// that, and never under the least height.
fn height(layout: &FaceLayout, picture: &PhrasePicture, style: &Style) -> f32 {
    let notes = &style.faces.notes;
    let semitone = layout.plot.height / picture.semitones.max(1.0);
    (semitone - notes.apart).min(notes.bar).max(notes.thin)
}

/// The bar of `note`, or the taller one it has while it sounds. One that follows
/// it at the same pitch stays apart from it, also where the two stand closer than
/// the least width: the bar then takes half of the way.
fn bar(layout: &FaceLayout, picture: &PhrasePicture, note: &PhraseNote, sounds: bool, style: &Style) -> Shape {
    let notes = &style.faces.notes;
    let (colour, more) = if sounds {
        (style.roles.light_on, 2.0 * style.faces.phrase.lit)
    } else {
        (style.roles.pitch, 0.0)
    };
    let height = height(layout, picture, style) + more;
    let (from, to) = (layout.at(note.from, note.y), layout.at(note.to, note.y));
    let width = (to.x - from.x - notes.clear).max(notes.thin);
    let width = note.next.map_or(width, |next| {
        let room = layout.at(next, note.y).x - from.x;
        width.min((room - notes.clear).max(room * 0.5))
    });
    let rect = Rect::new(Point::new(from.x, from.y - height * 0.5), Size::new(width, height));
    Shape::new(rect, notes.radius, colour, Color::TRANSPARENT, 0.0)
}

/// An upright line at `x` along the phrase, over the height of the well.
fn upright(layout: &FaceLayout, x: f32, width: f32, colour: Color) -> Shape {
    let area = layout.area;
    let rect = Rect::new(
        Point::new(layout.at(x, 0.0).x - width * 0.5, area.y + WELL_PADDING * 0.5),
        Size::new(width, (area.height - WELL_PADDING).max(0.0)),
    );
    Shape::new(rect, 0.0, colour, Color::TRANSPARENT, 0.0)
}

/// The bars from one line to the next: 1, or the first of 2, 4, 8 and so on
/// whose lines stand far enough apart.
fn bars_apart(layout: &FaceLayout, bars: u32, style: &Style) -> u32 {
    let one = layout.plot.width / bars.max(1) as f32;
    let mut apart = 1;
    while one * (apart as f32) < style.faces.phrase.bar_apart && apart < bars {
        apart *= 2;
    }
    apart
}

/// The still picture: the bar lines inside the phrase, and the notes over them.
/// A phrase that says why it is empty has no bar lines, as they would run through
/// the words.
pub(crate) fn build(layout: &FaceLayout, picture: &PhrasePicture, style: &Style, shapes: &mut Vec<Shape>) {
    if !picture.empty.is_empty() {
        return;
    }
    let apart = bars_apart(layout, picture.bars, style);
    for bar in (apart..picture.bars).step_by(apart as usize) {
        let x = bar as f32 / picture.bars as f32;
        shapes.push(upright(layout, x, style.faces.grid_width, style.faces.grid));
    }
    for note in &picture.notes {
        shapes.push(bar(layout, picture, note, false, style));
    }
}

/// The live marks: the notes that sound, lit and taller, and the "now" line over them.
/// In a phrase that says why it is empty the line is broken at the words, so it
/// does not strike them through.
pub(crate) fn marks(layout: &FaceLayout, picture: &PhrasePicture, live: &PhraseLive, style: &Style) -> Vec<Shape> {
    let lit = live.sounding.iter().filter_map(|&index| picture.notes.get(index));
    let mut shapes: Vec<Shape> = lit.map(|note| bar(layout, picture, note, true, style)).collect();
    let line = upright(layout, live.place, style.faces.phrase.now, style.faces.now);
    let Some((_, middle)) = empty(layout, picture) else {
        shapes.push(line);
        return shapes;
    };
    let [x, y, width, height] = line.rect();
    // The words, and half their height free over and under them.
    let gap = style.canvas.text.label;
    for (from, to) in [(y, middle.y - gap), (middle.y + gap, y + height)] {
        let rect = Rect::new(Point::new(x, from), Size::new(width, (to - from).max(0.0)));
        shapes.push(Shape::new(rect, 0.0, style.faces.now, Color::TRANSPARENT, 0.0));
    }
    shapes
}

/// The words of a phrase with no note that can sound, and the middle of the well,
/// where they are centred.
pub(crate) fn empty<'a>(layout: &FaceLayout, picture: &'a PhrasePicture) -> Option<(&'a str, Point)> {
    let middle = Point::new(layout.area.x + layout.area.width * 0.5, layout.area.center_y());
    (!picture.empty.is_empty()).then_some((picture.empty.as_str(), middle))
}

/// The names of the highest and the lowest note, each with the point its line's
/// left end is centred on.
pub(crate) fn labels<'a>(layout: &FaceLayout, picture: &'a PhrasePicture) -> Vec<(&'a str, Point)> {
    let places = if picture.names[1].is_empty() {
        [0.5, 0.0]
    } else {
        [1.0, 0.0]
    };
    let names = picture.names.iter().map(String::as_str).zip(places);
    names
        .filter(|(name, _)| !name.is_empty())
        .map(|(name, y)| {
            let y = layout.at(0.0, y).y;
            (name, Point::new(layout.area.x + WELL_PADDING, y))
        })
        .collect()
}

#[cfg(test)]
mod tests;
