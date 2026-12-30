//! The note editor (note-editor.md): the notes of a Note Cycle, drawn and
//! changed in the dock.
//!
//! What it shows of the phrase is in [`View`], in the session. The notes come
//! from the graph, or from an edit the engine does not have yet, so a drag
//! draws at once. An edit is a whole new list of notes: [`edits`] makes it, and
//! the step grid's send path carries it (`grid_edits.rs`).

use super::Editor;
use crate::App;
use crate::alerts::CanvasHint;
use crate::edits::{ArrowEvent, GridCell};
use crate::faces::phrase;
use fields::Field;
use kudelma_canvas::TypedDraft;
use kudelma_core::{ModuleId, Note, Notes, PhraseState, SlotData, TimeSignature};
use kudelma_ui::paint::TextPainter;
use kudelma_ui::{CustomEvent, CustomNodes, Moment, Out, Used};
use kudelma_ui_core::{Cursor, IdKey, Rect};
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

mod copies;
mod draw;
mod edits;
pub(crate) mod fields;
mod keys;
mod layout;
mod pointer;
mod rows;
mod strip;
mod words;

pub(crate) use edits::{Below, Nudge};
pub(crate) use layout::Snap;
use rows::Rows;

/// Semitones in one unit of pitch, 0.1 per octave.
const SEMITONES: f32 = 120.0;

/// The most bars the editor shows when it opens. More are a scroll away.
const BARS_AT_FIRST: f32 = 8.0;

/// The room after the end of the loop when the editor opens, as a share of what
/// it shows, so the end line is in view.
const AFTER_THE_END: f32 = 0.04;

/// What a phrase that is full says.
const FULL: &str = "A phrase has at most 1,024 notes.";

/// What the editor shows of its module, and which notes are chosen.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct View {
    /// The time at the left edge, in quarter notes.
    from: f32,
    /// The time from the left edge to the right one, in quarter notes.
    span: f32,
    /// The pitch in the middle, in semitones from middle C.
    middle: f32,
    /// How many rows the phrase needs in view. The rows are lower where that
    /// many do not fit, and grow again with the dock.
    rows: f32,
    /// The step that edits go by.
    pub(super) snap: Snap,
    /// A note sounds as it is drawn or moved.
    pub(super) hear: bool,
    /// The view goes with the now line.
    pub(super) follow: bool,
    /// Only the rows of the scale show.
    pub(super) only_scale: bool,
    /// Pitches whose rows stay while a drag or the keys move notes, in
    /// semitones: a row that went away under the pointer would move the rest.
    kept: Vec<f32>,
    /// The notes that the places in this view are of. When the phrase has
    /// others, [`View::follow`] finds the places again.
    known: Option<Arc<Notes>>,
    /// Which phrase of its module this is a view of, from 0, and how many there
    /// were. An undo can put another phrase in its place, and the view then starts
    /// again on that.
    of: (usize, usize),
    /// The selected notes, by their place in the phrase.
    pub(super) selected: BTreeSet<usize>,
    /// The note the keys are on.
    at: Option<usize>,
    /// The two above as the last drag found them, for when it is given up.
    before: (BTreeSet<usize>, Option<usize>),
    /// True while the arrow keys move the selected notes.
    pub(crate) held: bool,
    /// The keys are on the bars, and not on the notes.
    pub(super) below: bool,
    /// What the bars show.
    pub(super) shows: Below,
    /// The number field that is typed in, and the text.
    draft: Option<(Field, TypedDraft)>,
    /// What a number field changes now.
    slide: Option<fields::Slide>,
}

impl Default for View {
    fn default() -> Self {
        Self {
            from: 0.0,
            span: 8.0,
            middle: 0.0,
            rows: 1.0,
            snap: Snap::default(),
            hear: true,
            follow: true,
            only_scale: false,
            kept: Vec::new(),
            known: None,
            of: (0, 1),
            selected: BTreeSet::new(),
            at: None,
            before: (BTreeSet::new(), None),
            held: false,
            below: false,
            shows: Below::default(),
            draft: None,
            slide: None,
        }
    }
}

impl View {
    /// Lets go of the notes the keys hold.
    pub(super) fn let_go(&mut self) {
        self.held = false;
        self.below = false;
        self.draft = None;
        self.kept.clear();
    }

    /// Learn mode or Pick begins: the keys let go of the notes, and an open field closes
    /// with no change, as a knob's does.
    pub(crate) fn let_go_for_a_mode(&mut self) {
        self.held = false;
        self.draft = None;
    }

    /// Shows `by` times as much time, and keeps the time `around` at its place.
    fn zoom(&mut self, phrase: &Phrase, around: f32, by: f32) {
        let span = (self.span * by).clamp(phrase.beat(), layout::latest(phrase).max(phrase.bar()));
        let share = (around - self.from) / self.span;
        self.from = (around - share * span).clamp(0.0, layout::latest(phrase));
        self.span = span;
        self.follow = false;
    }

