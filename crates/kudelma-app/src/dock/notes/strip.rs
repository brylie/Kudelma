//! The strip of the whole loop, over the ruler, and Follow (note-editor.md,
//! What it shows): both are about which part of the loop is in view.

use super::layout::{self, Layout};
use super::{AFTER_THE_END, Phrase, SEMITONES, View};
use crate::{App, style};
use kudelma_style::DARK;
use kudelma_ui_core::{Point, Rect, Size};

/// Where the now line goes when Follow turns the page, as a share of the view.
const PAGED_TO: f32 = 0.25;

/// The strip: the loop from its start to its end, and the window on it.
#[derive(Debug, Clone, Copy)]
pub(super) struct Strip {
    /// Where it is.
    pub(super) rect: Rect,
    /// The end of the loop, in quarter notes.
    end: f32,
    /// The time at the left edge of the view.
    from: f32,
    /// The time in view.
    span: f32,
}

impl Strip {
    /// The strip of `phrase` in `layout`, while there is room for one.
    pub(super) fn new(phrase: &Phrase, layout: &Layout, view: &View) -> Option<Self> {
        (layout.strip.height > 0.0 && layout.strip.width > 0.0).then(|| Self {
            rect: layout.strip,
            end: phrase.end(),
            from: view.from,
            span: view.span,
        })
    }

    /// Where `time` is.
    fn x(&self, time: f32) -> f32 {
        self.rect.x + time / self.end * self.rect.width
    }

    /// The now line at `time`, while that is in the loop.
    pub(super) fn now(&self, time: f32) -> Option<Rect> {
        let last = self.rect.x + self.rect.width - style::RULE;
        let x = self.x(time).round().min(last);
        let size = Size::new(style::RULE, self.rect.height);
        (0.0..=self.end)
            .contains(&time)
            .then(|| Rect::new(Point::new(x, self.rect.y), size))
    }

    /// The time at `x`.
    pub(super) fn time(&self, x: f32) -> f32 {
        (x - self.rect.x) / self.rect.width * self.end
    }

    /// The window: what is in view of the loop. It is never too narrow to take
    /// hold of, and never past an end of the strip.
    pub(super) fn window(&self) -> Rect {
        let right = self.rect.x + self.rect.width;
        let least = style::DOCK.window.min(self.rect.width);
        let left = self.x(self.from).min(right - least);
        let end = self.x(self.from + self.span).min(right).max(left + least);
        Rect::new(Point::new(left, self.rect.y), Size::new(end - left, self.rect.height))
    }

    /// The time from the left edge of the view to a press at `x`: inside the
    /// window it keeps its place under the pointer, and outside its middle comes
    /// to the pointer.
    pub(super) fn grab(&self, x: f32) -> f32 {
        let window = self.window();
        if (window.x..=window.x + window.width).contains(&x) {
            self.time(x) - self.from
        } else {
            self.span * 0.5
        }
    }

    /// The bars of the notes that start in the loop, by their place in the
    /// phrase: the lowest note at the bottom, and the highest at the top.
    pub(super) fn notes(&self, phrase: &Phrase) -> Vec<(usize, Rect)> {
        let pitch = |at: &usize| phrase.notes()[*at].pitch * SEMITONES;
        let inside: Vec<usize> = (0..phrase.notes().len())
            .filter(|at| phrase.notes()[*at].start < self.end)
            .collect();
        let low = inside.iter().map(pitch).fold(f32::MAX, f32::min);
        let high = inside.iter().map(pitch).fold(f32::MIN, f32::max);
        let pad = DARK.canvas.map.view_edge * 2.0;
        let height = style::DOCK.strip_note;
        let room = self.rect.height - pad * 2.0;
        let right = self.rect.x + self.rect.width;
        let bar = |at: usize| {
            let note = &phrase.notes()[at];
            let share = if high > low {
                (high - pitch(&at)) / (high - low)
            } else {
                0.5
            };
            let x = self.x(note.start);
            let end = (self.x(note.start + note.length) - DARK.faces.notes.apart).max(x + height);
            let y = (self.rect.y + pad + share * (room - height)).round();
            Rect::new(Point::new(x, y), Size::new(end.min(right) - x, height))
        };
        inside.into_iter().map(|at| (at, bar(at))).collect()
    }
}

impl App {
    /// True while Follow has to turn the page: the phrase runs, and the now
    /// line is out of view.
    pub(super) fn page_is_due(&self) -> bool {
        let view = &self.session.dock.notes;
        let gone = |place: f32| !(view.from..view.from + view.span).contains(&place);
        view.follow && self.phrase().is_some() && self.phrase_runs() && gone(self.phrase_now().place)
    }

    /// Turns the page, while that is due.
    pub(super) fn turn_the_page(&mut self) {
        if self.page_is_due() {
            let place = self.phrase_now().place;
            let view = &mut self.session.dock.notes;
            view.from = (place - view.span * PAGED_TO).max(0.0);
        }
    }

    /// A drag of the strip's window: the view starts at `from`, as far as the
    /// window stays on the strip.
    pub(super) fn look_from(&mut self, phrase: &Phrase, from: f32) {
        let view = &mut self.session.dock.notes;
        let last = phrase.end() - view.span / (1.0 + AFTER_THE_END);
        view.from = from.min(last).max(0.0);
        view.follow = false;
    }

    /// The wheel: scrolls by `time` and `rows`. Going through time more than
    /// through the rows is looking elsewhere, so it turns Follow off.
    pub(super) fn scroll_notes(&mut self, phrase: &Phrase, time: f32, rows: f32) {
        let view = &mut self.session.dock.notes;
        if (time / view.span).abs() > (rows / view.rows).abs() {
            view.follow = false;
        }
        view.from = (view.from + time).clamp(0.0, layout::latest(phrase));
        let place = phrase.rows.place(view.middle) + rows;
        view.middle = phrase.rows.semitone(place.clamp(0.0, phrase.rows.last() as f32));
    }
}
