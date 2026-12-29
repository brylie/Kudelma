//! The dock along the bottom of the window: the editor host's second
//! placement (ADR-0079; automation-lanes.md, The dock).
//!
//! The host owns the title bar, the top edge that a drag or a key moves, the
//! height, where the focus goes, and which keys go on to the rest of the app.
//! An [`Editor`] inside owns only its content. The note editor is the first
//! (`notes.rs`).
//!
//! What the dock shows lives in the session ([`Dock`]), since the title bar and
//! the screen reader's words are built from the app. Its one custom element
//! holds only the gesture in flight.

use crate::preferences::NoteEditorPrefs;
use crate::{App, Message as AppMessage, style};
use kudelma_ui::access::{Access, Action, Role, Value};
use kudelma_ui::paint::TextPainter;
use kudelma_ui::{
    AccessRequest, Align, Custom, CustomEvent, CustomKind, CustomNodes, Effects, Element, Layer, Length, Moment, Out,
    Select, TabStep, Used,
};
use kudelma_ui_core::{Cursor, IdKey, Key, KeyEvent, Rect, UiId};
use notes::Below;
use notes::fields::Field;
use std::time::Instant;

mod edge;
mod keys;
pub(crate) mod notes;

/// The dock's editor.
pub(crate) const EDITOR: CustomKind = CustomKind::new("dock-editor");

/// The dock's top edge.
pub(crate) const EDGE: CustomKind = CustomKind::new("dock-edge");

/// The dock's panel.
pub(crate) fn dock_id() -> UiId {
    UiId::panel("dock")
}

/// The edge that resizes it.
pub(crate) fn edge_id() -> UiId {
    dock_id().with("edge")
}

/// The list that chooses what it shows.
pub(crate) fn list_id() -> UiId {
    dock_id().with("list")
}

/// The Snap list.
pub(crate) fn snap_id() -> UiId {
    dock_id().with("snap")
}

/// The switch of Hear.
pub(crate) fn hear_id() -> UiId {
    dock_id().with("hear")
}

/// The switch of Follow.
pub(crate) fn follow_id() -> UiId {
    dock_id().with("follow")
}

/// The two-way box that chooses the rows.
pub(crate) fn rows_id() -> UiId {
    dock_id().with("rows")
}

/// The two-way box that chooses what the bars show.
pub(crate) fn below_id() -> UiId {
    dock_id().with("below")
}

/// Its button for phrase `at`, from 0, of a tile whose phrases take turns.
pub(crate) fn letter_id(at: usize) -> UiId {
    dock_id().with("letter").with(at as u64)
}

/// Its Close button.
pub(crate) fn close_id() -> UiId {
    dock_id().with("close")
}

/// The editor in it.
pub(crate) fn editor_id() -> UiId {
    dock_id().with("editor")
}

/// What an editor gives the dock (ADR-0079): its title, how much of the
/// height it can use, its painting, its events, and its nodes for a screen
/// reader. The dock owns everything around it.
pub(crate) trait Editor {
    /// The name of the dock's region while it shows this editor.
    fn title(&self, app: &App) -> String;

    /// The height all its content takes, over which the dock need not grow.
    fn extent(&self, app: &App) -> f32;