    /// Keeps the selection, and the note the keys are on, on the same notes when
    /// the phrase goes from `was` to `now`. Where one of them is gone it clears
    /// both, so a key never changes a note that was not chosen, and returns
    /// false.
    fn follow(&mut self, was: &[Note], now: &[Note]) -> bool {
        // An undo of a change to the selected notes leaves each at its place.
        // This is for notes that are nowhere as they were.
        let stays = |(at, (was, now)): (usize, (&Note, &Note))| {
            was == now || self.selected.contains(&at) || (was.pitch, was.start) == (now.pitch, now.start)
        };
        let stay = was.len() == now.len() && was.iter().zip(now).enumerate().all(stays);
        // A note that did not change keeps its place from another one like it.
        let taken = |to: usize| was.len() == now.len() && was.get(to) == now.get(to);
        let mut places = BTreeMap::new();
        for at in self.selected.iter().copied().chain(self.at) {
            if places.contains_key(&at) {
                continue;
            }
            // Its own place is first, and no two go to one place.
            let to = std::iter::once(at).chain(0..now.len()).find(|to| {
                let same = now.get(*to).is_some_and(|note| was.get(at) == Some(note));
                same && (*to == at || !taken(*to)) && !places.values().any(|place| place == to)
            });
            let Some(to) = to else {
                if stay {
                    return true;
                }
                self.selected.clear();
                self.at = None;
                self.held = false;
                // The arrows go through the notes then, and set no velocity.
                self.below = false;
                return false;
            };
            places.insert(at, to);
        }
        self.selected = self.selected.iter().map(|at| places[at]).collect();
        self.at = self.at.map(|at| places[&at]);
        true
    }
}

/// What the note editor asks of the app.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Message {
    /// Snap to the step at this place in its list.
    Snap(usize),
    /// Turn Hear on or off.
    Hear,
    /// Turn Follow on or off.
    Follow,
    /// The now line is out of view, and Follow is on.
    Page,
    /// The drag of the strip's window: the view starts at this time.
    Look(f32),
    /// The drag of the loop's end makes it this many bars. The first of a drag
    /// opens its undo step.
    Bars {
        /// The new length.
        bars: u32,
        /// The first of its drag.
        first: bool,
    },
    /// That drag is over.
    BarsDone,
    /// The keys go to the bars, or back to the notes.
    Below(bool),
    /// The bars show this.
    Shows(Below),
    /// Only the scale's rows, or every row.
    OnlyScale(bool),
    /// A number field goes to this place on its travel.
    Slide(Field, f32),
    /// The drag of a number field, or its group of keys, is over.
    SlideDone,
    /// A number field opens for typing, with this character or its value.
    Open(Field, Option<String>),
    /// This is typed in a number field.
    Type(Field, String),
    /// Enter in a number field.
    Enter,
    /// Escape in a number field: what is typed goes.
    Forget,
    /// These notes are the selected ones, and the keys are on `at`.
    Select {
        /// The selected notes.
        notes: BTreeSet<usize>,
        /// The note the keys are on.
        at: Option<usize>,
        /// Whether Hear plays the note `at`: the player pressed it, or came to it.
        hear: bool,
    },
    /// The box that Shift and a drag draws has these notes selected now. The
    /// view stays where it is under it.
    Boxed {
        /// The selected notes.
        notes: BTreeSet<usize>,
        /// The phrase that they count in. A cut may have changed it since.
        of: Vec<Note>,
    },
    /// A drag makes the phrase these notes. The first of a drag opens its undo
    /// step.
    Put {
        /// The phrase's notes.
        notes: Vec<Note>,
        /// True for the first edit of a drag.
        first: bool,
        /// The notes that are selected after it.
        select: BTreeSet<usize>,
    },
    /// A press draws this note, as the first edit of its drag.
    Draw(Note),
    /// The drag is over, and its notes stay.
    Release,
    /// The drag is given up, and the notes go back.
    Cancel,
    /// A key moves the notes it holds, or makes them longer or shorter.
    Nudge(Nudge),
    /// The key that moved them came up.
    KeyUp,
    /// Take hold of the selected notes, or let go.
    Hold(bool),
    /// Add a note after the one the keys are on, and take hold of it.
    Add,
    /// Remove the selected notes.
    Remove,
    /// Copy the selected notes to the clipboard, or cut them when true.
    Copy(bool),
    /// Paste the notes of the clipboard.
    Paste,
    /// The clipboard's answer to a paste.
    Pasted {
        /// The module that was shown when it was asked.
        module: ModuleId,
        /// The engine's generation then: another patch may be open now.
        generation: u64,
        /// What the clipboard holds.
        text: kudelma_ui::ClipboardText,
    },
    /// Repeat the selected notes after themselves.
    Repeat,
    /// Start or stop the transport.
    Play,
    /// Move the view by this much time and this many semitones.
    Scroll(f32, f32),
    /// Show more or less time around a place, by this factor.
    Zoom(f32, f32),
    /// A key shows less time, or more, around the note the keys are on. With no
    /// note, around the middle of the view.
    KeyZoom {
        /// Less time.
        closer: bool,
    },
    /// A press or a drag that would change the notes in learn mode or Pick, where it
    /// changes nothing and says why.
    Kept,
}

