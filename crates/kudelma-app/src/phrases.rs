//! The phrases of a module as the player handles them: which one is edited, the
//! presses on their letters, and add, remove, copy and paste
//! (phrase-sequencer.md, The tile; panel-widgets.md, Letters).

use crate::clipboard::{COULD_NOT_READ, Done};
use crate::clipboard_write::Then;
use crate::faces::phrase;
use crate::menus::MenuItem;
use crate::{App, Message as AppMessage};
use kudelma_canvas::{LetterPart, LettersValue, phrase_letter};
use kudelma_core::{ModuleId, Node, PhraseDraw, PhrasePress, PhraseState, SlotData, WidgetKind};
use kudelma_patch::{Inline, PatchData};
use kudelma_ui::{ClipboardText, Effects};
use kudelma_ui_core::UiId;
use ron::value::RawValue;

/// What the menu of a letter says, and the undo steps after them.
const EDIT: &str = "Edit phrase";
const COPY: &str = "Copy phrase";
const PASTE: &str = "Paste phrase";
const REMOVE: &str = "Remove phrase";
/// Why the only phrase cannot be removed.
const THE_ONLY_ONE: &str = "It is the only phrase";
/// What a paste says when the clipboard holds no phrase.
const NO_PHRASE: &str = "There is no phrase on the clipboard";

/// What the menu of a phrase asks of the app. Each names the module and the
/// phrase, from 0.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Message {
    /// Open the editor on it, and mark nothing.
    Edit(u32, usize),
    /// Copy its notes and its length to the clipboard.
    Copy(u32, usize),
    /// Replace it with the phrase on the clipboard.
    Paste(u32, usize),
    /// The clipboard's answer to a paste.
    Pasted {
        /// The module and the phrase it was asked for.
        at: (u32, usize),
        /// The engine's generation then: another patch may be open now.
        generation: u64,
        /// What the clipboard holds.
        text: ClipboardText,
    },
    /// Take it out.
    Remove(u32, usize),
}

/// A phrase on the clipboard: its notes as a patch writes them, and its length.
#[derive(serde::Deserialize)]
#[serde(rename = "Phrase")]
struct Copied {
    bars: u32,
    notes: Box<RawValue>,
}

/// The phrase `notes`, `bars` bars long, as text.
fn text_of(bars: u32, notes: SlotData) -> Option<String> {
    let notes = ron::to_string(&PatchData::Inline(Inline::new(notes, true))).ok()?;
    let notes = notes.trim_end().replace('\n', "\n    ");
    Some(format!("Phrase(\n    bars: {bars},\n    notes: {notes},\n)\n"))
}

/// The phrase that `text` is: its length and its notes.
fn phrase_in(text: &str) -> Option<(u32, SlotData)> {
    let copied: Copied = ron::from_str(text).ok()?;
    match PatchData::from_text(copied.notes.get_ron().trim()) {
        PatchData::Inline(inline) => match inline.value() {
            notes @ SlotData::Notes(_) => Some((copied.bars, notes)),
            _ => None,
        },
        _ => None,
    }
}

/// `count` as "1 bar" or "2 bars".
fn bars_words(count: u32) -> String {
    format!("{count} bar{}", if count == 1 { "" } else { "s" })
}

/// What the letter of phrase `at` says: "B, 4 bars, next, being edited".
fn letter_words(draw: &PhraseDraw, node: &Node, at: usize, shown: &LettersValue) -> String {
    let mut words = vec![phrase_letter(at).to_string()];
    words.extend(phrase::bars(draw, node, at).map(bars_words));
    let several = phrase::count(draw, node) > 1;
    let says = [
        (shown.plays == at, "playing"),
        (shown.next == Some(at), "next"),
        (several && shown.edited == at, "being edited"),
    ];
    words.extend(
        says.iter()
            .filter(|(true_now, _)| *true_now)
            .map(|(_, word)| (*word).to_string()),
    );
    words.join(", ")
}

