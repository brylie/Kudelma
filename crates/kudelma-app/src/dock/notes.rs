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
use fields::Field;
use kudelma_canvas::TypedDraft;
use kudelma_core::{DataKind, FaceDraw, ModuleId, Note, Notes, PhraseState, SlotData, TimeSignature};
use kudelma_ui::paint::TextPainter;
use kudelma_ui::{CustomEvent, CustomNodes, Moment, Out, Used};
use kudelma_ui_core::{Cursor, IdKey, Rect};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::Duration;

mod draw;
mod edits;
pub(crate) mod fields;
mod keys;
mod layout;
mod pointer;
mod words;

pub(crate) use edits::Nudge;
pub(crate) use layout::Snap;
use layout::{HIGHEST, LOWEST};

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
    /// The notes that the places in this view are of. When the phrase has
    /// others, [`View::follow`] finds the places again.
    known: Option<Arc<Notes>>,
    /// The selected notes, by their place in the phrase.
    pub(super) selected: BTreeSet<usize>,
    /// The note the keys are on.
    at: Option<usize>,
    /// The two above as the last drag found them, for when it is given up.
    before: (BTreeSet<usize>, Option<usize>),
    /// True while the arrow keys move the selected notes.
    pub(crate) held: bool,
    /// The keys are on the velocity bars, and not on the notes.
    pub(super) below: bool,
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
            known: None,
            selected: BTreeSet::new(),
            at: None,
            before: (BTreeSet::new(), None),
            held: false,
            below: false,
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
    }

    /// Shows `by` times as much time, and keeps the time `around` at its place.
    fn zoom(&mut self, phrase: &Phrase, around: f32, by: f32) {
        let span = (self.span * by).clamp(phrase.beat(), layout::latest(phrase).max(phrase.bar()));
        let share = (around - self.from) / self.span;
        self.from = (around - share * span).clamp(0.0, layout::latest(phrase));
        self.span = span;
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
    /// The keys go to the velocity bars, or back to the notes.
    Below(bool),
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
}

/// The phrase the editor shows, as it is now.
#[derive(Debug, Clone, PartialEq)]
struct Phrase {
    module: ModuleId,
    notes: Arc<Notes>,
    /// Its length in bars.
    bars: u32,
    /// The most bars it can have.
    most: u32,
    /// The time signature its bars have.
    signature: TimeSignature,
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
}

impl Editor for NoteEditor {
    fn title(&self, app: &App) -> String {
        let shown = app.session.dock.shown;
        let name = app.note_tiles().into_iter().find(|(id, _)| Some(*id) == shown);
        name.map_or_else(String::new, |(_, name)| format!("Notes of {name}"))
    }

    fn extent(&self, _app: &App) -> f32 {
        crate::style::DOCK.ruler + crate::style::DOCK.below + (HIGHEST - LOWEST + 1.0) * crate::style::DOCK.row
    }