impl Message {
    /// True for what changes the phrase, or begins to: it takes hold of notes or
    /// types in a field. What ends or gives back a drag is not one, so a drag
    /// that one of them cuts off still ends its undo step.
    pub(crate) fn edits(&self) -> bool {
        matches!(
            self,
            Self::Bars { first: true, .. }
                | Self::Slide(..)
                | Self::Open(..)
                | Self::Type(..)
                | Self::Enter
                | Self::Put { .. }
                | Self::Draw(_)
                | Self::Nudge(_)
                | Self::Hold(true)
                | Self::Add
                | Self::Remove
                | Self::Copy(true)
                | Self::Paste
                | Self::Pasted { .. }
                | Self::Repeat
                | Self::Kept
        )
    }
}

/// The phrase the editor shows, as it is now.
#[derive(Debug, Clone, PartialEq)]
struct Phrase {
    module: ModuleId,
    /// Which one of the module's phrases it is, from 0.
    at: usize,
    /// How many phrases the module has.
    count: usize,
    /// The data slot that holds its notes.
    slot: usize,
    /// The parameter that is its length.
    length: usize,
    notes: Arc<Notes>,
    /// Its length in bars.
    bars: u32,
    /// The most bars it can have.
    most: u32,
    /// The time signature its bars have.
    signature: TimeSignature,
    /// The rows it is drawn on.
    rows: Rc<Rows>,
}

impl Phrase {
    /// A bar, in quarter notes.
    fn bar(&self) -> f32 {
        self.signature.quarters_per_bar() as f32
    }

    /// A beat, in quarter notes.
    fn beat(&self) -> f32 {
        self.signature.beat_length() as f32
    }

    /// The end of the loop, in quarter notes.
    fn end(&self) -> f32 {
        self.bars as f32 * self.bar()
    }

    /// Its notes.
    fn notes(&self) -> &[Note] {
        self.notes.notes()
    }
}

/// The note editor: its one gesture in flight. What it shows is in [`View`].
#[derive(Debug, Default)]
pub(crate) struct NoteEditor {
    pointer: pointer::Pointer,
    /// When a frame found the now line out of view. A frame sends nothing, so
    /// the page turns at this deadline.
    page: Option<Instant>,
}

impl Editor for NoteEditor {
    fn title(&self, app: &App) -> String {
        let shown = app.session.dock.shown;
        let name = app.note_tiles().into_iter().find(|(id, _)| Some(*id) == shown);
        name.map_or_else(String::new, |(_, name)| format!("Notes of {name}"))
    }

    fn extent(&self, app: &App) -> f32 {
        let dock = crate::style::DOCK;
        let rows = app.phrase().map_or(0, |phrase| phrase.rows.last() + 1);
        dock.strip + dock.ruler + dock.below + rows as f32 * dock.row
    }

    fn event(&mut self, app: &App, event: &CustomEvent, moment: &Moment, out: &mut Out<'_, crate::Message>) -> Used {
        match event {
            CustomEvent::Key(key) if self.pointer.dragging() => self.pointer.key(key, out),
            CustomEvent::Key(key) => {
                self.pointer.forget_click();
                keys::key(app, key, out)
            }
            // A page that turned in a drag would take the place from under it.
            CustomEvent::Frame => {
                let due = !self.pointer.dragging() && app.page_is_due();
                self.page = due.then_some(moment.now);
                Used::No
            }
            CustomEvent::Deadline => {
                if self.page.take().is_some() && !self.pointer.dragging() {
                    send(out, Message::Page);
                }
                Used::Yes
            }
            CustomEvent::Entered { back } => {
                // From after it, Tab comes to the bars first.
                send(out, Message::Below(*back));
                Used::Yes
            }
            CustomEvent::Pointer(_) | CustomEvent::CaptureLost | CustomEvent::PointerLeft => {
                self.pointer.event(app, event, moment, out)
            }
            _ => Used::No,
        }
    }

    fn paint(&self, app: &App, bounds: Rect, painter: &mut dyn TextPainter) {
        draw::paint(app, bounds, self.pointer.over(), self.pointer.boxed(), painter);
    }

    fn cursor(&self, app: &App, moment: &Moment) -> Cursor {
        self.pointer.cursor(app, moment)
    }

    fn access(&self, app: &App, bounds: Rect, nodes: &mut CustomNodes) {
        words::nodes(app, bounds, nodes);
    }

    fn access_version(&self, app: &App) -> u64 {
        words::version(app)
    }

    fn focused(&self, app: &App) -> Option<Vec<IdKey>> {
        let view = &app.session.dock.notes;
        let below = view.below;
        view.at
            .map(|at| if below { words::bar_path(at) } else { words::path(at) })
    }

