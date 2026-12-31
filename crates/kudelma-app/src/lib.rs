//! `kudelma-app`: the Kudelma desktop app.
//!
//! Phase 1 prototype: the patch canvas (ADR-0010), an inspector for the
//! selected module, live audio and MIDI, and a stats bar for measuring the
//! canvas against the performance gates in NFR-PERF-04.
//!
//! A library, so that tests under `tests/` can import `ui_test::Ui` with the
//! `test-ui` feature. The program in `src/bin/kudelma-app.rs` calls [`run`].

mod a11y;
mod alerts;
#[cfg(test)]
mod all_modules_tests;
mod app_lists;
mod args;
mod audio_data;
mod audio_watch;
#[cfg(test)]
mod autosave_tests;
mod bars;
mod bench;
mod boot;
mod breadcrumb;
mod browser;
mod browsing;
mod builtin;
mod cable_choice;
#[cfg(test)]
mod cable_order_tests;
mod cable_picker;
mod canvas;
mod canvas_events;
mod chord_lists;
mod chord_words;
mod chrome;
mod clip;
mod clipboard;
mod clipboard_write;
mod clock;
mod commit_report;
mod control;
mod controls;
mod crossings;
mod curve_edits;
mod data_widgets;
mod devices;
mod dialogs;
mod dispatch;
mod dock;
mod document;
mod documents;
mod drafts;
mod drawing;
#[cfg(test)]
mod driven_tests;
mod editing;
mod edits;
#[cfg(test)]
mod example_tests;
mod face_images;
mod faces;
mod file_commands;
mod files;
mod focus_messages;
#[cfg(test)]
mod free_place_tests;
#[cfg(test)]
mod gallery_tests;
mod gesture_help;
mod gestures;
mod grid_current;
mod grid_edits;
mod growth;
mod help;
mod help_messages;
mod history;
mod holds;
#[cfg(test)]
mod input_label_tests;
mod input_owner;
mod input_session;
mod input_watch;
mod inspector;
mod join;
#[cfg(test)]
mod key_order_tests;
mod key_track;
mod keys;
mod larger;
mod layers;
mod layout;
mod learn;
mod levels;
mod library_group;
#[cfg(test)]
mod library_tests;
mod licence_chooser;
mod lights;
mod live;
mod live_sync;
mod matrix;
mod measuring;
mod menus;
mod message;
mod message_class;
mod message_gates;
mod modes;
mod modulation;
mod module_sheet;
mod module_view;
mod monitor;
mod motion;
mod offscreen;
mod opening;
mod outline;
mod overlays;
mod pane;
mod panel_actions;
mod panic;
mod param;
#[cfg(test)]
mod parity_tests;
mod patch_file;
mod patch_info;
mod patch_map;
mod patch_now;
mod patches;
mod phrases;
mod picking;
mod places;
mod pointer;
#[cfg(test)]
mod polysynth_tests;
mod preferences;
mod probe_menu;
#[cfg(test)]
mod qa_tests;
mod question;
mod readings;
mod recent;
mod recovery;
mod refresh;
mod row_types;
mod run_state;
mod runtime_app;
mod runtime_fields;
#[cfg(test)]
mod saved_name_tests;
mod saving;
#[cfg(test)]
mod scale_tests;
mod scene;
mod scene_lists;
mod screenshot;
mod script_vars;
mod seeds;
#[cfg(test)]
mod seeds_tests;
mod seen;
#[cfg(test)]
mod select_list_tests;
mod services;
mod session;
mod settings;
mod shortcut;
mod sidebar;
mod slots;
mod snapshot;
mod spectrum;
pub mod start_failure;
mod stats_bar;
mod stream;
mod style;
mod subscriptions;
mod surface;
mod switch;
mod tabs;
mod taking;
mod targets;
mod telemetry;
mod terminal;
#[cfg(any(test, feature = "test-ui"))]
mod test_panels;
mod tile_menu;
mod time_traces;
mod timers;
mod toolbar;
mod tuning_import;
mod two_way;
#[cfg(test)]
mod two_way_tests;
mod ui_ids;
#[cfg(any(test, feature = "test-ui"))]
#[expect(dead_code, reason = "the crate's unit tests use the rest of this harness")]
pub mod ui_test;
mod undo;
mod view;
mod watch_list;
mod watcher;
mod watching;
mod wave_capture;
mod whole_audio;
mod window_now;
mod window_start;
mod xy;

