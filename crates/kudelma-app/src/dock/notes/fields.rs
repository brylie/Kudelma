//! The number fields of the note editor (note-editor.md, Number fields): the
//! loop's Length in the title bar, and the note, start, length, velocity,
//! and chance of the selected notes under the notes. A drag, the keys, and typing change them.

use super::edits::Below;
use super::layout::{HIGHEST, LOWEST};
use super::{Message, Phrase, SEMITONES, View, edits};
use crate::dock::{Message as DockMessage, TITLE_KEYS, dock_id, editor_id};
use crate::style;
use crate::{App, Message as AppMessage};
use kudelma_canvas::{DraftSubmit, TypedDraft};
use kudelma_core::Note;
use kudelma_ui::access::{Access, Role, Value};
use kudelma_ui::paint::Relief;
use kudelma_ui::{Align, Effects, Element, FieldEvent, Length, NumberBox, Padding, SlidePhase};
use kudelma_ui_core::{Key, UiId};
use std::collections::BTreeSet;
use std::time::Duration;

/// Hundredths of a sixteenth note in one quarter note: what a start is written
/// in.
const HUNDREDTHS: f32 = 400.0;

/// A 1/64 note is this share of a quarter note: the finest length written as a
/// fraction.
const SIXTY_FOURTHS: f32 = 16.0;

/// How fine a time from a field is, in parts of a quarter note, so a step along
/// the whole travel gives a round number.
const PARTS: f32 = 1e4;

/// One of the number fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Field {
    /// The loop's length, in bars.
    Loop,
    /// The pitch of the notes.
    Note,
    /// When they start.
    Start,
    /// How long they are.
    Length,
    /// How loud they are.
    Velocity,
    /// How often they play.
    Chance,
}

/// What a drag or a group of keys on a field changes, while it goes on.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Slide {
    /// The loop's length.
    Loop,
    /// The notes: as it found them, and as it left them last.
    Notes {
        /// As the first change found them.
        found: Vec<Note>,
        /// As the last change left them.
        left: Vec<Note>,
    },
}

/// What a field's element is built from.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Model {
    field: Field,
    /// The value in words, as the box shows it.
    text: String,
    /// The value, its least, its greatest, and one step.
    number: [f32; 4],
    /// What a big step is.
    page: f32,
    /// A tenth of a step moves it too, with Shift.
    fine: bool,
    /// The text typed in it, and whether that is a value.
    draft: Option<(String, bool)>,
}

impl Field {
    /// The fields of the selected notes, in their order.
    pub(crate) const OF_NOTES: [Self; 5] = [Self::Note, Self::Start, Self::Length, Self::Velocity, Self::Chance];

    /// Every field.
    const ALL: [Self; 6] = [
        Self::Loop,
        Self::Note,
        Self::Start,
        Self::Length,
        Self::Velocity,
        Self::Chance,
    ];