    fn focus(&mut self, app: &App, rest: &[IdKey], out: &mut Out<'_, crate::Message>) -> bool {
        go_to(app, rest, false, out)
    }

    fn click(&mut self, app: &App, rest: &[IdKey], out: &mut Out<'_, crate::Message>) -> bool {
        go_to(app, rest, true, out)
    }

    fn next_deadline(&self) -> Option<Instant> {
        self.page
    }

    fn moves(&self, app: &App) -> bool {
        app.phrase().is_some() && app.module_runs()
    }
}

/// Puts the keys on the note, or the velocity bar, at `rest`. A `click` on a note
/// plays it, where Hear is on. False when there is none.
fn go_to(app: &App, rest: &[IdKey], click: bool, out: &mut Out<'_, crate::Message>) -> bool {
    let count = app.phrase().map_or(0, |phrase| phrase.notes().len());
    let of = |below: bool| (0..count).map(move |note| (note, below));
    let path = |(note, below): &(usize, bool)| {
        if *below {
            words::bar_path(*note)
        } else {
            words::path(*note)
        }
    };
    let Some((note, below)) = of(false).chain(of(true)).find(|part| path(part) == rest) else {
        return false;
    };
    send(out, Message::Below(below));
    send(
        out,
        Message::Select {
            notes: BTreeSet::from([note]),
            at: Some(note),
            // As a press of the pointer does.
            hear: click && !below,
        },
    );
    true
}

/// Sends a message of the note editor's.
fn send(out: &mut Out<'_, crate::Message>, message: Message) {
    out.send(crate::Message::Dock(super::Message::Notes(message)));
}

impl App {
    /// Every module that plays drawn notes, with its name, in the order of the
    /// patch.
    pub(super) fn note_tiles(&self) -> Vec<(u32, String)> {
        let graph = self.session.controller.graph();
        let names = crate::modulation::Names::new(graph, &self.session.hierarchy);
        let ids = graph.nodes().map(|(id, _)| id);
        ids.filter(|id| self.note_slot(id.0).is_some())
            .map(|id| (id.0, names.module(id)))
            .collect()
    }

    /// The slot of `module` that holds the notes that are edited: of its one
    /// phrase, or of the edited one.
    pub(crate) fn note_slot(&self, module: u32) -> Option<usize> {
        let node = self.session.controller.graph().node(ModuleId(module))?;
        let draw = phrase::draw_of(node.descriptor.face()?.1)?;
        phrase::slot(&draw, node, self.edited_phrase(module))
    }

    /// The phrase the dock shows, with an edit the engine does not have yet.
    fn phrase(&self) -> Option<Phrase> {
        let module = ModuleId(self.session.dock.shown?);
        let controller = &self.session.controller;
        let node = controller.graph().node(module)?;
        let draw = phrase::draw_of(node.descriptor.face()?.1)?;
        let at = self.edited_phrase(module.0);
        let slot = phrase::slot(&draw, node, at)?;
        let length = phrase::length_index(&draw, node, at)?;
        let newest = self.session.grid.newest_notes(module, slot);
        let notes = newest.or_else(|| phrase::clip(&draw, node, at))?;
        Some(Phrase {
            module,
            at,
            count: phrase::count(&draw, node),
            slot,
            length,
            rows: Rc::new(self.note_rows(notes.notes())),
            notes,
            bars: phrase::bars(&draw, node, at)?,
            most: node.descriptor.params[length].max as u32,
            signature: crate::scene::played_signature(controller),
        })
    }

    /// The rows for `notes`: the patch's tuning, or its scale's notes alone.
    fn note_rows(&self, notes: &[Note]) -> Rows {
        let view = &self.session.dock.notes;
        let (tuning, scale) = crate::chord_lists::patch_scale(&self.session.controller);
        let rows = Rows::new(&tuning, scale);
        if !view.only_scale {
            return rows;
        }
        if !view.kept.is_empty() {
            // The rows stay as they are until the move ends, also for a note that
            // comes near another row, or it would not go back to its pitch.
            return rows.only(scale, view.kept.iter().copied());
        }
        rows.only(scale, notes.iter().map(|note| note.pitch * SEMITONES))
    }

    /// Where the phrase shown is, and which of its notes sound. While another one
    /// of the module plays, it is nowhere.
    fn phrase_now(&self) -> PhraseState {
        self.session
            .dock
            .shown
            .and_then(|module| {
                let state = phrase::state_now(&self.session.controller, ModuleId(module));
                (usize::from(state.phrase) == self.edited_phrase(module)).then_some(state)
            })
            .unwrap_or_default()
    }

    /// True while the phrase shown is the one that plays.
    fn phrase_shows_its_place(&self) -> bool {
        self.session.dock.shown.is_some_and(|module| {
            let state = phrase::state_now(&self.session.controller, ModuleId(module));
            usize::from(state.phrase) == self.edited_phrase(module)
        })
    }