    /// One input event. An editor that leaves one leaves it to the dock, which
    /// decides what of it goes on to the app.
    fn event(&mut self, app: &App, event: &CustomEvent, moment: &Moment, out: &mut Out<'_, AppMessage>) -> Used;

    /// Paints it at `bounds`.
    fn paint(&self, app: &App, bounds: Rect, painter: &mut dyn TextPainter);

    /// The pointer's shape at `moment`.
    fn cursor(&self, app: &App, moment: &Moment) -> Cursor;

    /// Adds a node for each part a player can reach.
    fn access(&self, app: &App, bounds: Rect, nodes: &mut CustomNodes);

    /// A number that changes when its nodes do.
    fn access_version(&self, app: &App) -> u64;

    /// The part inside it with the focus, as a path under the editor.
    fn focused(&self, app: &App) -> Option<Vec<IdKey>>;

    /// Focuses the part at `rest`, for a screen reader. False when it has none.
    fn focus(&mut self, app: &App, rest: &[IdKey], out: &mut Out<'_, AppMessage>) -> bool;

    /// Clicks the part at `rest`, for a screen reader. False when it has none.
    fn click(&mut self, app: &App, rest: &[IdKey], out: &mut Out<'_, AppMessage>) -> bool {
        self.focus(app, rest, out)
    }

    /// When it next needs a turn, to send what a frame found.
    fn next_deadline(&self) -> Option<Instant>;

    /// True while what it draws moves.
    fn moves(&self, app: &App) -> bool;
}

/// What the dock asks of the app.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Message {
    /// Show the tile at this place in the list.
    Choose(usize),
    /// Close it.
    Close,
    /// Escape: the focus goes to the canvas, and the dock stays open.
    Leave,
    /// The height it has now is the one to keep: a drag ended, or a key set it.
    HeightSet,
    /// Put its top edge here, as its height.
    Height(f32),
    /// Move the focus along the title bar, backwards when true.
    Along(bool),
    /// Tab inside the editor: the keys go to the bars, or back to the
    /// notes.
    Bars(bool),
    /// What the note editor asks.
    Notes(notes::Message),
    /// What the menu of a phrase asks.
    Phrase(crate::phrases::Message),
    /// Edit this phrase of the tile that is shown, from 0.
    EditPhrase(usize),
}

impl Message {
    /// From a number field that is typed in.
    pub(crate) fn is_typing(&self) -> bool {
        use notes::Message as M;
        matches!(self, Self::Notes(M::Open(..) | M::Type(..) | M::Enter))
    }

    /// Ends or gives back a drag, or the step of a key: a question that opens in
    /// the middle of one must not leave it half done.
    pub(crate) fn ends_a_gesture(&self) -> bool {
        use notes::Message as M;
        match self {
            Self::Height(_) | Self::HeightSet => true,
            Self::Notes(message) => matches!(
                message,
                M::Cancel
                    | M::Boxed { .. }
                    | M::Release
                    | M::Bars { first: false, .. }
                    | M::BarsDone
                    | M::SlideDone
                    | M::KeyUp
            ),
            _ => false,
        }
    }
}

/// What the dock shows of the open patch.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Dock {
    /// The module whose notes it shows, while it is open.
    pub(crate) shown: Option<u32>,
    /// The height the player gave it, once they did. What it has may be less,
    /// in a low window.
    pub(crate) height: Option<f32>,
    /// What the note editor shows of that module.
    pub(crate) notes: notes::View,
    /// The phrase of each module that is edited, from 0, where that is not its
    /// first one (phrase-sequencer.md, The tile). Only a hand changes it, and it is
    /// not saved.
    pub(crate) edited: std::collections::BTreeMap<u32, usize>,
    /// The part of the title bar that Tab comes back to.
    title: Option<UiId>,
}

impl Dock {
    /// The dock of a patch that opens: closed, with the height and the Snap that the
    /// player left it with.
    pub(crate) fn as_left(editor: &NoteEditorPrefs) -> Self {
        let mut dock = Self {
            height: editor.height.map(|height| height as f32),
            ..Self::default()
        };
        dock.notes.snap = notes::Snap::named(&editor.snap).unwrap_or_default();
        dock
    }
}

/// The keys that a part of the title bar leaves to the dock: Left and Right go
/// along it, and Enter with Ctrl closes the dock.
pub(super) const TITLE_KEYS: [Key; 3] = [Key::Left, Key::Right, Key::Enter];

/// What the dock's panel is built from.
#[derive(Debug, Clone, PartialEq)]
struct Model {
    title: String,
    choices: Vec<String>,
    chosen: Option<usize>,
    /// What the button of each phrase says, for a tile with more than one, and
    /// which of them is edited, and which plays.
    letters: Vec<String>,
    edited: usize,
    plays: usize,
    snap: usize,
    only_scale: bool,
    shows: Below,
    hear: bool,
    follow: bool,
    length: Option<notes::fields::Model>,
    /// None where there is no room for them.
    fields: Option<Vec<notes::fields::Model>>,
    /// How many notes are selected.
    selected: usize,
    height: f32,
    range: (f32, f32),
}

impl App {
    /// True while the dock is open.
    pub(crate) fn dock_open(&self) -> bool {
        self.session.dock.shown.is_some()
    }

    /// True while the dock, or a part in it, has the focus.
    pub(crate) fn dock_has_focus(&self) -> bool {
        self.focus.as_ref().is_some_and(|focus| focus.is_under(&dock_id()))
    }

    /// True while the editor in the dock has the focus.
    pub(crate) fn notes_have_focus(&self) -> bool {
        self.focus.as_ref().is_some_and(|focus| focus.is_under(&editor_id()))
    }

