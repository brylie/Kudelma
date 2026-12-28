//! Copy, cut, paste, and repeat of notes (note-editor.md, With the keyboard).
//!
//! The clipboard holds the notes as a patch writes them, so they go from tile
//! to tile, from window to window, and through a text file.

use super::{FULL, Message, Phrase, edits, words};
use crate::clipboard::{COULD_NOT_READ, Done};
use crate::clipboard_write::Then;
use crate::dock::Message as DockMessage;
use crate::edits::ArrowEvent;
use crate::{App, Message as AppMessage};
use kudelma_core::{ModuleId, Note, Notes, SlotData};
use kudelma_patch::{Inline, PatchData};
use kudelma_ui::{ClipboardText, Effects};
use std::collections::BTreeSet;
use std::sync::Arc;

/// What a paste says when the clipboard holds no notes.
pub(super) const NO_NOTES: &str = "There are no notes on the clipboard";

/// What a paste or a repeat says when the copies would start past the latest
/// place a note can have.
pub(super) const NO_ROOM: &str = "There is no room after the selected notes";

/// `notes` as a patch writes them, each on its own line.
fn text_of(notes: Vec<Note>) -> Option<String> {
    let clip = SlotData::Notes(Arc::new(Notes::new(notes).0));
    let text = ron::to_string(&PatchData::Inline(Inline::new(clip, true))).ok()?;
    let lines = text.lines().map(|line| match line.trim_start() {
        note if note.starts_with("Note(") => format!("    {note}\n"),
        other => format!("{other}\n"),
    });
    Some(lines.collect())
}

/// The notes that `text` holds.
fn notes_in(text: &str) -> Option<Arc<Notes>> {
    let PatchData::Inline(inline) = PatchData::from_text(text) else {
        return None;
    };
    match inline.value() {
        SlotData::Notes(notes) if !notes.notes().is_empty() => Some(notes),
        _ => None,
    }
}

impl App {
    /// The selected notes of `phrase`, in time.
    fn chosen_notes(&self, phrase: &Phrase) -> Vec<Note> {
        let selected = &self.session.dock.notes.selected;
        let order = edits::in_time(phrase.notes()).into_iter();
        order
            .filter(|at| selected.contains(at))
            .map(|at| phrase.notes()[at])
            .collect()
    }

    /// Copies the selected notes to the clipboard, or cuts them. They go once
    /// the clipboard took them (clipboard.md).
    pub(super) fn copy_notes(&mut self, phrase: &Phrase, cut: bool) {
        let chosen = self.chosen_notes(phrase);
        let count = chosen.len();
        let Some(text) = text_of(chosen).filter(|_| count > 0) else {
            return;
        };
        self.arrow_event(ArrowEvent::End);
        let then = if cut {
            Then::CutNotes {
                module: phrase.module,
                phrase: phrase.at,
                notes: self.session.dock.notes.selected.clone(),
                of: phrase.notes.clone(),
            }
        } else {
            Then::Say(Done {
                text: words::done(count, "copied"),
                warning: false,
                spoken: true,
            })
        };
        self.begin_write(then, None);
        let reply = self.write_reply();
        self.effect(Effects::clipboard_write(text, reply));
    }

    /// The clipboard took the notes `cut` of a module's phrase, `from`: they go, as one undo
    /// step. False when its notes are not `of` any more, which `cut` counts in.
    pub(crate) fn cut_notes(&mut self, from: (ModuleId, usize), cut: &BTreeSet<usize>, of: &Notes) -> bool {
        let free = !self.session.edits.gesture_open();
        let same = |phrase: &Phrase| (phrase.module, phrase.at) == from && phrase.notes() == of.notes();
        let Some(phrase) = self.phrase().filter(|phrase| free && same(phrase)) else {
            return false;
        };
        self.take_notes_out(&phrase, cut, "cut");
        true
    }

    /// Asks the clipboard for its text, to paste its notes in `phrase`.
    pub(super) fn ask_for_notes(&mut self, phrase: &Phrase) {
        let (module, generation) = (phrase.module, self.generation);
        self.effect(Effects::clipboard_read(move |text| {
            AppMessage::Dock(DockMessage::Notes(Message::Pasted {
                module,
                generation,
                text,
            }))
        }));
    }

    /// The clipboard's answer to [`App::ask_for_notes`]. One for a tile that is
    /// no longer shown does nothing.
    pub(super) fn paste_notes(&mut self, phrase: &Phrase, asked: (ModuleId, u64), text: &ClipboardText) {
        if *text == ClipboardText::Refused {
            self.alerts.warn(COULD_NOT_READ.to_string());
            return;
        }
        if asked != (phrase.module, self.generation) || self.session.edits.gesture_open() {
            return;
        }
        let notes = match text {
            ClipboardText::Text(text) => notes_in(text),
            _ => None,
        };
        match notes {
            Some(notes) => self.put_copies(phrase, notes.notes(), "pasted"),
            None => self.alerts.warn(NO_NOTES.to_string()),
        }
    }

    /// Repeats the selected notes after themselves.
    pub(super) fn repeat_notes(&mut self, phrase: &Phrase) {
        let chosen = self.chosen_notes(phrase);
        if !chosen.is_empty() {
            self.put_copies(phrase, &chosen, "repeated");
        }
    }

    /// Adds `copies` after the selected notes, as one undo step, and selects
    /// them.
    fn put_copies(&mut self, phrase: &Phrase, copies: &[Note], what: &str) {
        self.arrow_event(ArrowEvent::End);
        let chosen = self.chosen_notes(phrase);
        let ends = chosen.iter().map(|note| note.start + note.length);
        let end = ends.max_by(f32::total_cmp);
        let step = self.session.dock.notes.snap.step(phrase.bar(), phrase.beat());
        let Some(copies) = edits::copied_after(copies, end, step) else {
            self.alerts.announce(NO_ROOM);
            return;
        };
        let mut notes = phrase.notes().to_vec();
        let first = notes.len();
        notes.extend(copies);
        if notes.len() > Notes::MAX_NOTES {
            self.alerts.announce(FULL);
            return;
        }
        let select: BTreeSet<usize> = (first..notes.len()).collect();
        let at = edits::in_time(&notes).into_iter().find(|at| *at >= first);
        self.edit_notes(phrase, notes);
        let view = &mut self.session.dock.notes;
        view.held = false;
        view.at = at;
        self.alerts.announce(words::done(select.len(), what));
        self.session.dock.notes.selected = select;
        self.show_note();
    }
}