    /// True while the phrase shown goes on.
    fn phrase_runs(&self) -> bool {
        self.phrase_shows_its_place() && self.module_runs()
    }

    /// True while the module shown goes on, in any of its phrases.
    pub(crate) fn module_runs(&self) -> bool {
        let controller = &self.session.controller;
        let moving = || {
            let id = ModuleId(self.session.dock.shown?);
            let descriptor = controller.graph().node(id)?.descriptor;
            let draw = phrase::draw_of(descriptor.face()?.1)?;
            controller.display(
                id,
                descriptor.displays.iter().position(|spec| spec.name == draw.moving)?,
            )
        };
        moving().is_some_and(|moving| moving > 0.0)
    }

    /// Shows the phrase from its start, with its notes in the middle: all of
    /// it, or its first bars. What the title bar sets stays as it is.
    pub(crate) fn fit_notes(&mut self) {
        let View {
            snap,
            hear,
            follow,
            shows,
            only_scale,
            ..
        } = self.session.dock.notes;
        let view = View {
            snap,
            hear,
            follow,
            shows,
            only_scale,
            known: self.phrase().map(|phrase| phrase.notes),
            of: self.phrase().map_or((0, 1), |phrase| (phrase.at, phrase.count)),
            ..View::default()
        };
        self.session.dock.notes = view;
        self.fit_rows(true);
        let Some(phrase) = self.phrase() else { return };
        self.session.dock.notes.span = phrase.end().min(BARS_AT_FIRST * phrase.bar()) * (1.0 + AFTER_THE_END);
    }

    /// Makes the rows as high as lets the notes of the phrase fit. Puts those in
    /// the middle where all of them do, and with `centred` always.
    fn fit_rows(&mut self, centred: bool) {
        let Some(phrase) = self.phrase().filter(|phrase| !phrase.notes().is_empty()) else {
            return;
        };
        let places = || {
            phrase
                .notes()
                .iter()
                .map(|note| phrase.rows.place(note.pitch * SEMITONES))
        };
        let (low, high) = (places().fold(f32::MAX, f32::min), places().fold(f32::MIN, f32::max));
        let height = self.notes_height();
        let view = &mut self.session.dock.notes;
        // A row more at each end, so no note is at the edge.
        view.rows = high - low + 3.0;
        if centred || view.rows * layout::row_height(view, height) <= height {
            view.middle = phrase.rows.semitone((low + high) * 0.5);
        }
    }

    /// Puts the keys on the first note, while they are on none.
    pub(super) fn first_note(&mut self) {
        let Some(phrase) = self.phrase() else { return };
        let view = &mut self.session.dock.notes;
        if view.at.is_none()
            && let Some(first) = edits::in_time(phrase.notes()).first()
        {
            view.at = Some(*first);
            view.selected = BTreeSet::from([*first]);
            let follow = view.follow;
            self.show_note();
            // The player went nowhere yet.
            self.session.dock.notes.follow = follow;
        }
    }

    /// After an update: the places the editor holds go with their notes, however
    /// the phrase changed: by an undo, a drag given up, or from outside.
    pub(crate) fn follow_the_notes(&mut self) {
        // A result, such as a refusal, keeps the line until the keys go on.
        let hinted = self.alerts.canvas_hint.is_some() || self.alerts.says_held_note();
        if !(self.notes_have_focus() && self.session.dock.notes.held) {
            self.alerts.set_held_note(String::new());
        }
        let Some(phrase) = self.phrase() else { return };
        let view = &mut self.session.dock.notes;
        let (at, count) = std::mem::replace(&mut view.of, (phrase.at, phrase.count));
        let same = view.known.as_ref().is_none_or(|known| *known == phrase.notes);
        if at != phrase.at || count != phrase.count && !same {
            view.kept.clear();
            self.leave_note_fields();
            self.fit_notes();
            if hinted && self.notes_have_focus() {
                self.hint_at_the_pane();
            }
            return;
        }
        let view = &mut self.session.dock.notes;
        let was = view.known.replace(phrase.notes.clone());
        if was.as_ref().is_some_and(|was| was.notes() != phrase.notes()) {
            view.kept.clear();
        }
        let all = was.is_none_or(|was| Arc::ptr_eq(&was, &phrase.notes) || view.follow(was.notes(), phrase.notes()));
        if !all {
            self.leave_note_fields();
        }
        if hinted && self.notes_have_focus() {
            self.hint_at_the_pane();
        }
    }

    /// Says what a key did. While the keys hold a note the line says that, and a
    /// screen reader hears `words`.
    fn say_in_notes(&mut self, words: String) {
        if self.notes_hint() == CanvasHint::HeldNote {
            self.alerts.announce_as(self.alerts.held_note().to_string(), words);
        } else {
            self.alerts.announce(words);
        }
    }

