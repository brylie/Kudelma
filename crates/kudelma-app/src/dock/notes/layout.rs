//! Where a time and a pitch are in the note editor, and back, and the steps
//! that Snap goes by.

use super::rows::Rows;
use super::{Phrase, SEMITONES, View};
use crate::style;
use kudelma_core::Note;
use kudelma_style::DARK;
use kudelma_ui_core::{Point, Rect, Size};
use std::rc::Rc;

/// The lowest pitch of a row, in semitones from middle C: MIDI note 0.
pub(super) const LOWEST: f32 = -60.0;
/// The highest one: MIDI note 127.
pub(super) const HIGHEST: f32 = 67.0;

/// How far past the last bar the view goes, in bars.
const PAST: f32 = 4.0;

/// The step that a drawn or moved note goes by (note-editor.md; the same list
/// as the automation lanes').
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Snap {
    /// Any time.
    Off,
    /// A bar of the time signature.
    Bar,
    /// A beat of the time signature.
    #[default]
    Beat,
    /// A note length: its label, and its share of a quarter note over 12.
    Length(&'static str, u8),
}

impl Snap {
    /// Every choice, in the order of the list.
    pub(crate) const ALL: &'static [Self] = &[
        Self::Off,
        Self::Bar,
        Self::Beat,
        Self::Length("1/2", 24),
        Self::Length("1/2 dotted", 36),
        Self::Length("1/2 triplet", 16),
        Self::Length("1/4", 12),
        Self::Length("1/4 dotted", 18),
        Self::Length("1/4 triplet", 8),
        Self::Length("1/8", 6),
        Self::Length("1/8 dotted", 9),
        Self::Length("1/8 triplet", 4),
        Self::Length("1/16", 3),
    ];

    /// Its words in the list.
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Bar => "Bar",
            Self::Beat => "Beat",
            Self::Length(label, _) => label,
        }
    }

    /// The choice with this label, as the preferences file names it.
    pub(crate) fn named(label: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|snap| snap.label() == label)
    }

    /// Its place in the list.
    pub(crate) fn place(self) -> usize {
        Self::ALL.iter().position(|snap| *snap == self).unwrap_or(0)
    }

    /// Its step in quarter notes, where a bar and a beat are `bar` and `beat`.
    pub(super) fn step(self, bar: f32, beat: f32) -> Option<f32> {
        match self {
            Self::Off => None,
            Self::Bar => Some(bar),
            Self::Beat => Some(beat),
            Self::Length(_, twelfths) => Some(f32::from(twelfths) / 12.0),
        }
    }
}

/// How high a row of `view` is where the notes are `height` high: as high as
/// lets the rows of the phrase fit, in whole pixels, so its edges are sharp.
pub(super) fn row_height(view: &View, height: f32) -> f32 {
    let dock = style::DOCK;
    (height / view.rows).clamp(dock.row_min, dock.row).floor()
}

/// How high the notes are in an editor with `height` under its ruler: less the
/// bars, where there is room for both.
pub(super) fn notes_height(height: f32) -> f32 {
    let below = style::DOCK.below;
    if height >= below * 3.0 { height - below } else { height }
}

/// How much of an editor `height` high the strip of the whole loop takes, with
/// the room under it. It shows only where the number fields do too, so in a low
/// dock the strip is the first of the two to go.
pub(super) fn strip_height(height: f32) -> f32 {
    let dock = style::DOCK;
    // The highest an editor is with no fields under it.
    let alone = dock.min_height + dock.fields - dock.edge - dock.title;
    if height >= alone { dock.strip } else { 0.0 }
}

/// The latest time the left edge can be at.
pub(super) fn latest(phrase: &Phrase) -> f32 {
    let last = phrase.notes().iter().map(|note| note.start + note.length);
    last.fold(phrase.end(), f32::max) + PAST * phrase.bar()
}