impl App {
    /// The module of `tile` and what its phrases are, if it has some.
    fn phrases_of(&self, tile: u32) -> Option<(ModuleId, &Node, PhraseDraw)> {
        let module = ModuleId(crate::surface::part_tile(&self.session.hierarchy, tile));
        let node = self.session.controller.graph().node(module)?;
        Some((module, node, phrase::draw_of(node.descriptor.face()?.1)?))
    }

    /// The phrase of `module` that is edited, from 0. An undo can take the last
    /// ones away, and then it is the last that is left.
    pub(crate) fn edited_phrase(&self, module: u32) -> usize {
        let edited = self.session.dock.edited.get(&module).copied().unwrap_or(0);
        (self.phrases_of(module)).map_or(0, |(_, node, draw)| edited.min(phrase::count(&draw, node) - 1))
    }

    /// Edits phrase `at` of `module` from now on: its Length is on the tile, and
    /// its notes are in the editor. Only a hand does this.
    pub(crate) fn edit_phrase(&mut self, module: u32, at: usize) {
        // A value that is being typed is for the phrase it was typed on.
        if self.session.dock.shown == Some(module) {
            self.settle_draft();
        }
        let before = self.edited_phrase(module);
        self.session.dock.edited.insert(module, at);
        if self.edited_phrase(module) != before && self.session.dock.shown == Some(module) {
            self.end_slide();
            self.fit_notes();
        }
        self.refresh_values();
    }

    /// Shows the Length of the edited phrase of each module, in the one place that
    /// they share.
    pub(crate) fn show_edited_lengths(&mut self) {
        let nodes = self.session.controller.graph().nodes();
        let mut hidden = Vec::new();
        for (id, node) in nodes.filter(|(_, node)| node.descriptor.phrases().is_some()) {
            let edited = self.edited_phrase(id.0);
            let tile = crate::surface::drawn_tile(&self.session.hierarchy, id.0);
            let widgets = node.descriptor.panel.widgets.iter().enumerate();
            hidden.extend(widgets.filter_map(|(widget, w)| {
                let phrase = node.descriptor.phrase_of_length(w.bind())?;
                w.is_control().then_some((tile, widget, phrase != edited))
            }));
        }
        for (tile, widget, hide) in hidden {
            self.session.scene.set_widget_hidden(tile, widget, hide);
        }
    }

    /// Fills every Letters widget with what it shows now. A value that did not
    /// change is left, so the canvas uploads nothing new.
    pub(crate) fn fill_letters(&mut self) {
        let mut shown = Vec::new();
        for (id, node) in self.session.controller.graph().nodes() {
            let widgets = &node.descriptor.panel.widgets;
            let Some(widget) = widgets.iter().position(|w| w.kind == WidgetKind::Letters) else {
                continue;
            };
            let Some((face, spec)) = node.descriptor.face() else {
                continue;
            };
            let Some(draw) = phrase::draw_of(spec) else { continue };
            // What the face shows, which steps with reduced motion.
            let step = self.session.read_out_steps.phrase.get(&(id.0, face));
            let state: PhraseState = step
                .and_then(phrase::PhraseStep::shown)
                .unwrap_or_else(|| phrase::state_now(&self.session.controller, id));
            let count = phrase::count(&draw, node);
            let mut value = LettersValue {
                plays: usize::from(state.phrase).min(count - 1),
                next: (state.next)
                    .map(|next| usize::from(next.phrase))
                    .filter(|at| *at < count),
                edited: self.edited_phrase(id.0),
                words: state.next.map_or_else(String::new, phrase::next_words),
                says: Vec::new(),
            };
            value.says = (0..count).map(|at| letter_words(&draw, node, at, &value)).collect();
            shown.push((crate::surface::drawn_tile(&self.session.hierarchy, id.0), widget, value));
        }
        for (tile, widget, letters) in shown {
            let now = self.session.values.get(tile, widget);
            if now.and_then(|value| value.letters.as_ref()) == Some(&letters) {
                continue;
            }
            let next = kudelma_canvas::WidgetValue {
                letters: Some(letters),
                ..now.cloned().unwrap_or_default()
            };
            self.session.values.set(tile, widget, next);
        }
    }