    /// Carries out a message of the note editor's.
    pub(super) fn notes_message(&mut self, message: Message) {
        // What ends an undo step does so also when the tile is gone.
        match message {
            Message::BarsDone => return self.end_gesture(),
            Message::SlideDone => return self.end_slide(),
            Message::Forget => {
                self.session.dock.notes.draft = None;
                return;
            }
            // The field's own, and what changes no note and no selection.
            Message::Open(..)
            | Message::Type(..)
            | Message::Enter
            | Message::Slide(..)
            | Message::Snap(_)
            | Message::Hear
            | Message::Play
            | Message::KeyUp
            | Message::Scroll(..)
            | Message::Zoom(..)
            | Message::KeyZoom { .. }
            | Message::Follow
            | Message::Page
            | Message::Look(_)
            | Message::Kept
            | Message::OnlyScale(_)
            | Message::Shows(_) => {}
            // A value that is being typed is for the notes as they are now, so
            // it is set before anything else.
            _ => self.settle_draft(),
        }
        let Some(phrase) = self.phrase() else { return };
        match message {
            Message::Snap(at) => {
                if let Some(snap) = Snap::ALL.get(at) {
                    self.session.dock.notes.snap = *snap;
                    self.keep_editor(|editor| editor.snap = snap.label().into());
                }
            }
            Message::Hear => {
                let hear = &mut self.session.dock.notes.hear;
                *hear = !*hear;
            }
            Message::Follow => {
                let follow = &mut self.session.dock.notes.follow;
                *follow = !*follow;
                self.turn_the_page();
            }
            Message::Page => self.turn_the_page(),
            Message::Look(from) => self.look_from(&phrase, from),
            Message::Select { notes, at, hear } => {
                let view = &mut self.session.dock.notes;
                view.selected = notes;
                view.kept.clear();
                view.held &= view.at == at;
                view.at = at;
                self.arrow_event(ArrowEvent::End);
                self.show_note();
                self.hint_at_the_pane();
                let pressed = at.filter(|_| hear).and_then(|at| phrase.notes().get(at));
                self.hear(&phrase, pressed.copied());
            }
            Message::Boxed { notes, of } => {
                let notes = edits::still_there(&of, phrase.notes(), &notes);
                self.arrow_event(ArrowEvent::End);
                let view = &mut self.session.dock.notes;
                view.held = false;
                let in_time = || edits::in_time(phrase.notes()).into_iter();
                view.at = (view.at.filter(|at| notes.contains(at))).or_else(|| in_time().find(|at| notes.contains(at)));
                view.selected = notes;
            }
            Message::Put { notes, first, select } => {
                if first {
                    self.keep_rows(&phrase);
                }
                self.put_notes(&phrase, notes, first, select);
            }
            Message::Draw(note) => {
                self.keep_rows(&phrase);
                let mut notes = phrase.notes().to_vec();
                notes.push(note);
                let select = BTreeSet::from([notes.len() - 1]);
                self.put_notes(&phrase, notes, true, select);
            }
            Message::Bars { bars, first } => self.put_bars(&phrase, bars, first),
            Message::BarsDone | Message::SlideDone | Message::Forget | Message::Kept => {}
            Message::Below(below) => {
                let below = below && self.bars_show();
                let view = &mut self.session.dock.notes;
                view.held &= !below;
                view.below = below;
                self.hint_at_the_pane();
            }
            Message::OnlyScale(only) => {
                self.session.dock.notes.only_scale = only;
                self.fit_rows(false);
                self.show_note();
            }
            Message::Shows(shows) => self.session.dock.notes.shows = shows,
            Message::Slide(field, position) => self.slide_field(&phrase, field, position),
            Message::Open(field, start) => self.open_field(field, start),
            Message::Type(field, text) => self.type_field(field, text),
            Message::Enter => self.submit_field(),
            Message::Release => {
                self.session.dock.notes.kept.clear();
                self.grid_release(true, Duration::ZERO);
            }
            Message::Cancel => {
                self.grid_cancel();
                let known = self.phrase().map(|phrase| phrase.notes);
                let view = &mut self.session.dock.notes;
                (view.selected, view.at) = std::mem::take(&mut view.before);
                view.known = known;
                view.kept.clear();
            }
            Message::Nudge(nudge) => self.nudge_notes(&phrase, nudge),
            Message::KeyUp => self.arrow_event(ArrowEvent::Released(self.clock.now())),
            Message::Hold(held) => {
                self.arrow_event(ArrowEvent::End);
                self.session.dock.notes.held = held;
                self.session.dock.notes.kept.clear();
                self.say_in_notes(if held { words::HELD } else { words::LET_GO }.to_string());
            }
            Message::Add => self.add_note(&phrase),
            Message::Remove => {
                let chosen = self.session.dock.notes.selected.clone();
                self.take_notes_out(&phrase, &chosen, "removed");
            }
            Message::Copy(cut) => self.copy_notes(&phrase, cut),
            Message::Paste => self.ask_for_notes(&phrase),
            Message::Pasted {
                module,
                generation,
                text,
            } => self.paste_notes(&phrase, (module, generation), &text),
            Message::Repeat => self.repeat_notes(&phrase),
            Message::Play => self.toggle_run(),
            Message::Scroll(time, rows) => self.scroll_notes(&phrase, time, rows),
            Message::Zoom(around, by) => self.session.dock.notes.zoom(&phrase, around, by),
            Message::KeyZoom { closer } => {
                // It is in view then, so the zoom goes around what the player sees.
                self.show_note();
                let view = &mut self.session.dock.notes;
                let note = view.at.and_then(|at| phrase.notes().get(at));
                let around = note.map_or(view.from + view.span * 0.5, |note| note.start);
                let by = if closer { pointer::ZOOM.recip() } else { pointer::ZOOM };
                view.zoom(&phrase, around, by);
            }
        }
    }