    /// Its key in the dock.
    fn key(self) -> &'static str {
        match self {
            Self::Loop => "loop-length",
            Self::Note => "note-pitch",
            Self::Start => "note-start",
            Self::Length => "note-length",
            Self::Velocity => "note-velocity",
            Self::Chance => "note-chance",
        }
    }

    /// Its part of the dock.
    pub(crate) fn id(self) -> UiId {
        dock_id().with(self.key())
    }

    /// The field at `id`.
    fn at(id: &UiId) -> Option<Self> {
        Self::ALL.into_iter().find(|field| field.id() == *id)
    }

    /// The word before it.
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Loop | Self::Length => "Length",
            Self::Note => "Note",
            Self::Start => "Start",
            Self::Velocity => "Velocity",
            Self::Chance => "Chance",
        }
    }

    /// Its name for a screen reader. Two fields show "Length".
    fn name(self) -> &'static str {
        match self {
            Self::Loop => "Length of the loop",
            Self::Length => "Length of the note",
            _ => self.label(),
        }
    }

    /// What it says of a text that is no value.
    fn wrong(self) -> &'static str {
        match self {
            Self::Loop => "Type a number of bars",
            Self::Note => "Type a note, as C4",
            Self::Start => "Type a bar, a beat and a sixteenth, as 2.1.3",
            Self::Length => "Type a note length, as 1/8, or a number of beats",
            Self::Velocity | Self::Chance => "Type a number from 0 to 100",
        }
    }

    /// The value for `phrase` and the note the keys are on. None with no note.
    fn value(self, phrase: &Phrase, view: &View) -> Option<f32> {
        if self == Self::Loop {
            return Some(phrase.bars as f32);
        }
        let note = phrase.notes().get(view.at?)?;
        Some(match self {
            Self::Note => note.pitch * SEMITONES,
            Self::Start => note.start,
            Self::Length => note.length,
            Self::Loop | Self::Velocity => note.velocity,
            Self::Chance => note.chance,
        })
    }

    /// The least and the greatest value of its travel. It is the longest loop,
    /// and for a note near its end or past it one bar more than the note has.
    fn range(self, phrase: &Phrase, view: &View) -> (f32, f32) {
        match self {
            Self::Loop => (1.0, phrase.most as f32),
            Self::Note => (LOWEST, HIGHEST),
            Self::Start | Self::Length => {
                // As the drag found it, so the travel stays while it goes on.
                let found = match &view.slide {
                    Some(Slide::Notes { found, .. }) => found,
                    _ => phrase.notes(),
                };
                let note = view.at.and_then(|at| found.get(at));
                let now = note.map_or(0.0, |note| if self == Self::Start { note.start } else { note.length });
                let most = (now + phrase.bar()).min(edits::LATEST.max(now));
                (0.0, most.max(phrase.most as f32 * phrase.bar()))
            }
            Self::Velocity | Self::Chance => (0.0, 1.0),
        }
    }

    /// One step, a big one, and whether Shift makes it finer.
    fn steps(self, phrase: &Phrase, view: &View) -> (f32, f32, bool) {
        match self {
            Self::Loop => (1.0, 4.0, false),
            Self::Note => (1.0, 12.0, false),
            Self::Start | Self::Length => {
                let step = view.snap.step(phrase.bar(), phrase.beat());
                (step.unwrap_or(edits::FREE_STEP), phrase.bar(), true)
            }
            Self::Velocity | Self::Chance => (0.01, 0.1, true),
        }
    }

    /// `value` as its box shows it.
    fn text(self, value: f32, phrase: &Phrase) -> String {
        match self {
            Self::Loop if value == 1.0 => "1 bar".to_string(),
            Self::Loop => format!("{value} bars"),
            Self::Note => kudelma_core::note_text(value / SEMITONES),
            Self::Start => start_text(value, phrase.bar(), phrase.beat()),
            Self::Length => length_text(value, phrase.beat()),
            Self::Velocity | Self::Chance => kudelma_core::percent_text(value),
        }
    }

    /// The value that `text` says, if it is one.
    fn read(self, text: &str, phrase: &Phrase) -> Option<f32> {
        let text = text.trim();
        let number = |text: &str| text.trim().replace(',', ".").parse::<f32>().ok();
        let value = match self {
            Self::Loop => {
                number(text.trim_end_matches("bars").trim_end_matches("bar")).filter(|bars| bars.fract() == 0.0)
            }
            Self::Note => kudelma_core::read_note_name(text),
            Self::Start => read_start(text, phrase.bar(), phrase.beat()),
            Self::Length => read_length(text, phrase.beat()),
            Self::Velocity | Self::Chance => number(text.trim_end_matches('%')).map(|percent| percent / 100.0),
        };
        let (least, most) = match self {
            Self::Loop => (1.0, phrase.most as f32),
            Self::Note => (LOWEST, HIGHEST),
            // As for a drag and the keys, which stop at no loop's end.
            Self::Start | Self::Length => (0.0, edits::LATEST),
            Self::Velocity | Self::Chance => (0.0, 1.0),
        };
        value.filter(|value| (least..=most).contains(value))
    }

    /// `notes` with this value for note `at`, and the `chosen` ones changed by
    /// as much.
    fn set(self, notes: &[Note], chosen: &BTreeSet<usize>, at: usize, value: f32) -> Vec<Note> {
        let now = notes[at];
        match self {
            Self::Loop => notes.to_vec(),
            Self::Note => edits::moved(notes, chosen, 0.0, value - now.pitch * SEMITONES),
            Self::Start => edits::moved(notes, chosen, value - now.start, 0.0),
            Self::Length => edits::resized(notes, chosen, value - now.length),
            Self::Velocity => edits::raised(notes, chosen, Below::Velocity, value - now.velocity),
            Self::Chance => edits::raised(notes, chosen, Below::Chance, value - now.chance),
        }
    }

    /// Whole steps where the value has them, and else a round number.
    fn rounded(self, value: f32) -> f32 {
        match self {
            Self::Loop | Self::Note => value.round(),
            Self::Start | Self::Length | Self::Velocity | Self::Chance => (value * PARTS).round() / PARTS,
        }
    }
}

