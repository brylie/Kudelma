//! Every message the app takes, and the file commands one of them carries.

use crate::matrix::Event as MatrixEvent;
use crate::{
    a11y, alerts, audio_data, audio_watch, browser, clipboard_write, control, crossings, dialogs, dock, input_watch,
    inspector, learn, licence_chooser, lights, live, modes, modulation, monitor, pane, patch_info, patches, probe_menu,
    question, recent, saving, scene_lists, settings, slots, toolbar, tuning_import,
};
use kudelma_canvas::CanvasEvent;
use kudelma_core::ProbeId;
use kudelma_ui_core::Point;
use std::path::PathBuf;
use std::time::Instant;

#[derive(Debug, Clone)]
pub(crate) enum Message {
    /// The player pressed × on a kept error.
    DismissError(alerts::Cause),
    Canvas(CanvasEvent),
    /// What the Panel pane's canvas reports (`pane.rs`).
    Pane(CanvasEvent),
    /// What the larger view's canvas reports (`larger.rs`).
    Larger(CanvasEvent),
    /// Close the larger view: Close, a press outside it, or Escape.
    CloseLarger,
    /// Open a curve's or a step grid's larger view from its menu: the tile
    /// and the widget's index.
    OpenLarger {
        tile: u32,
        widget: usize,
    },
    /// Tab from the larger view's Close: back to its widget.
    LargerWidget {
        /// True to its last stop, false to its first.
        back: bool,
    },
    /// Show another of the sets a grid in the larger view can show, from 0,
    /// as its list picks.
    LargerLane(usize),
    /// A drag of an inspector row's label: on Start, the row's Expose
    /// button for the enclosing surface; after it, none, since the drag
    /// holds the row (panels.md, Expose by drag, From the inspector). The
    /// pointer is `None` outside the window.
    RowDrag(Option<inspector::ExposureRow>, kudelma_ui::DragPhase, Option<Point>),
    /// View › Panel: opens the Panel pane, or closes it.
    TogglePane,
    /// The Sidebar button, View › Sidebar, and Cmd+I or Ctrl+I: opens the
    /// sidebar, or closes it.
    ToggleSidebar,
    /// Tab, or Shift+Tab (`back`), goes into the Panel pane.
    EnterPane {
        back: bool,
    },
    /// Escape goes from the Panel pane to the canvas.
    LeavePane,
    /// The Panel pane's More, and the menus of its meters.
    PaneMenu(pane::menu::Message),
    /// The Panel pane's Edit mode.
    PanelEdit(pane::edit::Message),
    /// The runtime has updated the window's scale.
    WindowRescaled,
    /// The system's motion setting changed, as the window's driver read it.
    SystemMotion,
    /// The system's contrast setting changed, as the window's driver read
    /// it: the canvas draws with each tile's outline, or without.
    SystemContrast,
    /// The toolbar's widest set was measured with the window's typesetter:
    /// the least width it needs (`App::widest_toolbar`).
    ToolbarMeasured(f32),
    /// The toolbar asks for the module browser at the centre of the canvas.
    OpenBrowser,
    /// Picks a port in the cable menu, or disconnects its chosen input.
    CablePort {
        start: Option<kudelma_canvas::PortRef>,
        port: Option<kudelma_canvas::PortRef>,
    },
    /// Open help for the browser highlight or selected tile.
    ShowHelp,
    /// Open the keyboard shortcuts page in the help overlay.
    ShowShortcuts,
    /// Open help for a specific tile.
    ShowModuleHelp(u32),
    /// Reset every clip light and peak hold on a module, from the inspector.
    ResetClip(u32),
    /// Reset a step grid's cell to its default, from the cell's menu: the
    /// tile, the grid's widget index, the lane, and the step. No step resets
    /// every step of a bars grid's slot.
    GridReset {
        tile: u32,
        widget: usize,
        lane: usize,
        step: Option<usize>,
    },
    /// Take step `step` out of a chord grid's lane, from its cell's menu's
    /// "Remove step": the tile, the grid's widget index, and the step.
    GridRemoveStep {
        tile: u32,
        widget: usize,
        step: usize,
    },
    /// Open the typed field on a step grid's value or both cell, from the
    /// cell's menu's "Set value…": the tile, the grid's widget index, the
    /// lane, and the step.
    GridSetValue {
        tile: u32,
        widget: usize,
        lane: usize,
        step: usize,
    },
    /// Mute or unmute a crossing, or reset it, from its cell's menu: the
    /// tile, the grid's widget index, the crossing counted row by row, and
    /// the item (panel-widgets.md, Crossing grid, Context menu).
    CrossingMenu {
        tile: u32,
        widget: usize,
        cell: usize,
        item: crossings::MenuPick,
    },
    /// An item of the menu of a scene's letter: the tile, the scene, and the
    /// item (panel-widgets.md, Scene list).
    SceneMenu {
        tile: u32,
        scene: usize,
        item: scene_lists::MenuPick,
    },
    /// Reset a Divide's two counts, from the inspector's Reset counts or a
    /// double-click on its face (module-faces.md, Divide near zero).
    ResetCounts(u32),
    /// Close module help.
    CloseHelp,
    /// Open the current help example as a patch.
    HelpExample,
    /// A link in bundled help was selected.
    HelpLink(String),
    /// Close the tile menu.
    CloseTileMenu,
    /// Show a level of the patch: the top, or the inside of a sub-patch
    /// (the breadcrumb bar).
    OpenLevel(kudelma_patch::ModulePath),
    /// Open the sub-patch tile with this id.
    OpenTile(u32),
    /// "Join…" of a tile's menu: what J does, for this tile (join.md).
    OpenJoin(u32),
    /// An item that puts a module into a cable (insert-on-cable.md).
    Insert(crate::join::InsertItem),
    /// Make a sub-patch of the selection and this tile (the tile menu).
    MakeSubPatch(u32),
    /// Dissolve this sub-patch tile (the tile menu).
    DissolveSubPatch(u32),
    /// Save this sub-patch tile to the library (the tile menu).
    SaveToLibrary(u32),
    /// Save the selection and this tile to the library as a group, which
    /// the module browser pastes back loose (the tile menu; sub-patches.md,
    /// Saved groups).
    SaveSelectionToLibrary(u32),
    /// Make this linked sub-patch tile a plain copy (the tile menu).
    Unlink(u32),
    /// Make this module or sub-patch tile the part of a new slot for the
    /// role with this id (the tile menu; sub-patches.md, Slots).
    MakeSlot {
        /// The tile.
        module: u32,
        /// The role's id, such as `core.role.filter`.
        role: String,
    },
    /// Swap what this slot tile holds (the tile menu, the inspector).
    SwapSlot {
        /// The slot tile.
        slot: u32,
        /// The part to take.
        to: slots::SwapTarget,
    },
    /// Make this slot tile's part a plain module again (the tile menu).
    DissolveSlot(u32),
    /// A gesture on a sub-patch tile's mode rows in the inspector
    /// (sub-patches.md, The editor for modes).
    Mode(modes::Message),
    /// A message for the open module browser.
    Browser(browser::Message),
    /// A message for the open probe menu.
    ProbeMenu(probe_menu::Message),
    /// Add a scope or a meter fed by an output, placed beside `world`
    /// (`docs/design/panels.md`, Add scope and Add meter). The probe menu
    /// and the control channel send it.
    AddProbe {
        /// What to add.
        probe: probe_menu::Probe,
        /// The output that feeds it.
        output: kudelma_canvas::PortRef,
        /// Where the menu was opened, in world units.
        world: Point,
    },
    HoldNote,
    /// Silence everything and clear stuck notes (`docs/design/panic.md`).
    Panic,
    /// Look for MIDI inputs plugged in or out (`docs/design/device-changes.md`).
    MidiPoll,
    /// Look for audio device loss, silent stalls, and reconnects (`docs/design/device-changes.md`).
    AudioPoll,
    /// Audio input counters or stream health changed.
    InputAudio(input_watch::Event),
    /// A file command, or the window asking to close (`docs/design/files.md`).
    File(FileAction),
    Measure(bool),
    /// The --bench-seconds run is over.
    BenchDone,
    /// A command from the control channel.
    Control(control::Call),
    /// The window is open: start the watcher threads (`watching.rs`) and
    /// the timers (`timers.rs`). The bridge sends it once, as it starts.
    StartWatching,
    /// A watched engine drained the queue after staging a graph edit.
    RetryCommit(u64),
    /// A frame was drawn during a drag on a step grid: the newest pattern
    /// goes to the engine (`grid_edits.rs`).
    SendGrid,
    /// Follows a control command's UI messages in the queue: they have run,
    /// so its answer can be read (`control/run.rs`).
    ControlReply,
    /// A frame shown while control commands wait to be drawn, or sample
    /// it. An after-draw message, so it carries the time of the turn that
    /// asked for it, a frame before, not the `cx.now()` of the turn it
    /// arrives in: each step between them is still a frame, as `sample`
    /// counts, and a test sends them with its own clock (#328), which
    /// `cx.now()` would replace with the wall clock.
    ControlFrame(Instant),
    /// The window was searched for a `locate` command.
    Located {
        call: control::Call,
        target: String,
        /// Boxed, as it holds the places of every view of the patch.
        found: Box<control::Found>,
        then: control::AfterSearch,
    },
    /// The window was captured for a `screenshot` command: save it, all
    /// of it or the part inside `area`, and answer.
    Captured {
        call: control::Call,
        path: std::path::PathBuf,
        area: Option<kudelma_ui_core::Rect>,
        image: Result<kudelma_ui::effect::Image, kudelma_ui::effect::NoGpu>,
    },
    Animate(bool),
    /// A frame while `--measure` runs, a deadline at display rate
    /// (`timers.rs`). It carries the time it was due, not the turn's
    /// `cx.now()`, so a test can step the frame meter by its own clock.
    Frame(Instant),
    /// A slow tick while a recording runs, to notice a write error.
    Tick,
    /// The audio watcher saw a change to show, or stalled callbacks.
    Audio(audio_watch::Event),
    /// A frame while live modulated values are on screen.
    LiveFrame,
    /// New brightness for lights on screen, and, while motion is reduced,
    /// each face's range over the last second.
    Lights(lights::Sent),
    /// New levels for meter probes.
    Meters(Vec<(ProbeId, live::Level)>),
    /// What the telemetry thread found that changed on screen: meter levels
    /// and scope traces.
    Telemetry(monitor::Update),
    /// MIDI learn, and the rows of a parameter's MIDI mapping.
    Learn(learn::Message),
    /// A control in the inspector, or a command that sets a parameter.
    Inspector(inspector::Message),
    /// A change to a modulation assignment.
    Modulation(modulation::Message),
    /// Time to check whether a recovery copy is due.
    Autosave,
    /// Time to check whether a ghost mark has run out.
    MidiGhosts,
    /// Time to say the live choices of the far tiles' icons.
    ChoiceWords,
    /// A MIDI control change arrived.
    Midi,
    /// A key: the undo and redo shortcuts, and Escape in learn mode. Ignored
    /// while the module browser is open.
    Key(kudelma_ui_core::KeyEvent),
    /// Take back the last step (`docs/design/undo.md`).
    Undo,
    /// Replay the step undo took back.
    Redo,
    /// The part with focus, or none, as the runtime says (`runtime_app.rs`).
    /// Every answer is sent, changed or not, as the window's word on focus
    /// after a press: a press elsewhere ends a draft whose field never had
    /// focus, which a change alone would miss.
    FocusMoved(Option<kudelma_ui_core::UiId>),
    /// A runtime text field's paste could not read the clipboard: said in
    /// the status line, never shown as an empty clipboard (ui-layer.md,
    /// section 8, rule 2).
    FieldPasteRefused,
    /// The window's graphics stopped, could not restart, or are back
    /// (ui-layer.md, section 2, rule 12): said in the status line, kept
    /// until a new device draws.
    Graphics(kudelma_ui::Graphics),
    /// A runtime text field's copy or cut could not write the clipboard:
    /// said in the status line, and a cut kept its text.
    FieldCopyRefused,
    /// The clipboard answered a copy or cut of the patch's tiles: a cut
    /// deletes only now, and only if it took the text (`clipboard_write.rs`).
    ClipboardWritten {
        request: clipboard_write::WriteRequest,
        written: kudelma_ui::ClipboardWritten,
    },
    /// Moves the runtime's focus to a toolbar button, or with `None` out of
    /// the toolbar and back to the canvas: the toolbar's arrow keys and
    /// Escape (ui-layer.md, section 6, rule 7). Posted for a turn of its
    /// own, after every other message the same key sent.
    ToolbarFocus(Option<kudelma_ui_core::UiId>),
    /// Tab or Shift+Tab on an item of the probe menu or Recent: the menu
    /// closes, and the focus moves on from what opened it (the WAI-ARIA
    /// menu pattern; row 3b).
    MenuTab {
        back: bool,
    },
    /// A focus effect named this part of the canvas (a control, a piece of
    /// one, or a port): it is focused as a screen reader's Focus on its
    /// node focuses it (`canvas::CanvasElement::focus_inner`; ui-layer.md,
    /// section 9, rule 6).
    FocusCanvasPart(kudelma_ui_core::UiId),
    /// What kind of input just moved the focus or the selection: a key
    /// (or a screen reader), or the pointer. See `App::focus_by_key`.
    InputKind {
        /// True for a key or a screen reader, false for a pointer press.
        key: bool,
    },
    /// Up, Down, Home, or End in the cable picker's list, which takes
    /// them before its scroll: the highlight and the focus move to item
    /// `to` (row 3d).
    MenuMove {
        to: usize,
    },
    /// One step of the runtime's focus, after a menu closed and gave back
    /// the focus it opened over (row 3b).
    FocusStep {
        back: bool,
    },
    /// The window lost the keys: the canvas lets go of what it holds on
    /// its next sync (`canvas.rs`).
    WindowUnfocused,
    /// A press outside the canvas, outside the Panel pane, or outside both:
    /// each lets go of the keys on its next sync, so a digit never opens a
    /// field on a control the player has left (`canvas.rs`).
    PressedOutside {
        /// It landed outside the canvas.
        canvas: bool,
        /// It landed outside the Panel pane, while that is open.
        pane: bool,
    },
    /// A shortcut key nothing took while the focus was outside the canvas:
    /// the canvas hears it on its next sync, so Cmd+V pastes and Cmd+0 and
    /// Cmd+A work there (`canvas.rs`).
    CanvasKey(kudelma_ui_core::KeyEvent),
    /// Tab reached patch info's fields from one of the runtime's stops: the
    /// last field takes focus, or the first when not `backwards`
    /// (ui-layer.md, section 6, rule 3, from row 2).
    EnterFields {
        backwards: bool,
    },
    /// An inspector slider was let go.
    SliderReleased,
    /// A change in the session-only modulation matrix.
    Matrix(MatrixEvent),
    /// A message for the Preferences window (`docs/design/preferences.md`).
    Preferences(settings::Message),
    /// Focuses a row of the patch outline.
    OutlineRow(kudelma_ui_core::UiId),
    /// Takes one of the offered cable jumps.
    JumpChoice(usize),
    /// One of the tree keys on the Outline's list, which took it first
    /// (plan 3.2, row 4e): `command` while Command or Ctrl is held.
    OutlineKey {
        key: kudelma_ui_core::Key,
        command: bool,
    },
    /// A pointer press outside the cable jump list.
    DismissJump,
    /// An edit in patch info (`docs/design/patch-metadata.md`).
    PatchInfo(patch_info::Message),
    /// A message for the open licence chooser.
    Licence(licence_chooser::Message),
    /// A message for the open patches browser.
    Patches(patches::Message),
    /// An answer or a key for the open question (`docs/design/files.md`).
    Question(question::Message),
    /// File › Open recent.
    OpenRecent,
    /// A message for the toolbar's File and View menus.
    BarMenu(toolbar::menu::Message),
    /// A message for the open recent list.
    Recent(recent::Message),
    /// A file was dropped on the window. The window sends one per file.
    FileDropped(PathBuf),
    /// The moment for collecting a drop is over.
    DropsDone,
    /// A face's reading in the status line is due to go.
    ReadingDone,
    /// The clipboard was read for a paste at a world point, not yet snapped
    /// (`docs/design/clipboard.md`).
    /// `generation` is the engine's when the read began: a result that
    /// arrives after another patch opened is dropped.
    Pasted {
        world: Point,
        text: kudelma_ui::ClipboardText,
        generation: u64,
    },
    /// The accessibility tree for screen readers (`a11y.rs`).
    A11y(a11y::Event),
    /// A native dialog's answer, for what waits on it (`dialogs.rs`).
    Dialog(dialogs::DialogAnswer),
    /// Audio in data slots (`audio_data.rs`).
    AudioData(audio_data::Message),
    /// A tuning slot: import a Scala file, or clear it (`tuning_import.rs`).
    Tuning(tuning_import::Message),
    /// The dock along the bottom, and the editor in it (`dock.rs`).
    Dock(dock::Message),
    /// Ask the crash recovery question, once the window is open.
    AskRecovery,
    /// This check of whole audio files ended (`whole_audio.rs`).
    AudioChecked(u64),
    /// A look at audio files ended, and what it found.
    AudioLooked(u64, kudelma_host_desktop::audio_file::Looks),
    /// What waits for a check has waited long enough.
    AudioCheckLimit(u64),
    /// This round of work on the audio of a save ended (`saving.rs`).
    AudioMade(u64, saving::Made),
    /// Quit has waited long enough for work that it stopped.
    QuitLimit,
}

/// What the player asks of the patch file. Each can ask about unsaved
/// changes first (`docs/design/files.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FileAction {
    /// Start an empty patch.
    New,
    /// Pick a patch file and open it.
    Open,
    /// Save to the current file, or ask for one.
    Save,
    /// Ask for a file and save to it.
    SaveAs,
    /// Open your patches browser (`docs/design/patch-metadata.md`).
    Browse,
    /// Save the sub-patch whose inside the canvas shows to the library
    /// (`docs/design/sub-patches.md`, Library).
    SaveToLibrary,
    /// The window asked to close: quit, unless the player keeps the patch.
    Close,
}