use args::Args;
use clap::Parser;
use gesture_help::HELP;
use kudelma_canvas::CanvasEvent;
use kudelma_core::{Controller, ModuleDescriptor};
use kudelma_patch::Patch;
use kudelma_ui_core::Size;
use matrix::Tab as RightTab;
use message::{FileAction, Message};
use run_state::{MIDI_CLOCK_OWNS, TRANSPORT_RUN, TRANSPORT_TEMPO, run_is_driven, transport_run, transport_running};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::Instant;

/// The modules a patch can use: the built-ins, and with `test_modules`
/// also the `test.` modules from `kudelma_modules::test_modules`, which have widgets
/// no built-in module has yet. The app's own tests always get them.
fn registry(test_modules: bool) -> Arc<kudelma_core::Registry> {
    if !(test_modules || cfg!(test)) {
        return kudelma_modules::registry();
    }
    static WITH_TESTS: OnceLock<Arc<kudelma_core::Registry>> = OnceLock::new();
    let with_tests = WITH_TESTS.get_or_init(|| {
        let mut registry = kudelma_core::Registry::new();
        kudelma_modules::register_all(&mut registry).expect("built-in modules are valid and unique");
        kudelma_modules::test_modules::register(&mut registry).expect("test modules are valid and unique");
        Arc::new(registry)
    });
    Arc::clone(with_tests)
}

/// Runs the program with the command line it was started with.
pub fn run() -> Result<(), kudelma_ui::shell::Error> {
    let mut args = Args::parse();
    if let Err(e) = args.module_view.check(&args) {
        eprintln!("kudelma-app: {e}");
        std::process::exit(1);
    }
    if args.bench.bench_autosave_copy {
        if args.patch.is_none() && args.generate.is_none() {
            args.generate = Some(300);
        }
        match snapshot::headless(&args) {
            Ok(app) => bench::autosave_copy(&app),
            Err(e) => {
                eprintln!("kudelma-app: {e}");
                std::process::exit(1);
            }
        }
        return Ok(());
    }
    if let Some(path) = &args.module_sheet.module_sheet {
        if let Err(e) = module_sheet::run(&args, path) {
            eprintln!("kudelma-app: {e}");
            std::process::exit(1);
        }
        return Ok(());
    }
    if let Some(path) = &args.view.screenshot {
        if let Err(e) = screenshot::run(&args, path) {
            eprintln!("kudelma-app: {e}");
            std::process::exit(1);
        }
        return Ok(());
    }
    if let Some(path) = &args.view.screenshot_window {
        if let Err(e) = screenshot::run_window(&args, path) {
            eprintln!("kudelma-app: {e}");
            std::process::exit(1);
        }
        return Ok(());
    }
    if args.dump_ui {
        match snapshot::run(&args) {
            Ok(json) => println!("{json}"),
            Err(e) => {
                eprintln!("kudelma-app: {e}");
                std::process::exit(1);
            }
        }
        return Ok(());
    }
    let mut app = match App::start(args.clone()) {
        Ok(app) => app,
        Err(e) => {
            start_failure::report(&e);
            std::process::exit(1);
        }
    };
    app.remember_opened_at_start(&args);
    let result = kudelma_ui::shell::run(
        app,
        layers::AppLayers::new(),
        services::AppServices,
        window_start::options(args.bench.measure_tree),
    );
    // A control script that stopped early asks for its own status.
    match control::exit_status() {
        0 => result,
        status => std::process::exit(status),
    }
}

/// The window size the app opens with.
const WINDOW: Size = Size::new(1440.0, 900.0);