/// A start as bar, beat, and sixteenth, from 1: "2.2.3". A fourth part is the
/// hundredths of a sixteenth after that, where there are some.
pub(super) fn start_text(start: f32, bar: f32, beat: f32) -> String {
    let whole = |quarters: f32| ((quarters * HUNDREDTHS).round() as u32).max(1);
    let (bar, beat) = (whole(bar), whole(beat));
    let start = (start * HUNDREDTHS).round() as u32;
    let (bars, rest) = (start / bar, start % bar);
    let (beats, rest) = (rest / beat, rest % beat);
    let (sixteenths, rest) = (rest / 100, rest % 100);
    let text = format!("{}.{}.{}", bars + 1, beats + 1, sixteenths + 1);
    if rest == 0 { text } else { format!("{text}.{rest:02}") }
}

/// The start that [`start_text`] writes so. The parts after the bar may be left
/// out.
pub(super) fn read_start(text: &str, bar: f32, beat: f32) -> Option<f32> {
    let parts: Option<Vec<u16>> = text.split('.').map(|part| part.trim().parse().ok()).collect();
    let parts = parts.filter(|parts| parts.len() <= 4)?;
    let from_one = |at: usize| parts.get(at).map_or(Some(0), |part| part.checked_sub(1)).map(f32::from);
    let in_bar = from_one(1)? * beat;
    let hundredths = parts.get(3).copied().unwrap_or(0);
    let in_beat = from_one(2)? * 0.25 + f32::from(hundredths) / HUNDREDTHS;
    // A beat the bar does not have is a mistake, not a later bar.
    let fits = in_bar < bar && in_beat < beat && hundredths < 100;
    fits.then_some(from_one(0)? * bar + in_bar + in_beat)
}

/// A length in beats, "1.5 beats". Under a beat it is a share of a whole note,
/// "1/8", where it is a number of 1/64 notes.
pub(super) fn length_text(length: f32, beat: f32) -> String {
    let parts = length * SIXTY_FOURTHS;
    if length < beat && parts >= 1.0 && (parts - parts.round()).abs() < 1e-3 {
        let (mut over, mut under) = (parts.round() as u32, 64_u32);
        while over.is_multiple_of(2) && under > 1 {
            (over, under) = (over / 2, under / 2);
        }
        return format!("{over}/{under}");
    }
    match (length / beat * 100.0).round() / 100.0 {
        1.0 => "1 beat".to_string(),
        beats => format!("{beats} beats"),
    }
}

/// The length that [`length_text`] writes so. A number alone is in beats.
pub(super) fn read_length(text: &str, beat: f32) -> Option<f32> {
    let number = |text: &str| text.trim().replace(',', ".").parse::<f32>().ok();
    let length = match text.split_once('/') {
        Some((over, under)) => number(over)? / number(under)? * 4.0,
        None => number(text.trim_end_matches("beats").trim_end_matches("beat"))? * beat,
    };
    (length.is_finite() && length >= edits::SHORTEST).then_some(length)
}