    /// True when the focus is in the editor and `to` is too. The line then keeps
    /// what an edit said as the keys went to its note.
    pub(crate) fn goes_to_another_note(&self, to: Option<&UiId>) -> bool {
        self.notes_have_focus() && to.is_some_and(|to| to.is_under(&editor_id()))
    }

    /// The least and the greatest height the dock can have now: what leaves the
    /// canvas its least room, and no more than its editor can use.
    fn dock_range(&self) -> (f32, f32) {
        let least = style::DOCK.min_height;
        let content =
            style::DOCK.edge + style::DOCK.title + style::DOCK.fields + notes::NoteEditor::default().extent(self);
        let most = (self.room_for_the_dock() - style::DOCK.canvas_min).min(content);
        (least, most.max(least))
    }

    /// The height the canvas and the dock share.
    fn room_for_the_dock(&self) -> f32 {
        let bars = style::TOOLBAR_HEIGHT + style::BREADCRUMB_HEIGHT + style::STATS_BAR_HEIGHT;
        self.window_now.size.height.max(style::WINDOW_MIN.height) - bars
    }

    /// How high the dock is, while it is open. Until the player sets a height it
    /// leaves a good part of the canvas in view.
    pub(crate) fn dock_height(&self) -> Option<f32> {
        let (least, most) = self.dock_range();
        let opens = || (self.room_for_the_dock() - style::DOCK.canvas_open).min(style::DOCK.height);
        let height = self.session.dock.height.unwrap_or_else(opens);
        self.dock_open().then(|| height.clamp(least, most).round())
    }

    /// Adds the dock's panel, while it is open.
    pub(crate) fn dock_panel(&self, view: &mut kudelma_ui::View) {
        let Some(height) = self.dock_height() else {
            return;
        };
        let tiles = self.note_tiles();
        let model = Model {
            title: notes::NoteEditor::default().title(self),
            chosen: tiles.iter().position(|(id, _)| Some(*id) == self.session.dock.shown),
            choices: tiles.into_iter().map(|(_, name)| name).collect(),
            letters: self.letters_in_the_dock(),
            plays: self.playing_letter(),
            edited: self.session.dock.shown.map_or(0, |module| self.edited_phrase(module)),
            snap: self.session.dock.notes.snap.place(),
            only_scale: self.session.dock.notes.only_scale,
            shows: self.session.dock.notes.shows,
            hear: self.session.dock.notes.hear,
            follow: self.session.dock.notes.follow,
            length: self.field_model(Field::Loop),
            fields: self.fields_show().then(|| self.note_fields()),
            selected: self.session.dock.notes.selected.len(),
            height,
            range: self.dock_range(),
        };
        view.panel_with(dock_id(), Layer::Panels, model, build);
    }

    /// The stops of its title bar, in order.
    pub(crate) fn dock_title_stops(&self) -> Vec<UiId> {
        if self.dock_open() {
            let rest = [
                Field::Loop.id(),
                snap_id(),
                rows_id(),
                below_id(),
                hear_id(),
                follow_id(),
                close_id(),
            ];
            let letters = (0..self.letters_in_the_dock().len()).map(letter_id);
            std::iter::once(list_id()).chain(letters).chain(rest).collect()
        } else {
            Vec::new()
        }
    }

    /// Every stop of the dock, in order.
    pub(crate) fn dock_stops(&self) -> Vec<UiId> {
        if !self.dock_open() {
            return Vec::new();
        }
        let mut stops = vec![edge_id()];
        stops.extend(self.dock_title_stops());
        stops.push(editor_id());
        stops.extend(self.note_field_stops());
        stops
    }

    /// The part of the title bar that Tab lands on: the one last used.
    fn dock_title_entry(&self) -> UiId {
        self.session.dock.title.clone().unwrap_or_else(list_id)
    }

    /// Keeps the part of the title bar that `focus` went to, by a key, a
    /// press, or a screen reader, so that Tab comes back to it.
    pub(crate) fn dock_focus_moved(&mut self, focus: Option<&UiId>) {
        let part = focus.filter(|part| self.dock_title_stops().contains(part)).cloned();
        if part.is_some() {
            self.session.dock.title = part;
        }
    }