struct App {
    /// The open patch. New and Open replace it whole.
    session: session::PatchSession,
    /// The recovery folder and the examples folder, for the whole run.
    run_files: document::RunFiles,
    /// The last copy's audio, which a paste gets back, also in another patch.
    copied: clipboard::Copied,
    /// The checks of whole audio files, and what waits for one.
    checks: whole_audio::Checks,
    /// The warnings of the start, for a patch that opens after its check: they are
    /// said beside it.
    start_notes: Option<(PathBuf, String)>,
    /// Saves that wait for their audio files (`saving.rs`).
    saves: saving::Saves,
    /// Which tab the right panel shows. It stays when the patch changes.
    right_tab: RightTab,
    /// The part with keyboard focus, as `FocusMoved` last said. While a text
    /// field has it, the canvas leaves the keys to it. A copy for what reads
    /// focus outside `update` (the view, the input rows, the accessibility
    /// tree); `update` checks it equals `cx.focused()`. A part inside the
    /// canvas is kept as the canvas itself (`canvas::focus_stop`).
    focus: Option<kudelma_ui_core::UiId>,
    /// How many updates have run: the canvas syncs with the app after each
    /// (`canvas.rs`).
    pub(crate) updates: u64,
    /// How many times the window lost the keys: the canvas lets go of what
    /// it holds on its next sync (`canvas.rs`).
    pub(crate) unfocused: u64,
    /// How many presses landed outside each view of the patch: it lets go
    /// of the keys on its next sync (`canvas.rs`).
    pub(crate) pressed_outside: canvas::PressedOutside,
    /// True while the Panel pane is open. It outlives the patch.
    pub(crate) pane_open: bool,
    /// True while the sidebar, the right column, is open
    /// (`sidebar.rs`). It outlives the patch.
    pub(crate) sidebar_open: bool,
    /// The kind of input that last moved the focus or the selection: true
    /// for a key the canvas took, Tab onto a tile, or a screen reader's
    /// Focus or Click, and false after any pointer press in the window. A
    /// selected tile shows the focus ring only while it is true, as
    /// `:focus-visible` works (visual-system.md, Selection and focus, When
    /// each shows).
    pub(crate) focus_by_key: bool,
    /// A key took the focus off a stop outside the canvas, leaving nothing
    /// focused: Escape out of the outline or an inspector field. The canvas
    /// takes the keys a turn later, and that focus came by the keys too.
    pub(crate) focus_left_by_key: bool,
    /// The shortcut keys the canvas hears on its next sync (`canvas.rs`).
    pub(crate) canvas_keys: crate::canvas::CanvasKeys,
    /// Every message `update` got, for the `Ui` harness, whose tests read
    /// what ran. `None` in the app, so nothing is copied.
    #[cfg(any(test, feature = "test-ui"))]
    pub(crate) message_log: Option<Vec<Message>>,
    /// A test's switch: the timers run once the window opens, but no
    /// watcher thread starts, so the test hands in every reading itself,
    /// at the harness's time, and nothing arrives on a thread's own clock.
    #[cfg(test)]
    pub(crate) no_watcher_threads: bool,
    /// The `kudelma-ui` panels a test adds to the window.
    #[cfg(any(test, feature = "test-ui"))]
    pub(crate) test_panels: Option<crate::test_panels::TestPanels>,
    /// Counts the engines built. Background watchers restart when it changes.
    generation: u64,
    /// The `test.` modules are loaded (`--test-modules`).
    test_modules: bool,
    /// Set when the app should exit after this update.
    quit: bool,
    /// What belongs to the machine: preferences, devices, MIDI inputs.
    rig: settings::Rig,
    /// The status line, the stats bar's warnings, and problems reported once.
    alerts: alerts::Alerts,
    /// Every registered module, for the browser.
    modules: Vec<&'static ModuleDescriptor>,
    /// The library folder's items, read once when a session starts, when
    /// the browser reads the folder, after Save to library, and when the
    /// folder preference changes, so a slot's Swap list never reads the
    /// disk while the screen draws (sub-patches.md, Slots).
    library: Vec<browser::LibraryItem>,
    /// What is open over the canvas.
    overlays: overlays::Overlays,
    /// Files of a drop being collected, for a moment after the first.
    drops: Vec<PathBuf>,
    /// Counts openings of the patches browser, so files read for an
    /// earlier one are dropped.
    patches_open: u64,
    /// Changed by the toolbar button; the canvas then opens the browser at
    /// its centre.
    browser_key: u64,
    frame_key: u64,
    meter: bench::FrameMeter,
    /// The stdout report, when started with --bench, --measure, or
    /// --measure-idle.
    reporter: Option<bench::Reporter>,
    /// The control channel's listeners. While there are any, errors go to
    /// the status bar and the reply, not to a dialog.
    control: Vec<control::Listener>,
    /// Commands waiting for the window to draw their change.
    control_pending: Vec<control::Pending>,
    /// The control channel's pointer and its events on their way to the
    /// view (`pointer.rs`).
    pointer: pointer::Pointer,
    measuring: bool,
    animating: bool,
    /// The status bar shows the developer tools: `--dev`, or a measuring
    /// flag (visual-system.md, Status bar).
    dev_tools: bool,
    /// How the canvas starts, for a still image of the window
    /// (`--screenshot-window`). `None` in the app.
    still: Option<kudelma_canvas::Still>,
    /// Whether motion was reduced at the last update, so a change of the
    /// resolved setting refreshes what follows it once.
    motion_seen: Option<bool>,
    /// The view a framing uses in place of fitting the patch: a measured
    /// run's zoom and centre (`--measure`, with `--zoom` and `--center`), or
    /// the module view's tile (`--module`), which a new patch clears. `None`
    /// in the app.
    opening: Option<kudelma_canvas::Opening>,
    /// A shortcut on the patch waiting for the check that no text field
    /// has focus (`shortcut.rs`).
    pending_shortcut: Option<shortcut::Shortcut>,
    /// The accessibility tree's node IDs and whether a screen reader
    /// listens. It belongs to the window, so it stays when the patch changes.
    a11y: a11y::Access,
    /// The suggestion to join two modules. The canvas keeps the count of
    /// requests it has seen, so it stays when the patch changes.
    join: join::Join,
    /// The effects this update returns, from code deep in a call chain
    /// (`App::effect`). Empty between updates.
    effects: kudelma_ui::Effects<Message>,
    /// Messages for the next turn, each its own update, in order
    /// (`App::post`). Returned at the end of `update` as one next-turn
    /// effect (`Effects::next_turn`).
    posted: Vec<Message>,
    /// Where the app reads the time: the system clock, or the test
    /// harness's stepped clock (`clock.rs`, #868).
    clock: clock::Clock,
    /// What the window showed when the current update began
    /// (`window_now.rs`).
    pub(crate) window_now: window_now::WindowNow,
    /// Control commands whose UI messages are on their way (`control/run.rs`).
    control_replies: control::Replies,
    /// True once the window is open and watchers and timers may run
    /// (`watching.rs`, `timers.rs`).
    watching: bool,
    /// When each timer is next due (`timers.rs`).
    timers: timers::Timers,
    /// True while a `ControlFrame` waits for a frame to be shown, so a
    /// waiting command asks for one at a time.
    control_frame_asked: bool,
    /// The window's scale factor as last read from an update's context, for
    /// drawn display sizes and accessibility bounds in physical pixels.
    window_scale: f32,
    /// The least width the toolbar's widest set needs, measured once with
    /// the window's typesetter on the first layout (`ToolbarMeasured`).
    /// The window's minimum width is the larger of it and the token floor.
    toolbar_width: Option<f32>,
    /// The watcher threads that outlive a patch (`watching.rs`).
    watchers: watching::AppWatchers,
    /// What waits for a native dialog's answer (`dialogs.rs`). It belongs
    /// to the window: a dialog's answer can open another patch.
    waiting: Option<dialogs::Pending>,
    /// A crash copy found at start, until the window is open to offer it.
    recovery_offer: Option<dialogs::RecoveryOffer>,
}