    fn event(&mut self, app: &App, event: &CustomEvent, moment: &Moment, out: &mut Out<'_, crate::Message>) -> Used {
        match event {
            CustomEvent::Key(key) if self.pointer.dragging() => self.pointer.key(key, out),
            CustomEvent::Key(key) => {
                self.pointer.forget_click();
                keys::key(app, key, out)
            }
            CustomEvent::Entered { back } => {
                // From after it, Tab comes to the velocity bars first.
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
        draw::paint(app, bounds, self.pointer.over(), painter);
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

    fn moves(&self, app: &App) -> bool {
        app.phrase().is_some() && app.phrase_runs()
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

    /// The slot of `module` that holds the notes its face shows.
    pub(crate) fn note_slot(&self, module: u32) -> Option<usize> {
        let node = self.session.controller.graph().node(ModuleId(module))?;
        let (_, face) = node.descriptor.face()?;
        let FaceDraw::Phrase(draw) = face.draws else {
            return None;
        };
        let slots = &node.descriptor.data;
        slots
            .iter()
            .position(|slot| slot.name == draw.clip && matches!(slot.kind, DataKind::Notes))
    }

    /// The phrase the dock shows, with an edit the engine does not have yet.
    fn phrase(&self) -> Option<Phrase> {
        let module = ModuleId(self.session.dock.shown?);
        let slot = self.note_slot(module.0)?;
        let controller = &self.session.controller;
        let node = controller.graph().node(module)?;
        let FaceDraw::Phrase(draw) = node.descriptor.face()?.1.draws else {
            return None;
        };
        Some(Phrase {
            module,
            notes: self
                .session
                .grid
                .newest_notes(module, slot)
                .or_else(|| crate::faces::phrase::clip(&draw, node))?,
            bars: crate::faces::phrase::bars(&draw, node)?,
            most: node.descriptor.params[crate::faces::phrase::length_index(&draw, node)?].max as u32,
            signature: crate::scene::played_signature(controller),
        })
    }

    /// Where the phrase shown is, and which of its notes sound.
    fn phrase_now(&self) -> PhraseState {
        self.session.dock.shown.map_or_else(PhraseState::default, |module| {
            crate::faces::phrase::state_now(&self.session.controller, ModuleId(module))
        })
    }

    /// True while the phrase shown goes on.
    fn phrase_runs(&self) -> bool {
        let controller = &self.session.controller;
        let moving = || {
            let id = ModuleId(self.session.dock.shown?);
            let descriptor = controller.graph().node(id)?.descriptor;
            let FaceDraw::Phrase(draw) = descriptor.face()?.1.draws else {
                return None;
            };
            controller.display(
                id,
                descriptor.displays.iter().position(|spec| spec.name == draw.moving)?,
            )
        };
        moving().is_some_and(|moving| moving > 0.0)
    }

    /// Shows the phrase from its start, with its notes in the middle: all of
    /// it, or its first bars. Snap and Hear stay as they are.
    pub(super) fn fit_notes(&mut self) {
        let View { snap, hear, .. } = self.session.dock.notes;
        let mut view = View {
            snap,
            hear,
            ..View::default()
        };
        if let Some(phrase) = self.phrase() {
            view.known = Some(phrase.notes.clone());
            view.span = phrase.end().min(BARS_AT_FIRST * phrase.bar()) * (1.0 + AFTER_THE_END);
            let pitches = || phrase.notes().iter().map(|note| note.pitch * SEMITONES);
            if !phrase.notes().is_empty() {
                let (low, high) = (pitches().fold(f32::MAX, f32::min), pitches().fold(f32::MIN, f32::max));
                view.middle = (low + high) * 0.5;
                // A row more at each end, so no note is at the edge.
                view.rows = high - low + 3.0;
            }
        }
        self.session.dock.notes = view;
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
            self.show_note();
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
        let was = view.known.replace(phrase.notes.clone());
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
            | Message::KeyZoom { .. } => {}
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
            Message::Select { notes, at, hear } => {
                let view = &mut self.session.dock.notes;
                view.selected = notes;
                view.held &= view.at == at;
                view.at = at;
                self.arrow_event(ArrowEvent::End);
                self.show_note();
                let pressed = at.filter(|_| hear).and_then(|at| phrase.notes().get(at));
                self.hear(&phrase, pressed.copied());
            }
            Message::Put { notes, first, select } => self.put_notes(&phrase, notes, first, select),
            Message::Draw(note) => {
                let mut notes = phrase.notes().to_vec();
                notes.push(note);
                let select = BTreeSet::from([notes.len() - 1]);
                self.put_notes(&phrase, notes, true, select);
            }
            Message::Bars { bars, first } => self.put_bars(&phrase, bars, first),
            Message::BarsDone | Message::SlideDone | Message::Forget => {}
            Message::Below(below) => {
                let below = below && self.bars_show();
                let view = &mut self.session.dock.notes;
                view.held &= !below;
                view.below = below;
            }
            Message::Slide(field, position) => self.slide_field(&phrase, field, position),
            Message::Open(field, start) => self.open_field(field, start),
            Message::Type(field, text) => self.type_field(field, text),
            Message::Enter => self.submit_field(),
            Message::Release => self.grid_release(true, Duration::ZERO),
            Message::Cancel => {
                self.grid_cancel();
                let known = self.phrase().map(|phrase| phrase.notes);
                let view = &mut self.session.dock.notes;
                (view.selected, view.at) = std::mem::take(&mut view.before);
                view.known = known;
            }
            Message::Nudge(nudge) => self.nudge_notes(&phrase, nudge),
            Message::KeyUp => self.arrow_event(ArrowEvent::Released(self.clock.now())),
            Message::Hold(held) => {
                self.arrow_event(ArrowEvent::End);
                self.session.dock.notes.held = held;
                self.say_in_notes(if held { words::HELD } else { words::LET_GO }.to_string());
            }
            Message::Add => self.add_note(&phrase),
            Message::Remove => self.remove_notes(&phrase),
            Message::Play => self.toggle_run(),
            Message::Scroll(time, rows) => {
                let view = &mut self.session.dock.notes;
                view.from = (view.from + time).clamp(0.0, layout::latest(&phrase));
                view.middle = (view.middle + rows).clamp(LOWEST, HIGHEST);
            }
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
        let Some(slot) = self.note_slot(phrase.module.0) else {
            return;
        };
        if first {
            self.press_slot(Self::note_cell(phrase), false, Some((phrase.module, slot)));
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
        let index = self.session.controller.graph().node(phrase.module).and_then(|node| {
            let FaceDraw::Phrase(draw) = node.descriptor.face()?.1.draws else {
                return None;
            };
            let index = crate::faces::phrase::length_index(&draw, node)?;
            Some((index, node.descriptor.params[index].clamp(bars as f32)))
        });
        let Some((index, value)) = index else { return };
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
            lane: 0,
            step: 0,
        }
    }

    /// Makes `notes` the notes of `phrase`, in the undo step that is open.
    fn send_notes(&mut self, phrase: &Phrase, notes: Vec<Note>, moving: bool) {
        if let Some(slot) = self.note_slot(phrase.module.0) {
            let (notes, _) = Notes::new(notes);
            let notes = Arc::new(notes);
            // The editor's own edits set the places themselves.
            self.session.dock.notes.known = Some(notes.clone());
            self.put_unsent(phrase.module, slot, SlotData::Notes(notes), moving);
        }
    }

    /// An edit that is an undo step of its own.
    fn edit_notes(&mut self, phrase: &Phrase, notes: Vec<Note>) {
        let slot = self.note_slot(phrase.module.0).map(|slot| (phrase.module, slot));
        self.press_slot(Self::note_cell(phrase), false, slot);
        self.send_notes(phrase, notes, false);
        self.grid_release(true, Duration::ZERO);
    }

    /// Moves the notes the keys hold. Repeats of a held key are one undo step.
    fn nudge_notes(&mut self, phrase: &Phrase, nudge: Nudge) {
        let view = &self.session.dock.notes;
        let step = view.snap.step(phrase.bar(), phrase.beat());
        let next = edits::nudged(phrase.notes(), &view.selected, nudge, step);
        if next == phrase.notes() {
            return;
        }
        let heard = view.at.and_then(|at| newly_heard(phrase.notes(), &next, at));
        self.arrow_event(ArrowEvent::Step(self.clock.now()));
        self.send_notes(phrase, next, false);
        self.hear(phrase, heard);
        self.show_note();
        self.say_note(nudge);
    }

    /// Says where the note the keys hold is now.
    fn say_note(&mut self, nudge: Nudge) {
        let Some(phrase) = self.phrase() else { return };
        if let Some(note) = (self.session.dock.notes.at).and_then(|at| phrase.notes().get(at)) {
            let said = match nudge {
                Nudge::Length { .. } => words::length(note.length, phrase.beat()),
                Nudge::Velocity { .. } => words::velocity(note),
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
        let added = edits::after(after, length);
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

    /// Removes the selected notes, and puts the keys on the one after them.
    fn remove_notes(&mut self, phrase: &Phrase) {
        let view = &self.session.dock.notes;
        if view.selected.is_empty() {
            return;
        }
        let (notes, at) = edits::without(phrase.notes(), &view.selected);
        let gone = view.selected.len();
        self.arrow_event(ArrowEvent::End);
        self.edit_notes(phrase, notes);
        let view = &mut self.session.dock.notes;
        view.held = false;
        view.at = at;
        view.selected = at.into_iter().collect();
        self.show_note();
        self.alerts.announce(words::removed(gone));
    }

    /// What the status line says while the keys are in the note editor.
    pub(crate) fn notes_hint(&mut self) -> CanvasHint {
        let view = &self.session.dock.notes;
        let phrase = self.phrase().filter(|_| view.held);
        let held = phrase.and_then(|phrase| phrase.notes().get(view.at?).copied());
        let Some(note) = held else {
            return if view.below {
                CanvasHint::Velocities
            } else {
                CanvasHint::Notes
            };
        };
        let name = kudelma_core::note_text(note.pitch);
        self.alerts
            .set_held_note(format!("Holding {name}. Arrows move it, Enter lets go"));
        CanvasHint::HeldNote
    }

    /// True while there is room for the velocity bars.
    pub(super) fn bars_show(&self) -> bool {
        self.under_the_ruler() > self.notes_height()
    }

    /// How high the notes are, under the ruler.
    fn notes_height(&self) -> f32 {
        layout::notes_height(self.under_the_ruler())
    }

    /// How high the notes and the velocity bars are.
    fn under_the_ruler(&self) -> f32 {
        let dock = crate::style::DOCK;
        let height = self.dock_height().unwrap_or(dock.min_height);
        let fields = if self.fields_show() { dock.fields } else { 0.0 };
        height - dock.edge - dock.title - dock.ruler - fields
    }

    /// Scrolls so that the note the keys are on is in view.
    fn show_note(&mut self) {
        let Some(phrase) = self.phrase() else { return };
        let height = self.notes_height();
        let rows = height / layout::row_height(&self.session.dock.notes, height);
        let view = &mut self.session.dock.notes;
        if let Some(note) = view.at.and_then(|at| phrase.notes().get(at)) {
            // A whole row stays in view above it and below it.
            let half = (rows * 0.5 - 1.5).max(0.0);
            let pitch = note.pitch * SEMITONES;
            view.middle = view.middle.clamp(pitch - half, pitch + half);
            let last = (note.start + note.length.min(view.span) - view.span).max(0.0);
            view.from = view.from.max(last).min(note.start);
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