/// The box of a field, or the text typed in it, under the same UI ID.
pub(crate) fn element(model: &Model) -> Element {
    let field = model.field;
    let text = style::CONTROL_TEXT;
    let line = text.size * text.line_height;
    // As high as the lists in the title bar.
    let high = line + style::select().padding_y * 2.0;
    let well = |element: Element, above: f32| {
        element
            .padding(Padding::symmetric(above, style::SPACE_SMALL))
            .background(style::FIELD.fill)
            .relief(Relief::sunk(style::WELL_SHADE))
            .radius(style::FIELD.radius)
            .width(Length::Fixed(style::PANELS.value_field))
            .height(Length::Fixed(high))
            .key(field.key())
    };
    if let Some((typed, valid)) = &model.draft {
        let above = style::select().padding_y;
        let typed =
            Element::field(typed.clone(), text, style::CARET_MARGIN).placeholder(model.text.clone(), style::TEXT_DIM);
        let typed = well(typed, above)
            .takes_first([Key::Enter])
            .access(Access::new(Role::TextInput, field.name()));
        return if *valid {
            typed
        } else {
            typed.border(style::INVALID_BORDER, style::ERROR_TEXT)
        };
    }
    let [value, least, most, step] = model.number;
    let share = |part: f32| part / (most - least);
    let throw = if matches!(field, Field::Velocity | Field::Chance) {
        style::PANELS.value_throw
    } else {
        style::DOCK.pull / share(step)
    };
    let mut number = NumberBox::new(share(value - least), throw).whole(share(step));
    if model.fine {
        number = number.fine_key_step(share(step) / edits::FINER);
    }
    let number = number.page_step(share(model.page));
    let access = Access::new(Role::SpinButton, field.name())
        .description(model.text.clone())
        .value(Value::Number {
            value: f64::from(value),
            min: f64::from(least),
            max: f64::from(most),
            step: Some(f64::from(step)),
        });
    let element = well(
        Element::number_box(number, model.text.clone(), text).align_x(Align::Start),
        0.0,
    )
    .access(access);
    if field == Field::Loop {
        // In the title bar those two go along it. Up and Down change the value.
        element.takes_first(TITLE_KEYS)
    } else {
        element.takes_first([Key::Enter])
    }
}

/// The row under the notes: the fields of the selected notes, each after its
/// word. With several notes `selected` it says so, since it shows one of them
/// and changes them all.
pub(crate) fn row(models: &[Model], selected: usize) -> Element {
    let mut parts = Vec::new();
    for model in models {
        parts.push(Element::text(model.field.label(), style::CONTROL_TEXT).colour(style::TEXT_DIM));
        parts.push(element(model));
    }
    let words = match selected {
        _ if parts.is_empty() => Some("No note is selected".to_string()),
        0 | 1 => None,
        many => Some(format!("{many} notes selected")),
    };
    parts.extend(words.map(|words| Element::text(words, style::CONTROL_TEXT).colour(style::TEXT_DIM)));
    Element::row(parts)
        .spacing(style::SPACE_ROW)
        .align_y(Align::Center)
        .padding(Padding::symmetric(0.0, style::SPACE_ROW))
        .height(Length::Fixed(style::DOCK.fields))
        .width(Length::FILL)
}

/// Sends `message` to the note editor.
fn to_notes(message: Message) -> AppMessage {
    AppMessage::Dock(DockMessage::Notes(message))
}

impl App {
    /// What `field` is built from. None while it has no value.
    pub(crate) fn field_model(&self, field: Field) -> Option<Model> {
        let phrase = self.phrase()?;
        let view = &self.session.dock.notes;
        let value = field.value(&phrase, view)?;
        let (least, most) = field.range(&phrase, view);
        let (step, page, fine) = field.steps(&phrase, view);
        let draft = view.draft.as_ref().filter(|(of, _)| *of == field);
        Some(Model {
            field,
            text: field.text(value, &phrase),
            number: [value, least, most, step],
            page,
            fine,
            draft: draft.map(|(_, draft)| (draft.text.clone(), draft.error().is_none())),
        })
    }

