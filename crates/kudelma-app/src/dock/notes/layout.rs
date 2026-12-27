//! Where a time and a pitch are in the note editor, and back, and the steps
//! that Snap goes by.

use super::{Phrase, SEMITONES, View};
use crate::style;
use kudelma_core::Note;
use kudelma_style::DARK;
use kudelma_ui_core::{Point, Rect, Size};

/// The lowest row, in semitones from middle C: MIDI note 0.
pub(super) const LOWEST: f32 = -60.0;
/// The highest row: MIDI note 127.
pub(super) const HIGHEST: f32 = 67.0;

/// How far past the last bar the view goes, in bars.
const PAST: f32 = 4.0;

/// The step that a drawn or moved note goes by (note-editor.md; the same list
/// as the automation lanes').
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Snap {
    /// Any time.
    Off,
    /// A bar of the time signature.
    Bar,
    /// A beat of the time signature.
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

/// The latest time the left edge can be at.
pub(super) fn latest(phrase: &Phrase) -> f32 {
    let last = phrase.notes().iter().map(|note| note.start + note.length);
    last.fold(phrase.end(), f32::max) + PAST * phrase.bar()
}

/// Where everything is in the editor's bounds.
#[derive(Debug, Clone, Copy)]
pub(super) struct Layout {
    /// The ruler over the notes.
    pub(super) ruler: Rect,
    /// The column of keys.
    pub(super) keys: Rect,
    /// The notes.
    pub(super) notes: Rect,
    from: f32,
    span: f32,
    middle: f32,
    /// How high a row is.
    pub(super) row_height: f32,
}

impl Layout {
    /// The layout of `view` in `bounds`.
    pub(super) fn new(view: &View, bounds: Rect) -> Self {
        let dock = style::DOCK;
        let (left, top) = (bounds.x + dock.keys, bounds.y + dock.ruler);
        let size = Size::new(
            (bounds.width - dock.keys).max(0.0),
            (bounds.height - dock.ruler).max(0.0),
        );
        // The rows stop at the first and the last one, so nothing past them is
        // drawn while there is enough to fill the height.
        let row = row_height(view, size.height);
        let half = size.height / row * 0.5;
        let (low, high) = (LOWEST - 0.5 + half, HIGHEST + 0.5 - half);
        Self {
            ruler: Rect::new(Point::new(left, bounds.y), Size::new(size.width, dock.ruler)),
            keys: Rect::new(Point::new(bounds.x, top), Size::new(dock.keys, size.height)),
            notes: Rect::new(Point::new(left, top), size),
            from: view.from,
            span: view.span,
            row_height: row,
            middle: {
                let middle = if low < high {
                    view.middle.clamp(low, high)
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

    /// The middle of the row of `semitone`, from middle C.
    pub(super) fn y(&self, semitone: f32) -> f32 {
        self.notes.center_y() + (self.middle - semitone) * self.row_height
    }

    /// The semitone at `y`, not rounded to a row.
    pub(super) fn semitone(&self, y: f32) -> f32 {
        self.middle - (y - self.notes.center_y()) / self.row_height
    }

    /// The rows in view, from the lowest.
    pub(super) fn rows(&self) -> impl Iterator<Item = i32> + use<> {
        let bottom = self.semitone(self.notes.y + self.notes.height).round().max(LOWEST);
        let top = self.semitone(self.notes.y).round().min(HIGHEST);
        bottom as i32..=top as i32
    }

    /// The row of `semitone`, `width` wide from `x`, cut to the notes.
    pub(super) fn row(&self, semitone: f32, x: f32, width: f32) -> Option<Rect> {
        let height = self.row_height;
        let rect = Rect::new(Point::new(x, self.y(semitone) - height * 0.5), Size::new(width, height));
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