    /// What the letters in the editor's title bar say, one for each phrase of the
    /// tile it shows: "Phrase A, plays", "Phrase B, being edited". None for a tile
    /// with one phrase.
    pub(crate) fn letters_in_the_dock(&self) -> Vec<String> {
        let shown = self.session.dock.shown.and_then(|module| self.phrases_of(module));
        let Some((ModuleId(module), node, draw)) = shown else {
            return Vec::new();
        };
        let count = Some(phrase::count(&draw, node)).filter(|count| *count > 1);
        let (plays, edited) = (self.playing_letter(), self.edited_phrase(module));
        (0..count.unwrap_or(0))
            .map(|at| {
                let plays = if at == plays { ", plays" } else { "" };
                let edited = if at == edited { ", being edited" } else { "" };
                format!("Phrase {}{plays}{edited}", phrase_letter(at))
            })
            .collect()
    }

    /// The phrase that plays, or played last, on the tile in the editor.
    pub(crate) fn playing_letter(&self) -> usize {
        let shown = self.session.dock.shown;
        shown.map_or(0, |module| {
            usize::from(phrase::state_now(&self.session.controller, ModuleId(module)).phrase)
        })
    }

    /// True while the green letter in the editor's title bar can move. The tile may be
    /// out of view, so its own picture does not ask for the frames.
    pub(crate) fn the_letters_can_turn(&self) -> bool {
        self.dock_open() && !self.letters_in_the_dock().is_empty() && self.module_runs()
    }

    /// A press on a button of the letters of `tile`.
    pub(crate) fn press_letter(&mut self, tile: u32, part: LetterPart) {
        let Some((module, ..)) = self.phrases_of(tile) else {
            return;
        };
        match part {
            LetterPart::Previous => self.press_by_hand(module, PhrasePress::Previous),
            LetterPart::Next => self.press_by_hand(module, PhrasePress::Next),
            LetterPart::Phrase(at) => {
                self.press_by_hand(module, PhrasePress::Phrase(at));
                self.edit_phrase(module.0, at);
            }
            LetterPart::Add => self.add_phrase(module),
        }
    }

    /// Sends `press` to `module` and lets go, as a button does. The mark it makes
    /// is said once.
    fn press_by_hand(&mut self, module: ModuleId, press: PhrasePress) {
        let Some((_, node, draw)) = self.phrases_of(module.0) else {
            return;
        };
        let Some((_, by_hand)) = phrase::turns(node) else {
            return;
        };
        // With one phrase, and on the letter that plays, a press marks nothing.
        let plays = usize::from(phrase::state_now(&self.session.controller, module).phrase);
        let nothing = matches!(press, PhrasePress::Removed(_)) || press == PhrasePress::Phrase(plays);
        if phrase::count(&draw, node) > 1 && !nothing {
            for ((id, _), step) in &mut self.session.read_out_steps.phrase {
                step.asked |= *id == module.0;
            }
        }
        self.set_param(module.0, by_hand, press.value(draw.phrases.len()));
        self.set_param(module.0, by_hand, 0.0);
    }

    /// Gives `module` these clips and these parameters, as part of an undo step.
    /// False when the engine took none of it, which is said.
    fn put_phrases(&mut self, module: ModuleId, clips: Vec<(usize, SlotData)>, params: &[(usize, f32)]) -> bool {
        let changes = clips
            .iter()
            .flat_map(|(slot, data)| self.data_changes(module, *slot, data));
        let changes = changes.collect();
        if let Err(error) = self.session.controller.set_data_all(changes) {
            self.alerts.warn(error.to_string());
            return false;
        }
        for (slot, _) in clips {
            self.set_raw_entry(module, slot, None);
        }
        for &(index, value) in params {
            self.set_param(module.0, index, value);
        }
        true
    }