    /// Where Tab goes from a part of the dock: the edge, the title bar as one
    /// stop (the WAI-ARIA toolbar pattern), the notes, their bars, each
    /// number field, and round again to the next region.
    pub(crate) fn dock_tab(&self, from: &UiId, back: bool) -> Option<TabStep<AppMessage>> {
        if !from.is_under(&dock_id()) {
            return None;
        }
        let inside = from.is_under(&editor_id());
        // The notes and their bars are two stops of one element.
        if inside && self.session.dock.notes.below == back && (back || self.bars_show()) {
            return Some(TabStep::Send(AppMessage::Dock(Message::Bars(!back))));
        }
        let mut stops = vec![edge_id(), self.dock_title_entry(), editor_id()];
        stops.extend(self.note_field_stops());
        let at = if inside {
            2
        } else {
            // Any other part is one of the title bar's.
            stops.iter().position(|stop| stop == from).unwrap_or(1)
        };
        let next = if back { at.checked_sub(1) } else { Some(at + 1) };
        Some(match next.and_then(|next| stops.get(next)) {
            Some(stop) => TabStep::To(stop.clone()),
            None if back => self.dock_tab_back(),
            None => self.dock_tab_on(),
        })
    }

    /// Shift+Tab out of the dock: the canvas's last tile, or the top run.
    fn dock_tab_back(&self) -> TabStep<AppMessage> {
        let top = self.top_stops().last().cloned();
        self.enter_canvas(true)
            .or_else(|| top.map(TabStep::To))
            .unwrap_or(TabStep::Leave)
    }

    /// Tab out of the dock: the Panel pane, or the right column, or the bar.
    fn dock_tab_on(&self) -> TabStep<AppMessage> {
        if let Some(step) = self.tab_to_pane(false) {
            return step;
        }
        let stops = [self.tabs_stops(), self.bar_stops(), self.top_stops()];
        let next = stops.iter().find_map(|stops| stops.first().cloned());
        next.map_or(TabStep::Leave, TabStep::To)
    }

    /// What a click on a part of the dock means.
    pub(crate) fn dock_click(&self, id: &UiId) -> Option<AppMessage> {
        let message = if *id == close_id() {
            Message::Close
        } else if *id == hear_id() {
            Message::Notes(notes::Message::Hear)
        } else if *id == rows_id() {
            Message::Notes(notes::Message::OnlyScale(!self.session.dock.notes.only_scale))
        } else if *id == below_id() {
            let shows = self.session.dock.notes.shows;
            Message::Notes(notes::Message::Shows(match shows {
                Below::Velocity => Below::Chance,
                Below::Chance => Below::Velocity,
            }))
        } else if *id == follow_id() {
            Message::Notes(notes::Message::Follow)
        } else {
            let at = (0..self.letters_in_the_dock().len()).find(|at| *id == letter_id(*at))?;
            Message::EditPhrase(at)
        };
        self.dock_open().then_some(AppMessage::Dock(message))
    }

    /// What a choice in one of its lists means.
    pub(crate) fn dock_chose(&self, id: &UiId, at: usize) -> Option<AppMessage> {
        if !self.dock_open() {
            None
        } else if *id == list_id() {
            Some(AppMessage::Dock(Message::Choose(at)))
        } else if *id == snap_id() {
            Some(AppMessage::Dock(Message::Notes(notes::Message::Snap(at))))
        } else {
            None
        }
    }

    /// Ctrl+Enter (Cmd+Return on a Mac) closes the dock from any part of it, as
    /// it opened it. Left and Right move along the title bar. Up and Down pick
    /// the first and the second choice of a two-way box.
    pub(crate) fn dock_panel_key(&self, id: &UiId, key: &KeyEvent) -> Option<AppMessage> {
        let KeyEvent::Pressed { key, modifiers, .. } = key else {
            return None;
        };
        // The editor itself does this in its [`Host`], as a drag there keeps
        // every key.
        if *key == Key::Enter && modifiers.shortcut() && id.is_under(&dock_id()) {
            return Some(AppMessage::Dock(Message::Close));
        }
        let back = match key {
            Key::Left => true,
            Key::Right => false,
            Key::Up | Key::Down if modifiers.none() && *id == rows_id() => {
                let only = *key == Key::Down;
                return Some(AppMessage::Dock(Message::Notes(notes::Message::OnlyScale(only))));
            }
            Key::Up | Key::Down if modifiers.none() && *id == below_id() => {
                let shows = if *key == Key::Up {
                    Below::Velocity
                } else {
                    Below::Chance
                };
                return Some(AppMessage::Dock(Message::Notes(notes::Message::Shows(shows))));
            }
            _ => return None,
        };
        (modifiers.none() && self.dock_title_stops().contains(id)).then_some(AppMessage::Dock(Message::Along(back)))
    }