/// Where everything is in the editor's bounds.
#[derive(Debug, Clone)]
pub(super) struct Layout {
    /// The strip of the whole loop: no height where there is no room.
    pub(super) strip: Rect,
    /// The ruler over the notes.
    pub(super) ruler: Rect,
    /// The column of keys.
    pub(super) keys: Rect,
    /// The notes.
    pub(super) notes: Rect,
    /// The bars under them: no height where there is no room.
    pub(super) below: Rect,
    from: f32,
    span: f32,
    /// The place in the middle, in rows from the lowest.
    middle: f32,
    /// The rows.
    pub(super) ladder: Rc<Rows>,
    /// How high a row is.
    pub(super) row_height: f32,
}

impl Layout {
    /// The layout of `view` in `bounds`, with the rows of `ladder`.
    pub(super) fn new(view: &View, ladder: &Rc<Rows>, bounds: Rect) -> Self {
        let dock = style::DOCK;
        let strip = strip_height(bounds.height);
        let (left, top) = (bounds.x + dock.keys, bounds.y + strip + dock.ruler);
        let under = (bounds.height - strip - dock.ruler).max(0.0);
        let size = Size::new((bounds.width - dock.keys).max(0.0), notes_height(under));
        // The rows stop at the first and the last one, so nothing past them is
        // drawn while there is enough to fill the height.
        let row = row_height(view, size.height);
        let half = size.height / row * 0.5;
        let (low, high) = (half - 0.5, ladder.last() as f32 + 0.5 - half);
        Self {
            strip: Rect::new(
                Point::new(left, bounds.y),
                Size::new(
                    (size.width - style::SPACE_SMALL).max(0.0),
                    (strip - style::SPACE_SMALL).max(0.0),
                ),
            ),
            ruler: Rect::new(Point::new(left, bounds.y + strip), Size::new(size.width, dock.ruler)),
            keys: Rect::new(Point::new(bounds.x, top), Size::new(dock.keys, size.height)),
            notes: Rect::new(Point::new(left, top), size),
            below: Rect::new(
                Point::new(left, top + size.height),
                Size::new(size.width, under - size.height),
            ),
            from: view.from,
            span: view.span,
            ladder: Rc::clone(ladder),
            row_height: row,
            middle: {
                let middle = if low < high {
                    ladder.place(view.middle).clamp(low, high)
                } else {
                    (low + high) * 0.5
                };
                let edge = top + size.height * 0.5 + (middle - 0.5) * row;
                middle + (edge.round() - edge) / row
            },
        }
    }

    /// Pixels in a quarter note.
    pub(super) fn per_quarter(&self) -> f32 {
        (self.notes.width - style::DOCK.lead).max(1.0) / self.span
    }

    /// Where `time` is, in quarter notes.
    pub(super) fn x(&self, time: f32) -> f32 {
        self.notes.x + style::DOCK.lead + (time - self.from) * self.per_quarter()
    }

    /// The time at `x`.
    pub(super) fn time(&self, x: f32) -> f32 {
        self.from + (x - self.notes.x - style::DOCK.lead) / self.per_quarter()
    }

    /// Where a pitch is, in semitones from middle C.
    pub(super) fn y(&self, semitone: f32) -> f32 {
        self.row_y(self.ladder.place(semitone))
    }

    /// Where the middle of the row at `place` is.
    fn row_y(&self, place: f32) -> f32 {
        self.notes.center_y() + (self.middle - place) * self.row_height
    }

    /// The place at `y`, not rounded to a row.
    pub(super) fn place(&self, y: f32) -> f32 {
        self.middle - (y - self.notes.center_y()) / self.row_height
    }

    /// The pitch of the row at `y`, in semitones from middle C.
    pub(super) fn semitone(&self, y: f32) -> f32 {
        self.ladder.row(self.ladder.at(self.place(y))).semitone
    }