    /// The fields that are there now, under the notes.
    pub(crate) fn note_fields(&self) -> Vec<Model> {
        let models = Field::OF_NOTES.into_iter().filter(|_| self.fields_show());
        models.filter_map(|field| self.field_model(field)).collect()
    }

    /// True while the dock is high enough for the row of fields as well as for
    /// a few rows of notes. In a lower one the keys still set every value.
    pub(crate) fn fields_show(&self) -> bool {
        let dock = style::DOCK;
        self.dock_height()
            .is_some_and(|height| height >= dock.min_height + dock.fields)
    }

    /// The stops of the fields under the notes.
    pub(crate) fn note_field_stops(&self) -> Vec<UiId> {
        self.note_fields().iter().map(|model| model.field.id()).collect()
    }

    /// What a drag, a key, or a screen reader's step on a field means.
    pub(crate) fn dock_slid(&self, id: &UiId, position: f32, phase: SlidePhase) -> Option<AppMessage> {
        let field = Field::at(id).filter(|_| self.dock_open())?;
        match phase {
            SlidePhase::Start => None,
            SlidePhase::Move => Some(to_notes(Message::Slide(field, position))),
            SlidePhase::End => Some(to_notes(Message::SlideDone)),
        }
    }

    /// A field that asks to be typed in.
    pub(crate) fn dock_typing(&self, id: &UiId, start: Option<&str>) -> Option<AppMessage> {
        let field = Field::at(id).filter(|_| self.dock_open())?;
        Some(to_notes(Message::Open(field, start.map(str::to_string))))
    }

    /// What an edit or an Enter in a field means.
    pub(crate) fn dock_field(&self, id: &UiId, event: &FieldEvent) -> Option<AppMessage> {
        let field = Field::at(id).filter(|_| self.dock_open())?;
        match event {
            FieldEvent::Edited(text) => Some(to_notes(Message::Type(field, text.clone()))),
            FieldEvent::Committed(_) => Some(to_notes(Message::Enter)),
            _ => None,
        }
    }

    /// Moves `field` to `position` of its travel, from 0 to 1. The changes until
    /// the drag or the group of keys ends are one undo step.
    pub(super) fn slide_field(&mut self, phrase: &Phrase, field: Field, position: f32) {
        let (least, most) = field.range(phrase, &self.session.dock.notes);
        let value = field.rounded(least + position * (most - least));
        let view = &mut self.session.dock.notes;
        if field == Field::Loop {
            let first = view.slide.take() != Some(Slide::Loop);
            self.put_bars(phrase, value as u32, first);
            self.session.dock.notes.slide = Some(Slide::Loop);
            return;
        }
        let Some(at) = view.at else { return };
        // An undo under way leaves other notes: then this is a new change.
        let (found, first) = match view.slide.take() {
            Some(Slide::Notes { found, left }) if left == phrase.notes() => (found, false),
            _ => (phrase.notes().to_vec(), true),
        };
        let chosen = view.selected.clone();
        let next = field.set(&found, &chosen, at, value);
        self.put_notes(phrase, next, first, chosen);
        self.show_note();
        let left = self.phrase().map_or_else(Vec::new, |phrase| phrase.notes().to_vec());
        self.session.dock.notes.slide = Some(Slide::Notes { found, left });
    }

    /// Ends the undo step of [`Self::slide_field`], if one is open.
    pub(crate) fn end_slide(&mut self) {
        match self.session.dock.notes.slide.take() {
            Some(Slide::Loop) => self.end_gesture(),
            Some(Slide::Notes { .. }) => self.grid_release(true, Duration::ZERO),
            None => {}
        }
    }

    /// Opens `field` for typing: with the character `start`, or holding its
    /// value, all of it selected.
    pub(super) fn open_field(&mut self, field: Field, start: Option<String>) {
        let Some(shown) = self.field_model(field).map(|model| model.text) else {
            return;
        };
        self.end_slide();
        let holds = start.is_none();
        let before = self.session.dock.notes.draft.take().filter(|(of, _)| *of == field);
        let typed = start.map(|start| before.map_or_else(String::new, |(_, draft)| draft.text) + &start);
        self.type_field(field, typed.unwrap_or(shown));
        if holds {
            self.effect(Effects::focus_and_select_all(field.id()));
        }
    }