    /// Keeps how the editor is set, in the preferences of this machine.
    pub(crate) fn keep_editor(&mut self, set: impl FnOnce(&mut NoteEditorPrefs)) {
        let mut preferences = self.rig.store.saved().clone();
        set(&mut preferences.note_editor);
        if preferences != *self.rig.store.saved()
            && let Err(error) = self.rig.store.save(preferences)
        {
            self.alerts.warn(error);
        }
    }

    /// Carries out a message of the dock's.
    pub(crate) fn dock_message(&mut self, message: Message) {
        if self.dock_kept_by_learn(&message) {
            return;
        }
        match message {
            Message::Choose(at) => {
                if let Some(&(module, _)) = self.note_tiles().get(at) {
                    self.show_in_dock(module);
                }
            }
            Message::Close => {
                self.settle_draft();
                self.close_dock(true);
            }
            // Escape ends learn mode first, as from everywhere else.
            Message::Leave if self.session.learn.is_on() => self.stop_learning(),
            Message::Leave => self.leave_dock(),
            Message::Height(height) => {
                let (least, most) = self.dock_range();
                self.session.dock.height = Some(height.clamp(least, most));
            }
            Message::HeightSet => {
                let height = self.session.dock.height.map(|height| height.round() as u32);
                self.keep_editor(|editor| editor.height = height);
            }
            Message::Along(back) => self.along_the_title(back),
            Message::Bars(below) => {
                self.notes_message(notes::Message::Below(below));
                // The runtime let go of the focus as it sent this.
                self.effect(Effects::focus(editor_id()));
            }
            Message::Notes(message) => self.notes_message(message),
            Message::Phrase(message) => self.phrase_message(message),
            Message::EditPhrase(at) => {
                if let Some(module) = self.session.dock.shown {
                    self.edit_phrase(module, at);
                }
            }
        }
    }

    /// Moves the focus to the next part of the title bar, round its ends.
    fn along_the_title(&mut self, back: bool) {
        let stops = self.dock_title_stops();
        let Some(at) = stops.iter().position(|stop| Some(stop) == self.focus.as_ref()) else {
            return;
        };
        let by = if back { stops.len() - 1 } else { 1 };
        let next = stops[(at + by) % stops.len()].clone();
        self.effect(Effects::focus(next));
    }

    /// Opens the dock on `module`, and gives its editor the focus.
    pub(crate) fn open_dock(&mut self, module: u32) {
        if self.note_slot(module).is_none() || !self.no_overlay() {
            return;
        }
        self.show_in_dock(module);
        self.focus_dock();
    }

    /// A double-click on a face: a phrase's opens its notes in the dock, and
    /// Divide's resets its counts.
    pub(crate) fn face_double_clicked(&mut self, module: u32, widget: usize) {
        if self.note_slot(module).is_some() {
            self.open_dock(module);
        } else if self.counts_face(module, widget).is_some() {
            self.reset_counts(module);
        }
    }

    /// Shows the notes of `module`. The place and the zoom fit its phrase, and
    /// Snap stays.
    fn show_in_dock(&mut self, module: u32) {
        if self.session.dock.shown == Some(module) {
            return;
        }
        self.end_slide();
        self.session.dock.shown = Some(module);
        self.fit_notes();
    }

    /// Gives the editor the focus: on its first note, the first time.
    pub(crate) fn focus_dock(&mut self) {
        self.a11y.request_control(None);
        self.session.outline.active = false;
        self.session.outline.inspector_action = None;
        self.first_note();
        self.session.dock.notes.below = false;
        self.effect(Effects::focus(editor_id()));
    }

    /// Closes the dock. With `back`, focus that was in it goes to the canvas.
    pub(crate) fn close_dock(&mut self, back: bool) {
        let inside = self.dock_has_focus();
        self.end_slide();
        self.session.dock.shown = None;
        self.session.dock.notes.let_go();
        if back && inside {
            self.leave_dock();
        }
    }

    /// The focus goes from the dock to the canvas: to its tile while one is
    /// selected.
    fn leave_dock(&mut self) {
        if self.canvas_has_a_part() {
            self.effect(Effects::focus(crate::canvas::canvas_id()));
        } else {
            self.effect(Effects::unfocus());
        }
    }