    /// Where the bars of `notes` are, across. The bars of notes that
    /// start together stand side by side, the lowest note first. They stand
    /// closer where the next note starts soon, or the loop ends at `end`, so none
    /// passes either.
    pub(super) fn bars(&self, notes: &[Note], end: f32) -> Vec<f32> {
        let mut xs = vec![0.0; notes.len()];
        let order: Vec<usize> = super::edits::in_time(notes);
        let mut groups = order.chunk_by(|a, b| notes[*a].start == notes[*b].start).peekable();
        while let Some(group) = groups.next() {
            let start = notes[group[0]].start;
            let x = self.x(start);
            let next = groups.peek().map(|next| notes[next[0]].start);
            // A note after the end has no end to stop at.
            let stops = next.into_iter().chain((start < end).then_some(end));
            let wide = style::DOCK.head[0];
            let apart = stops.fold(wide, |apart, stop| apart.min((self.x(stop) - x) / group.len() as f32));
            for (place, &at) in group.iter().enumerate() {
                xs[at] = x + apart * place as f32;
            }
        }
        xs
    }

    /// The room of the bars, less that of a head at each end.
    fn bar_room(&self) -> (f32, f32) {
        let head = style::DOCK.head[1];
        (self.below.y + head, (self.below.height - head * 2.0).max(1.0))
    }

    /// Where the middle of the head of a bar is that shows `share`.
    pub(super) fn share_y(&self, share: f32) -> f32 {
        let (top, height) = self.bar_room();
        top + (1.0 - share) * height
    }

    /// The share that a bar with its head at `y` shows, from 0 to 1.
    pub(super) fn share(&self, y: f32) -> f32 {
        let (top, height) = self.bar_room();
        (1.0 - (y - top) / height).clamp(0.0, 1.0)
    }

    /// The grip of the loop's end at `end`: from the top of the ruler to the
    /// bottom of the notes, on the side after it.
    pub(super) fn end_grip(&self, end: f32) -> Option<Rect> {
        let x = self.x(end);
        let grip = Rect::new(
            Point::new(x, self.ruler.y),
            Size::new(style::DOCK.end_grip, self.ruler.height + self.notes.height),
        );
        (x >= self.notes.x && x < self.notes.x + self.notes.width).then_some(grip)
    }

    /// The rows in view, from the lowest.
    pub(super) fn rows(&self) -> impl Iterator<Item = usize> + use<> {
        let (bottom, top) = (self.notes.y + self.notes.height, self.notes.y);
        self.ladder.at(self.place(bottom))..=self.ladder.at(self.place(top))
    }

    /// Row `at`, `width` wide from `x`, cut to the notes.
    pub(super) fn row(&self, at: usize, x: f32, width: f32) -> Option<Rect> {
        let height = self.row_height;
        let top = self.row_y(at as f32) - height * 0.5;
        let rect = Rect::new(Point::new(x, top), Size::new(width, height));
        cut(
            rect,
            Rect::new(
                Point::new(self.keys.x, self.notes.y),
                Size::new(self.notes.x + self.notes.width - self.keys.x, self.notes.height),
            ),
        )
    }

    /// Whether the bar of a note is out of view above the rows (`true`) or
    /// below them (`false`): less than half of its height shows.
    pub(super) fn out_of_view(&self, bar: Rect) -> Option<bool> {
        let middle = bar.center_y();
        let above = middle < self.notes.y;
        (above || middle > self.notes.y + self.notes.height).then_some(above)
    }

    /// The bar of `note`, not cut.
    pub(super) fn note(&self, note: &Note) -> Rect {
        let gap = DARK.faces.notes.apart;
        let height = self.row_height - gap * 2.0;
        let x = self.x(note.start);
        let width = (note.length * self.per_quarter() - gap).max(DARK.faces.notes.thin);
        Rect::new(
            Point::new(x, self.y(note.pitch * SEMITONES) - height * 0.5),
            Size::new(width, height),
        )
    }
}

/// `rect` inside `of`, or `None` when it is outside.
pub(super) fn cut(rect: Rect, of: Rect) -> Option<Rect> {
    let (left, top) = (rect.x.max(of.x), rect.y.max(of.y));
    let right = (rect.x + rect.width).min(of.x + of.width);
    let bottom = (rect.y + rect.height).min(of.y + of.height);
    (right > left && bottom > top).then(|| Rect::new(Point::new(left, top), Size::new(right - left, bottom - top)))
}