    /// Adds a phrase after the last one, as a copy of the one that is edited, and
    /// edits it. It is one undo step, and marks nothing.
    fn add_phrase(&mut self, module: ModuleId) {
        let edited = self.edited_phrase(module.0);
        let Some((_, node, draw)) = self.phrases_of(module.0) else {
            return;
        };
        let last = phrase::count(&draw, node);
        let found = || {
            let count = phrase::turns(node)?.0;
            let notes = SlotData::Notes(phrase::clip(&draw, node, edited)?);
            let length = (
                phrase::length_index(&draw, node, last)?,
                phrase::bars(&draw, node, edited)? as f32,
            );
            Some((phrase::slot(&draw, node, last)?, notes, length, count))
        };
        let Some((slot, notes, length, count)) = found() else {
            return;
        };
        self.close_slider_gesture();
        self.session.step_name = Some("add phrase".to_string());
        let mut made = false;
        self.edit(|app| made = app.put_phrases(module, vec![(slot, notes)], &[length, (count, (last + 1) as f32)]));
        if made {
            self.edit_phrase(module.0, last);
            self.alerts.announce(format!("Added phrase {}", phrase_letter(last)));
        }
    }

    /// Takes phrase `at` out, and moves those after it up, as one undo step. The
    /// module hears of it first, so what plays goes on.
    fn remove_phrase(&mut self, tile: u32, at: usize) {
        let Some((module, node, draw)) = self.phrases_of(tile) else {
            return;
        };
        let count = phrase::count(&draw, node);
        let Some((counted, _)) = phrase::turns(node) else {
            return;
        };
        if count < 2 || at >= count {
            return;
        }
        let (mut clips, mut params) = (Vec::new(), Vec::new());
        for to in at..count {
            let (Some(slot), Some(length)) = (phrase::slot(&draw, node, to), phrase::length_index(&draw, node, to))
            else {
                return;
            };
            // The last one is empty again, so no patch keeps notes nobody sees.
            let from = (to + 1 < count).then_some(to + 1);
            clips.push((
                slot,
                match from {
                    Some(from) => phrase::clip(&draw, node, from).map_or(SlotData::Empty, SlotData::Notes),
                    None => SlotData::Empty,
                },
            ));
            let bars = from
                .and_then(|from| phrase::bars(&draw, node, from))
                .map(|bars| bars as f32);
            params.push((length, bars.unwrap_or(node.descriptor.params[length].default)));
        }
        params.push((counted, (count - 1) as f32));
        self.close_slider_gesture();
        self.session.step_name = Some("remove phrase".to_string());
        let mut made = false;
        self.edit(|app| {
            app.press_by_hand(module, PhrasePress::Removed(at));
            made = app.put_phrases(module, clips, &params);
        });
        if made {
            self.edit_phrase(module.0, at.min(count - 2));
            if self.session.dock.shown == Some(module.0) {
                self.fit_notes();
            }
            self.alerts.announce(format!("Removed phrase {}", phrase_letter(at)));
        }
    }

    /// Copies the notes and the length of phrase `at` to the clipboard.
    fn copy_phrase(&mut self, tile: u32, at: usize) {
        let copied = self.phrases_of(tile).and_then(|(_, node, draw)| {
            let notes = SlotData::Notes(phrase::clip(&draw, node, at)?);
            text_of(phrase::bars(&draw, node, at)?, notes)
        });
        let Some(text) = copied else { return };
        let said = Done {
            text: "Copied phrase".to_string(),
            warning: false,
            spoken: true,
        };
        self.begin_write(Then::Say(said), None);
        let reply = self.write_reply();
        self.effect(Effects::clipboard_write(text, reply));
    }