    /// Closes the dock when the tile it shows is gone, after an edit or an
    /// undo.
    pub(crate) fn dock_follows(&mut self) {
        if let Some(module) = self.session.dock.shown
            && self.note_slot(module).is_none()
        {
            self.close_dock(true);
        }
    }

    /// The state of the dock's elements, the first time a layout finds them.
    pub(crate) fn make_dock(id: &UiId, kind: CustomKind) -> Option<Box<dyn Custom<Self>>> {
        if kind == EDITOR && *id == editor_id() {
            Some(Box::new(Host(notes::NoteEditor::default())))
        } else if kind == EDGE && *id == edge_id() {
            Some(Box::new(edge::Edge::default()))
        } else {
            None
        }
    }
}

/// A button for each phrase, the one that plays lit green and a line under the one
/// that is edited, as on the tile (panel-widgets.md, Letters). A press only edits.
fn letters(model: &Model) -> Element {
    let controls = &kudelma_style::DARK.canvas.controls;
    let role = style::Role::Secondary;
    let buttons = model.letters.iter().enumerate().map(|(at, says)| {
        let letter = kudelma_canvas::phrase_letter(at).to_string();
        let side = Length::Fixed(controls.letter);
        let states = kudelma_ui::access::States {
            selected: at == model.edited,
            ..Default::default()
        };
        let looks = if at == model.plays {
            style::playing_looks()
        } else {
            role.looks()
        };
        let button = Element::row([Element::text(letter, style::CONTROL_TEXT)])
            .align_x(Align::Center)
            .align_y(Align::Center)
            .width(side)
            .height(side)
            .radius(role.tokens().radius)
            .looks(looks)
            .key(at as u64)
            .focusable()
            .takes_first([Key::Left, Key::Right])
            .access(
                Access::new(Role::Button, says.clone())
                    .states(states)
                    .action(Action::Click),
            );
        let line = Element::space(side, Length::Fixed(controls.letter_line));
        let line = if at == model.edited {
            line.background(style::TEXT)
        } else {
            line
        };
        (button, line)
    });
    let (buttons, lines): (Vec<_>, Vec<_>) = buttons.unzip();
    // As much room above as the line takes below, so the letters stand on the
    // centre line of the title bar.
    let above = Element::space(Length::Shrink, Length::Fixed(controls.letter_line));
    Element::column([
        above,
        Element::row(buttons).spacing(controls.letter_gap).key("letter"),
        Element::row(lines).spacing(controls.letter_gap),
    ])
    .spacing(controls.letter_line_gap)
}