    /// The edit of a drag: `notes` are what the phrase has now.
    fn put_notes(&mut self, phrase: &Phrase, notes: Vec<Note>, first: bool, select: BTreeSet<usize>) {
        if notes.len() > Notes::MAX_NOTES {
            self.alerts.announce(FULL);
            return;
        }
        if first {
            self.press_slot(Self::note_cell(phrase), false, Some((phrase.module, phrase.slot)));
        }
        // The keys stay on their note while it is one of them.
        let at = self.session.dock.notes.at.filter(|at| select.contains(at));
        let at = at.or(select.first().copied());
        let heard = at.and_then(|at| newly_heard(phrase.notes(), &notes, at));
        let view = &mut self.session.dock.notes;
        if first {
            view.before = (std::mem::take(&mut view.selected), view.at);
        }
        view.held = false;
        view.at = at;
        view.selected = select;
        self.send_notes(phrase, notes, true);
        self.hear(phrase, heard);
    }

    /// Plays `note` at once, while Hear is on. With the engine's queue full it
    /// stays silent, as it is only for the moment.
    fn hear(&mut self, phrase: &Phrase, note: Option<Note>) {
        if let Some(note) = note.filter(|_| self.session.dock.notes.hear) {
            let _ = self.session.controller.hear(phrase.module, note);
        }
    }

    /// Makes the loop `bars` long, as far as the module can.
    fn put_bars(&mut self, phrase: &Phrase, bars: u32, first: bool) {
        let index = phrase.length;
        let Some(node) = self.session.controller.graph().node(phrase.module) else {
            return;
        };
        let value = node.descriptor.params[index].clamp(bars as f32);
        if first {
            self.close_slider_gesture();
            self.session.edits.start_gesture();
            self.begin_edit();
        }
        self.set_param(phrase.module.0, index, value);
    }

    /// The step grid's name for the notes of `phrase`, for its undo step.
    fn note_cell(phrase: &Phrase) -> GridCell {
        GridCell {
            tile: phrase.module.0,
            widget: 0,
            lane: phrase.at,
            step: 0,
        }
    }

    /// Makes `notes` the notes of `phrase`, in the undo step that is open.
    fn send_notes(&mut self, phrase: &Phrase, notes: Vec<Note>, moving: bool) {
        let (notes, _) = Notes::new(notes);
        let notes = Arc::new(notes);
        // The editor's own edits set the places themselves.
        self.session.dock.notes.known = Some(notes.clone());
        self.put_unsent(phrase.module, phrase.slot, SlotData::Notes(notes), moving);
    }

    /// An edit that is an undo step of its own.
    fn edit_notes(&mut self, phrase: &Phrase, notes: Vec<Note>) {
        self.session.dock.notes.kept.clear();
        self.press_slot(Self::note_cell(phrase), false, Some((phrase.module, phrase.slot)));
        self.send_notes(phrase, notes, false);
        self.grid_release(true, Duration::ZERO);
    }

    /// Moves the notes the keys hold. Repeats of a held key are one undo step.
    fn nudge_notes(&mut self, phrase: &Phrase, nudge: Nudge) {
        let view = &self.session.dock.notes;
        let step = view.snap.step(phrase.bar(), phrase.beat());
        let next = edits::nudged(phrase.notes(), &view.selected, nudge, step, &phrase.rows);
        if next == phrase.notes() {
            return;
        }
        let heard = view.at.and_then(|at| newly_heard(phrase.notes(), &next, at));
        if matches!(nudge, Nudge::Rows(_)) && self.session.dock.notes.kept.is_empty() {
            self.keep_rows(phrase);
        }
        self.arrow_event(ArrowEvent::Step(self.clock.now()));
        self.send_notes(phrase, next, false);
        self.hear(phrase, heard);
        self.show_note();
        self.say_note(nudge);
    }

    /// Keeps the rows that the notes of `phrase` are on, until the move ends.
    fn keep_rows(&mut self, phrase: &Phrase) {
        self.session.dock.notes.kept = phrase.notes().iter().map(|note| note.pitch * SEMITONES).collect();
    }