    /// Keeps `text` as what is typed in `field`.
    pub(super) fn type_field(&mut self, field: Field, text: String) {
        let Some(phrase) = self.phrase() else { return };
        let draft = TypedDraft::new(text, |text| {
            let value = field.read(text, &phrase);
            value.map(|_| ()).ok_or_else(|| field.wrong().to_string())
        });
        self.session.dock.notes.draft = Some((field, draft));
    }

    /// Enter in a field: sets what is typed, as one undo step. A text that is no
    /// value stays, to be corrected.
    pub(crate) fn submit_field(&mut self) {
        let (Some(phrase), Some((field, draft))) = (self.phrase(), self.session.dock.notes.draft.clone()) else {
            return;
        };
        let shown = self.field_model(field).map(|model| model.text);
        match draft.submit(shown.as_deref()) {
            DraftSubmit::Blocked => return,
            DraftSubmit::Unchanged => {}
            DraftSubmit::Commit => {
                if let Some(value) = field.read(&draft.text, &phrase) {
                    self.set_number_field(&phrase, field, value);
                }
            }
        }
        self.session.dock.notes.draft = None;
    }

    /// Sets `field` to `value`, as an undo step of its own.
    fn set_number_field(&mut self, phrase: &Phrase, field: Field, value: f32) {
        self.end_slide();
        if field == Field::Loop {
            self.put_bars(phrase, value as u32, true);
            self.end_gesture();
            return;
        }
        let view = &self.session.dock.notes;
        let Some(at) = view.at else { return };
        let next = field.set(phrase.notes(), &view.selected, at, value);
        let heard = super::newly_heard(phrase.notes(), &next, at);
        self.edit_notes(phrase, next);
        self.hear(phrase, heard);
        self.show_note();
    }

    /// The field that holds typed text.
    pub(crate) fn field_draft(&self) -> Option<UiId> {
        let draft = self.session.dock.notes.draft.as_ref();
        draft.map(|(field, _)| field.id())
    }

    /// The focus went to `focus`: a field that it left takes what was typed, or
    /// says why it cannot and keeps its value, as every value field does.
    pub(crate) fn fields_focus_moved(&mut self, focus: Option<&UiId>) {
        let Some(id) = self.field_draft() else { return };
        if focus == Some(&id) || self.focus_went_into_an_overlay() {
            return;
        }
        self.submit_field();
        if let Some((field, _)) = self.session.dock.notes.draft.take() {
            self.alerts
                .warn(format!("{} was not changed. {}", field.name(), field.wrong()));
        }
    }

    /// Sets what is typed in a field before another edit of the notes, or says
    /// why it cannot: the focus may be on its way out of the field still.
    pub(in crate::dock) fn settle_draft(&mut self) {
        self.fields_focus_moved(None);
    }

    /// Drops what is typed for notes that are gone, and says so. The focus goes
    /// from their fields, which are gone too, to the notes.
    pub(super) fn leave_note_fields(&mut self) {
        let typed = self
            .session
            .dock
            .notes
            .draft
            .take_if(|(field, _)| *field != Field::Loop);
        if let Some((field, _)) = typed {
            let name = field.name();
            self.alerts
                .warn(format!("{name} was not changed. Its note is not there any more."));
        }
        let focus = self.focus.as_ref();
        if focus.is_some_and(|focus| Field::OF_NOTES.iter().any(|field| field.id() == *focus)) {
            self.effect(Effects::focus(editor_id()));
        }
    }

    /// Commits what is typed in a field before a save, or says why it cannot.
    pub(crate) fn commit_field_draft(&mut self) -> Result<(), crate::drafts::Refused> {
        self.submit_field();
        match &self.session.dock.notes.draft {
            None => Ok(()),
            Some((field, _)) => Err(crate::drafts::Refused {
                field: Some(field.id()),
                label: field.name().to_string(),
                reason: field.wrong().to_string(),
            }),
        }
    }
}