    /// The clipboard's answer to a paste: its phrase takes the place of phrase
    /// `at`, as one undo step.
    fn paste_phrase(&mut self, (tile, at): (u32, usize), generation: u64, text: &ClipboardText) {
        if *text == ClipboardText::Refused {
            self.alerts.warn(COULD_NOT_READ.to_string());
            return;
        }
        if generation != self.generation || self.session.edits.gesture_open() {
            return;
        }
        let Some((module, node, draw)) = self.phrases_of(tile) else {
            return;
        };
        let places = phrase::slot(&draw, node, at).zip(phrase::length_index(&draw, node, at));
        let (true, Some((slot, length))) = (at < phrase::count(&draw, node), places) else {
            return;
        };
        let pasted = match text {
            ClipboardText::Text(text) => phrase_in(text),
            _ => None,
        };
        let Some((bars, notes)) = pasted else {
            self.alerts.warn(NO_PHRASE.to_string());
            return;
        };
        let bars = node.descriptor.params[length].clamp(bars as f32);
        self.close_slider_gesture();
        self.session.step_name = Some("paste phrase".to_string());
        let mut made = false;
        self.edit(|app| made = app.put_phrases(module, vec![(slot, notes)], &[(length, bars)]));
        if made {
            if self.session.dock.shown == Some(module.0) && self.edited_phrase(module.0) == at {
                self.fit_notes();
            }
            self.alerts.announce("Pasted phrase");
        }
    }

    /// What the menu of a phrase asks for.
    pub(crate) fn phrase_message(&mut self, message: Message) {
        self.overlays.close_tile_menu();
        match message {
            Message::Edit(tile, at) => {
                if let Some(ModuleId(module)) = self.phrases_of(tile).map(|(module, ..)| module) {
                    self.edit_phrase(module, at);
                    self.open_dock(module);
                }
            }
            Message::Copy(tile, at) => self.copy_phrase(tile, at),
            Message::Paste(tile, at) => {
                let generation = self.generation;
                self.effect(Effects::clipboard_read(move |text| {
                    AppMessage::Dock(crate::dock::Message::Phrase(Message::Pasted {
                        at: (tile, at),
                        generation,
                        text,
                    }))
                }));
            }
            Message::Pasted { at, generation, text } => self.paste_phrase(at, generation, &text),
            Message::Remove(tile, at) => self.remove_phrase(tile, at),
        }
    }

    /// The menu items of a phrase, for the menu of `widget` on `tile`: on a letter,
    /// which `cell` names, those of its phrase, and on the picture, copy and paste
    /// of the phrase that is edited. Nothing for another widget.
    pub(crate) fn phrase_menu_items(&self, tile: u32, widget: usize, cell: Option<(usize, usize)>) -> Vec<MenuItem> {
        let Some((module, node, draw)) = self.phrases_of(tile) else {
            return Vec::new();
        };
        let kind = node.descriptor.panel.widgets.get(widget).map(|w| w.kind);
        let (at, letter) = match (kind, cell) {
            (Some(WidgetKind::Letters), Some((_, at))) => (at, true),
            (Some(WidgetKind::Face { .. }), _) => (self.edited_phrase(module.0), false),
            _ => return Vec::new(),
        };
        let count = phrase::count(&draw, node);
        if at >= count {
            return Vec::new();
        }
        let id: UiId = crate::menus::tile_id(tile).with("phrase");
        let name = |what: &str| match count {
            1 => what.to_string(),
            _ => format!("{what} {}", phrase_letter(at)),
        };
        let item = |key: &'static str, what: &str, message: Message| MenuItem {
            id: id.clone().with(key),
            label: name(what),
            description: None,
            key: None,
            checked: None,
            parted: false,
            message: Some(AppMessage::Dock(crate::dock::Message::Phrase(message))),
        };
        let mut items = Vec::new();
        if letter {
            items.push(item("edit", EDIT, Message::Edit(tile, at)));
        }
        items.push(item("copy", COPY, Message::Copy(tile, at)));
        items.push(item("paste", PASTE, Message::Paste(tile, at)));
        if letter {
            let mut remove = item("remove", REMOVE, Message::Remove(tile, at));
            if count == 1 {
                remove.message = None;
                remove.description = Some(THE_ONLY_ONE.to_string());
            }
            items.push(remove);
        }
        items
    }
}

#[cfg(test)]
mod tests;