/// Puts the places of the runtime's own elements in a message that names one,
/// which only the context can place (section 10, rule 6): a pointer
/// command's target, and what `locate` looks for.
fn place_targets(message: &mut Message, cx: &kudelma_ui::Context<'_, Message>) {
    match message {
        Message::Control(call) => {
            call.command
                .place_targets(|target| crate::control::ours_for_pointer(target, cx));
        }
        Message::Located { target, found, .. } => found.find_ours(target, cx),
        _ => {}
    }
}

/// Where a patch comes from.
enum Source<'a> {
    Empty,
    Generated(layout::Generate),
    File(&'a Path),
    /// A recovery copy (`docs/design/autosave.md`).
    Recovered(Box<Patch>),
    /// One module alone (`--module`).
    Module(&'a module_view::Options),
}

/// An engine and the patch loaded into it, before audio is attached.
struct Loaded {
    controller: Controller,
    /// The sub-patch hierarchy read with the patch (ADR-0039).
    hierarchy: kudelma_patch::Hierarchy,
    engine: kudelma_core::Engine,
    midi: kudelma_core::MidiSender,
    telemetry: kudelma_core::Telemetry,
    positions: BTreeMap<u32, (f32, f32)>,
    /// Original and displayed placeholder positions for lossless saving.
    unknown_positions: session::UnknownPositions,
    /// Tile dimensions carried with the patch between sessions.
    sizes: BTreeMap<u32, (u8, u8)>,
    /// The patch's name and metadata (patch-metadata.md).
    info: kudelma_patch::Metadata,
    /// True for a new, empty patch, which takes the user's defaults.
    fresh: bool,
    file: Option<PathBuf>,
    stamp: Option<recovery::Stamp>,
    /// What loaded differently from the file, such as a saved control
    /// range that was not kept (control-ranges.md, rule 7).
    notes: Vec<kudelma_patch::LoadWarning>,
    /// The audio files the patch file names.
    audio_store: kudelma_host_desktop::audio_folder::AudioStore,
}

impl App {
    /// Applies the edits queued for the idle engine, and frees what it
    /// hands back, after every update. Without it, nothing would drain the
    /// command queue when no device plays, and edits would fail once it is
    /// full (#220). It renders no audio, so lights and meters stay still.
    fn drain_idle_engine(&mut self) {
        if let Some(engine) = self.session.engine.stream.idle_mut() {
            engine.apply_pending();
        }
        // What the engine handed back is freed here, after any message,
        // rather than on a timer that would wake an idle app (#90).
        self.session.controller.collect_garbage();
    }

    /// Runs the engine for `frames` frames on silent buffers, as an audio
    /// device would. For tests and `--frames`: the window never runs the
    /// idle engine. Runs in chunks, so a long run needs no long buffers;
    /// the engine gives the same output at any block size.
    fn process(&mut self, frames: usize) {
        const CHUNK: usize = 4096;
        let engine = self
            .session
            .engine
            .stream
            .idle_mut()
            .expect("an audio device plays the engine");
        let (mut left, mut right) = (vec![0.0; CHUNK], vec![0.0; CHUNK]);
        for (_, n) in kudelma_core::offline::blocks(frames, CHUNK) {
            engine.process(&mut left[..n], &mut right[..n]);
        }
        // What a tick would do after the engine ran.
        self.finish_due_fades();
    }

    /// The one entry point for every message. It owns the work that crosses
    /// workflows, in this order:
    ///
    /// 1. Counts the frame and its cause, for `--measure-idle`.
    /// 2. Sends a safety mode change the engine's full queue refused.
    /// 3. Tells autosave to look again, unless the message keeps the patch.
    /// 4. Hands the message to its workflow: `App::handle` (`dispatch.rs`)
    ///    names the handler of each, such as `browser_message`,
    ///    `matrix_message`, `file_action`, and `key_message` for the keys.
    /// 5. Runs the idle engine, and retries a commit that waited for room.
    /// 6. Quits cleanly when asked, or focuses the browser when it opens.
    ///
    /// A window event never comes here: the runtime routes it first, and
    /// each message it becomes is its own update (section 6, rule 6).
    ///
    /// One message, from the runtime (`runtime_app.rs`), and its effects
    /// (ui-layer.md, section 2). Messages the app posts for the next turn
    /// (`App::post`) are returned as one next-turn effect, in order, once it
    /// has run; the runtime queues them itself.
    pub(crate) fn update(
        &mut self,
        mut message: Message,
        cx: &kudelma_ui::Context<'_, Message>,
    ) -> kudelma_ui::Effects<Message> {
        self.check_focus_copy(&message, cx);
        self.read_window(cx);
        self.follow_motion();
        self.read_canvas(cx);
        if !cx.laid_out() && self.reads_layout(&message) {
            return kudelma_ui::Effects::after_draw(message);
        }
        place_targets(&mut message, cx);
        let now = cx.now();
        self.note_turn(&message, now, cx);
        let asked = self.overlays.questions_asked();
        // An output dragged out of the canvas lights the inspector row under
        // the pointer, as a hover there did: the canvas holds the pointer's
        // capture through the drag, so no other element hovers (ui-layer.md,
        // section 9, rule 1), and the row is found in the runtime's layout.
        let drag_row = match &message {
            Message::Canvas(CanvasEvent::AssignDrag { at: Some(at), .. }) => Some(self.inspector_drop_row_at(*at, cx)),
            _ => None,
        };
        self.apply_at(message, now);
        self.views_follow();
        if let Some(row) = drag_row {
            let allowed = !self.session.learn.is_on();
            self.session.gestures.hover_row(row, allowed);
        }
        self.focus_new_question(asked);
        self.sync_part_authors();
        self.follow_update(now, cx);
        // As one batch for the next turn, which the runtime queues itself,
        // so no other thread's message lands between a command's steps and
        // its reply, or a step and its release.
        let posted = std::mem::take(&mut self.posted);
        self.effect(kudelma_ui::Effects::next_turn(posted));
        std::mem::take(&mut self.effects)
    }

    /// Checks the app's copy of focus against the runtime's.
    fn check_focus_copy(&self, message: &Message, cx: &kudelma_ui::Context<'_, Message>) {
        // The copy of focus follows the runtime's; `FocusMoved` is how it
        // catches up, so it may arrive with the two apart. So may
        // `PressedOutside` and `InputKind`, sent beside a press whose
        // focus report comes a turn later; they only count or set a flag,
        // and read no focus.
        if !matches!(
            message,
            Message::FocusMoved(_) | Message::PressedOutside { .. } | Message::InputKind { .. }
        ) {
            debug_assert_eq!(
                self.focus,
                cx.focused().map(crate::canvas::focus_stop),
                "the app's copy of focus drifted"
            );
        }
    }

    /// Reads the canvas's state in this turn, for the accessibility tree.
    fn read_canvas(&mut self, cx: &kudelma_ui::Context<'_, Message>) {
        // Where the canvas is and its open value field, for a screen
        // reader's action that places something, as a tile's menu, and for
        // where the tree says the canvas's focus is (`a11y.rs`).
        self.a11y.canvas = crate::canvas::live_view(crate::canvas::View::Canvas, cx);
        self.a11y.larger = crate::canvas::live_view(crate::canvas::View::Larger, cx);
        self.a11y.typed = crate::canvas::live_typed(self, cx);
        self.a11y.list = crate::canvas::live_list(self, cx).map(|list| (list.control, list.line));
    }

    /// True for a message that reads the runtime's layout: where a part is for
    /// `locate`, and the place of a pointer command's target. It
    /// waits for the draw that lays out a view a live value just rebuilt, so it
    /// never reads a layout half made (section 10, rule 6). A `locate` that
    /// the canvas or the window's named parts answer needs nothing of ours, so
    /// it is answered at once; only one whose answer would come from the
    /// runtime's layout waits. A pointer command waits by the rule `locate`
    /// waits by, before asking for a place, since text a rebuilt view shows has
    /// no place yet.
    fn reads_layout(&self, message: &Message) -> bool {
        match message {
            Message::Located { target, found, .. } => crate::control::waits_for_ours(self, target, found),
            Message::Control(call) => call
                .command
                .pointer_targets()
                .iter()
                .any(|target| crate::control::may_be_ours(target)),
            _ => false,
        }
    }

    /// Counts the update, and takes from its turn the frame, the window's
    /// scale, and the timer that sent `message`.
    fn note_turn(&mut self, message: &Message, now: Instant, cx: &kudelma_ui::Context<'_, Message>) {
        // The canvas syncs with the app after each update (`canvas.rs`).
        self.updates += 1;
        self.timers.set_frame(cx.window().frame);
        // Display sizes and accessibility bounds share the runtime's scale.
        if cx.window().scale != self.window_scale {
            self.window_scale = cx.window().scale;
            self.publish_watch();
        }
        if let Some(timer) = timers::Timer::of(message) {
            self.timers.taken(timer, now);
        }
        if matches!(message, Message::ControlFrame(_)) {
            self.control_frame_asked = false;
        }
    }

    /// Moves the focus to a question that opened in this update. `asked` is
    /// how many had opened before it.
    fn focus_new_question(&mut self, asked: u64) {
        // A question that opened takes the focus to its safe answer, with a
        // ring (ui-layer.md, section 6, rule 4; plan 3.2, row 3b), and so
        // does one that replaced another in this update.
        if self.overlays.questions_asked() != asked
            && let Some(question) = &self.overlays.question
        {
            let answer = question.highlighted_id();
            self.effect(kudelma_ui::Effects::focus(answer));
        }
    }

    /// What runs outside the update follows what it changed.
    fn follow_update(&mut self, now: Instant, cx: &kudelma_ui::Context<'_, Message>) {
        // The timers, the watchers, and the frames a command waits for
        // follow what this update changed.
        self.sync_timers(now);
        self.sync_watchers(&cx.waker());
        if self.control_waiting() && !self.control_frame_asked {
            self.control_frame_asked = true;
            self.effect(kudelma_ui::Effects::after_draw(Message::ControlFrame(now)));
        }
    }

    /// Queues `message` for the next turn, as its own update, after the
    /// messages posted before it (ui-layer.md, section 2, rule 5), through
    /// the next-turn effect `update` returns. For what
    /// the player does through another part: an open menu's Enter, a
    /// screen reader's action, a control command.
    pub(crate) fn post(&mut self, message: Message) {
        self.posted.push(message);
    }
}

#[cfg(test)]
mod tests;