/// The dock: its edge, its title bar, and its editor.
fn build(model: &Model) -> Element {
    let dock = style::DOCK;
    let edge = Element::custom(EDGE)
        .width(Length::FILL)
        .height(Length::Fixed(dock.edge))
        .key("edge")
        .focusable()
        .takes_first([Key::Enter])
        .access(
            Access::new(Role::Slider, "Height of the dock")
                .value(Value::Number {
                    value: f64::from(model.height),
                    min: f64::from(model.range.0),
                    max: f64::from(model.range.1),
                    step: Some(f64::from(dock.row)),
                })
                .action(Action::Increment)
                .action(Action::Decrement),
        );
    let list = |name: &str, options: Vec<String>, chosen: Option<usize>, key: &'static str, width: f32| {
        Element::select(Select::new(name, options, chosen, style::select()))
            .key(key)
            .takes_first(TITLE_KEYS)
            .width(Length::Fixed(width))
    };
    let role = style::Role::Secondary;
    let close = Element::text("Close", style::CONTROL_TEXT)
        .padding(style::BUTTON_PADDING)
        .radius(role.tokens().radius)
        .looks(role.looks())
        .key("close")
        .focusable()
        .takes_first(TITLE_KEYS)
        .access(Access::new(Role::Button, "Close").action(Action::Click));
    let snaps = notes::Snap::ALL.iter().map(|snap| snap.label().to_string()).collect();
    let title = Element::row([
        list("Shown", model.choices.clone(), model.chosen, "list", dock.list),
        letters(model),
        Element::text("Length", style::CONTROL_TEXT).colour(style::TEXT_DIM),
        model.length.as_ref().map_or_else(
            || Element::space(Length::Shrink, Length::Shrink),
            notes::fields::element,
        ),
        Element::text("Snap", style::CONTROL_TEXT).colour(style::TEXT_DIM),
        list("Snap", snaps, Some(model.snap), "snap", dock.snap),
        Element::text("Rows", style::CONTROL_TEXT).colour(style::TEXT_DIM),
        crate::two_way::two_way("Rows", ["All", "Scale"], model.only_scale, dock.rows)
            .key("rows")
            .takes_first([Key::Left, Key::Right, Key::Up, Key::Down, Key::Enter]),
        Element::text("Below", style::CONTROL_TEXT).colour(style::TEXT_DIM),
        crate::two_way::two_way("Below", Below::NAMES, model.shows == Below::Chance, dock.two_way)
            .key("below")
            .takes_first([Key::Left, Key::Right, Key::Up, Key::Down, Key::Enter]),
        crate::switch::switch(style::SWITCH_LOOK, "Hear", "Hear", model.hear)
            .key("hear")
            .takes_first(TITLE_KEYS),
        crate::switch::switch(style::SWITCH_LOOK, "Follow", "Follow", model.follow)
            .key("follow")
            .takes_first(TITLE_KEYS),
        Element::space(Length::FILL, Length::Shrink),
        close,
    ])
    .spacing(style::SPACE_ROW)
    .align_y(Align::Center)
    .padding(kudelma_ui::Padding::symmetric(0.0, style::SPACE_ROW))
    .height(Length::Fixed(dock.title))
    .width(Length::FILL);
    let editor = Element::custom(EDITOR)
        .width(Length::FILL)
        .height(Length::FILL)
        .min_height(0.0)
        .focusable()
        .key("editor")
        .access(Access::new(Role::ListBox, model.title.clone()).selects_many());
    let mut parts = vec![edge, title, editor];
    let fields = model.fields.as_deref();
    parts.extend(fields.map(|fields| notes::fields::row(fields, model.selected)));
    Element::column(parts)
        .width(Length::FILL)
        .height(Length::FILL)
        .background(style::DOCK_FILL)
        .panel_node(Access::new(Role::Region, model.title.clone()))
}

/// The dock's one custom element: an [`Editor`], and the host's rules around it.
struct Host<E>(E);

impl<E: Editor + 'static> Custom<App> for Host<E> {
    fn event(&mut self, app: &App, event: &CustomEvent, moment: &Moment, out: &mut Out<'_, AppMessage>) -> Used {
        let used = self.0.event(app, event, moment, out);
        let CustomEvent::Key(KeyEvent::Pressed { key, modifiers, .. }) = event else {
            return used;
        };
        if used == Used::Yes {
            out.send(AppMessage::InputKind { key: true });
        } else if *key == Key::Escape && modifiers.none() {
            out.send(AppMessage::Dock(Message::Leave));
            return Used::Yes;
        } else if *key == Key::Enter && modifiers.shortcut() {
            // What opened it closes it.
            out.send(AppMessage::Dock(Message::Close));
            return Used::Yes;
        }
        used
    }

    fn cursor(&self, app: &App, moment: &Moment) -> Cursor {
        self.0.cursor(app, moment)
    }

    fn paint(&self, app: &App, bounds: Rect, painter: &mut dyn TextPainter) {
        self.0.paint(app, bounds, painter);
    }

    fn draws_own_focus(&self, app: &App) -> bool {
        self.0.focused(app).is_some()
    }

    fn focused_inner(&self, app: &App) -> Option<Vec<IdKey>> {
        self.0.focused(app)
    }

    fn focus_inner(&mut self, app: &App, rest: &[IdKey], out: &mut Out<'_, AppMessage>) -> bool {
        self.0.focus(app, rest, out)
    }

    fn access(&self, app: &App, bounds: Rect, nodes: &mut CustomNodes) {
        self.0.access(app, bounds, nodes);
    }

    fn access_version(&self, app: &App) -> u64 {
        self.0.access_version(app)
    }

    fn access_action(
        &mut self,
        app: &App,
        rest: &[IdKey],
        request: &AccessRequest,
        out: &mut Out<'_, AppMessage>,
    ) -> bool {
        request.action == Action::Click && self.0.click(app, rest, out)
    }

    fn next_deadline(&self, _app: &App) -> Option<Instant> {
        self.0.next_deadline()
    }

    fn animating(&self, app: &App) -> bool {
        self.0.moves(app)
    }
}

#[cfg(test)]
mod tests;