    /// Says where the note the keys hold is now.
    fn say_note(&mut self, nudge: Nudge) {
        let Some(phrase) = self.phrase() else { return };
        if let Some(note) = (self.session.dock.notes.at).and_then(|at| phrase.notes().get(at)) {
            let said = match nudge {
                Nudge::Length { .. } => words::length(note.length, phrase.beat()),
                Nudge::Share { of, .. } => words::share(of, note),
                _ => words::moved(note, phrase.bar(), phrase.beat()),
            };
            self.say_in_notes(said);
        }
    }

    /// Adds a note after the one the keys are on, and takes hold of it.
    fn add_note(&mut self, phrase: &Phrase) {
        if phrase.notes().len() >= Notes::MAX_NOTES {
            self.alerts.announce(FULL);
            return;
        }
        let view = &self.session.dock.notes;
        let length = view.snap.step(phrase.bar(), phrase.beat()).unwrap_or(phrase.beat());
        let after = view.at.and_then(|at| phrase.notes().get(at));
        let first = phrase.rows.row(phrase.rows.nearest(0.0)).semitone;
        let added = edits::after(after, first, length);
        let mut notes = phrase.notes().to_vec();
        notes.push(added);
        let at = notes.len() - 1;
        self.arrow_event(ArrowEvent::End);
        self.edit_notes(phrase, notes);
        let view = &mut self.session.dock.notes;
        view.at = Some(at);
        view.selected = BTreeSet::from([at]);
        view.held = true;
        self.show_note();
        self.say_in_notes(words::note(&added, phrase.bar(), phrase.beat()));
        self.hear(phrase, Some(added));
    }

    /// Takes the notes `gone` out, says that they were `what`, and puts the keys
    /// on the note after them.
    fn take_notes_out(&mut self, phrase: &Phrase, gone: &BTreeSet<usize>, what: &str) {
        if gone.is_empty() {
            return;
        }
        let (notes, at) = edits::without(phrase.notes(), gone);
        self.arrow_event(ArrowEvent::End);
        self.edit_notes(phrase, notes);
        let view = &mut self.session.dock.notes;
        view.held = false;
        view.at = at;
        view.selected = at.into_iter().collect();
        self.show_note();
        self.alerts.announce(words::done(gone.len(), what));
    }

    /// What the status line says while the keys are in the note editor.
    pub(crate) fn notes_hint(&mut self) -> CanvasHint {
        if self.touch_is_safe() {
            return CanvasHint::NotesKept;
        }
        let view = &self.session.dock.notes;
        let phrase = self.phrase().filter(|_| view.held);
        let held = phrase.and_then(|phrase| phrase.notes().get(view.at?).copied());
        let Some(note) = held else {
            return if view.below {
                match view.shows {
                    Below::Velocity => CanvasHint::Velocities,
                    Below::Chance => CanvasHint::Chances,
                }
            } else {
                CanvasHint::Notes
            };
        };
        let name = kudelma_core::note_text(note.pitch);
        self.alerts
            .set_held_note(format!("Holding {name}. Arrows move it, Enter lets go"));
        CanvasHint::HeldNote
    }

    /// True while there is room for the bars.
    pub(super) fn bars_show(&self) -> bool {
        self.under_the_ruler() > self.notes_height()
    }

    /// How high the notes are, under the ruler.
    fn notes_height(&self) -> f32 {
        layout::notes_height(self.under_the_ruler())
    }

    /// How high the notes and the bars are.
    fn under_the_ruler(&self) -> f32 {
        let dock = crate::style::DOCK;
        let height = self.dock_height().unwrap_or(dock.min_height);
        let fields = if self.fields_show() { dock.fields } else { 0.0 };
        let editor = height - dock.edge - dock.title - fields;
        editor - layout::strip_height(editor) - dock.ruler
    }

    /// Scrolls so that the note the keys are on is in view. Going through time
    /// for it turns Follow off, or the next page would take the note away.
    fn show_note(&mut self) {
        let Some(phrase) = self.phrase() else { return };
        let height = self.notes_height();
        let rows = height / layout::row_height(&self.session.dock.notes, height);
        let view = &mut self.session.dock.notes;
        if let Some(note) = view.at.and_then(|at| phrase.notes().get(at)) {
            // A whole row stays in view above it and below it.
            let half = (rows * 0.5 - 1.5).max(0.0);
            let place = phrase.rows.place(note.pitch * SEMITONES);
            let middle = phrase.rows.place(view.middle).clamp(place - half, place + half);
            view.middle = phrase.rows.semitone(middle);
            let last = (note.start + note.length.min(view.span) - view.span).max(0.0);
            let from = view.from.max(last).min(note.start);
            view.follow &= from == view.from;
            view.from = from;
        }
    }
}

/// Note `at` of `next` where a player is to hear it: it is new, or its pitch is
/// not the one it had in `was`. A note that moves in time only is not struck
/// again at each step.
fn newly_heard(was: &[Note], next: &[Note], at: usize) -> Option<Note> {
    let note = next.get(at)?;
    let same = was.get(at).is_some_and(|was| was.pitch == note.pitch);
    (!same).then_some(*note)
}

#[cfg(test)]
mod tests;
