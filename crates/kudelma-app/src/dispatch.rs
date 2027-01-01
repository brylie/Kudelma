//! Handing one message to its workflow, between the checks before it and the work
//! after it ([`App::update`] says the whole order).

use crate::input_owner::InputOwner;
use crate::{
    App, FileAction, Message, browser, control, help, licence_chooser, overlays, patches, probe_menu, scene, settings,
    surface,
};
use kudelma_canvas::CanvasEvent;
use kudelma_core::MidiEvent;
use kudelma_ui_core::Point;
use std::time::Instant;

/// What was open over the canvas before a message ran, and who had the input,
/// so the focus can follow what the message opened or closed.
struct LayersBefore {
    browser: bool,
    help: bool,
    chooser: bool,
    preferences: bool,
    owner: InputOwner,
}

impl App {
    /// Applies one message. Its effects collect in `self.effects`.
    pub(crate) fn apply(&mut self, message: Message) {
        self.apply_at(message, self.clock.now());
    }

    /// Applies one message at the time given by the runtime.
    pub(crate) fn apply_at(&mut self, message: Message, now: Instant) {
        self.alerts.unasked = message.is_background() || self.window_now.repeat;
        self.apply_message(message, now);
        self.say_growth();
        self.alerts.unasked = false;
    }

    /// [`App::apply_at`], between marking where the message came from.
    fn apply_message(&mut self, message: Message, now: Instant) {
        // First, before anything can return: a watcher's message is taken.
        // A reading queued from an engine that a new patch, New, or a device
        // change replaced is for another patch: a meter's peak would latch
        // a clip on the new one. The ledger knows which engine sent it
        // (panels.md, Clip on a meter).
        if !self.watched_message_taken(&message) {
            return;
        }
        let cause = message.class().frame;
        kudelma_canvas::stats::request_frame(cause);
        if self.overlays.question.is_some() && !message.allowed_during_question() {
            return;
        }
        // A covered text field changes nothing (`Message::field_view`).
        if message.field_view().is_some_and(|view| view != self.overlays.owner()) {
            return;
        }
        // A field can go with the view, so any input while one has focus asks
        // again. Live readings and frames do not change what the view holds.
        // The accessibility layer's own messages change no view either. If
        // they asked, the answer would ask for a rebuild, and the rebuild's
        // answer would ask again, for as long as a field has focus.
        // A mode change the engine's full queue refused goes again now.
        self.send_pending_safety();
        if !message.keeps_patch() {
            // It may have changed the patch: autosave looks again.
            self.session.document.may_have_changed();
        }
        let before = self.layers_now();
        self.handle(message, now);
        self.leave_gone_midi_range(cause);
        self.run_pending_shortcut();
        self.settle_engine();
        if self.quit && !self.quit_waits() {
            self.quit_now();
        } else {
            self.follow_layers(&before);
        }
    }

    /// What is open over the canvas now.
    fn layers_now(&self) -> LayersBefore {
        LayersBefore {
            browser: self.overlays.browser().is_some(),
            help: self.overlays.help.is_some(),
            chooser: self.overlays.chooser.is_some(),
            preferences: self.overlays.preferences().is_some(),
            owner: self.input_owner(),
        }
    }

    /// Hands `message` to the handler of its workflow. A group of messages
    /// that share a workflow goes to one handler, which matches its own.
    ///
    /// No wildcard, on purpose: a new message does not build until it has a
    /// handler here.
    fn handle(&mut self, message: Message, now: Instant) {
        match message {
            message @ Message::Key(_) => self.key_message(&message, now),
            message @ (Message::CloseTileMenu
            | Message::GridReset { .. }
            | Message::GridSetValue { .. }
            | Message::OpenTile(_)
            | Message::OpenLarger { .. }
            | Message::MakeSubPatch(_)
            | Message::DissolveSubPatch(_)
            | Message::SaveToLibrary(_)
            | Message::SaveSelectionToLibrary(_)
            | Message::Unlink(_)
            | Message::MakeSlot { .. }
            | Message::SwapSlot { .. }
            | Message::DissolveSlot(_)
            | Message::ShowModuleHelp(_)) => self.tile_menu_message(message),
            message @ (Message::ShowHelp
            | Message::ShowShortcuts
            | Message::CloseHelp
            | Message::HelpExample
            | Message::HelpLink(_)) => self.help_message(message),
            message @ (Message::FocusMoved(_)
            | Message::FocusStep { .. }
            | Message::FocusCanvasPart(_)
            | Message::InputKind { .. }
            | Message::EnterFields { .. }
            | Message::MenuTab { .. }
            | Message::MenuMove { .. }
            | Message::ToolbarFocus(_)
            | Message::WindowUnfocused
            | Message::PressedOutside { .. }
            | Message::CanvasKey(_)) => self.focus_message(message),
            message @ (Message::Tick
            | Message::LiveFrame
            | Message::Autosave
            | Message::ReadingDone
            | Message::ChoiceWords
            | Message::MidiGhosts
            | Message::MidiPoll
            | Message::Midi
            | Message::AudioPoll
            | Message::Audio(_)
            | Message::InputAudio(_)
            | Message::Meters(_)
            | Message::Telemetry(_)
            | Message::Lights(_)) => self.reading_message(message),
            message @ (Message::Measure(_) | Message::Animate(_) | Message::Frame(_) | Message::BenchDone) => {
                self.measure_message(message);
            }
            message @ (Message::Control(_)
            | Message::ControlReply
            | Message::ControlFrame(_)
            | Message::Located { .. }
            | Message::Captured { .. }) => self.control_message(message),
            Message::Browser(message) => self.browser_message(message),
            Message::Patches(message) => self.patches_message(message),
            Message::Question(message) => {
                self.question_message(message);
            }
            Message::File(FileAction::Browse) => self.open_patches(),
            Message::File(action) => self.file_action(action),
            Message::OutlineKey { key, command } => self.outline_panel_key_pressed(key, command, now),
            Message::Canvas(event) => self.canvas_message(event),
            Message::Pane(event) => self.pane_event(event),
            Message::Larger(event) => self.larger_event(event),
            Message::StartWatching => self.watching = true,
            Message::RetryCommit(generation) => self.retry_commit(generation),
            Message::SendGrid => self.send_grid(),
            Message::Matrix(event) => self.matrix_message(event),
            Message::Graphics(graphics) => self.graphics(graphics),
            message @ (Message::FieldPasteRefused
            | Message::FieldCopyRefused
            | Message::ClipboardWritten { .. }
            | Message::Pasted { .. }) => self.clipboard_message(message),
            Message::Inspector(message) => self.inspector_message(message),
            Message::A11y(event) => self.a11y_event(event),
            Message::Dialog(answer) => self.dialog_answered(answer),
            Message::AskRecovery => self.ask_recovery(),
            Message::AudioData(message) => self.audio_data_message(message),
            Message::Tuning(message) => self.tuning_message(message),
            Message::AudioChecked(id) => self.audio_checked(id),
            Message::AudioLooked(id, found) => self.audio_looked(id, found),
            Message::AudioCheckLimit(id) => self.audio_check_limit(id),
            Message::AudioMade(id, made) => self.audio_made(id, &made),
            Message::Dock(message) => self.dock_message(message),
            Message::ResetClip(id) => self.reset_clips(id),
            Message::GridRemoveStep { tile, widget, step } => self.remove_chord_step(tile, widget, step),
            Message::CrossingMenu {
                tile,
                widget,
                cell,
                item,
            } => self.crossing_menu(tile, widget, cell, item),
            Message::SceneMenu { tile, scene, item } => self.scene_menu(tile, scene, item),
            Message::ResetCounts(id) => self.reset_counts(id),
            Message::OpenLevel(level) => self.show_level(&level),
            Message::OpenJoin(id) => self.open_join_on(id),
            Message::Insert(item) => self.insert_on_cable(item),
            Message::Mode(message) => self.mode_message(message),
            Message::CablePort { start, port } => self.pick_cable_port(start, port),
            Message::Preferences(message) => self.preferences(message),
            Message::OutlineRow(id) => self.outline_select(&id),
            Message::JumpChoice(index) => self.choose_jump(index),
            Message::DismissJump => self.session.outline.close_jump(),
            Message::PatchInfo(message) => self.patch_info_message(message),
            Message::Licence(message) => self.licence_message(message),
            // From the runtime this comes as `recent::Message::Open`, which
            // knows the key from the pointer (`runtime_app.rs`); from a
            // script or a test it opens as the pointer would.
            Message::OpenRecent => self.recent_message(crate::recent::Message::Open { by_keys: false }),
            Message::BarMenu(message) => self.bar_menu_message(message),
            Message::Recent(message) => self.recent_message(message),
            Message::FileDropped(path) => self.file_dropped(path),
            Message::DropsDone => self.drops_done(),
            Message::ProbeMenu(message) => self.probe_menu_message(message),
            Message::AddProbe { probe, output, world } => self.add_probe(probe, output, world),
            Message::CloseLarger => self.close_larger(),
            Message::LargerWidget { back } => self.focus_larger_widget(back),
            Message::LargerLane(lane) => self.pick_larger_lane(lane),
            Message::RowDrag(row, phase, at) => self.row_drag(row, phase, at),
            Message::TogglePane => self.toggle_pane(),
            Message::ToggleSidebar => self.toggle_sidebar(),
            Message::EnterPane { back } => {
                self.enter_pane(back);
            }
            Message::LeavePane => self.leave_pane(),
            Message::PaneMenu(message) => self.pane_menu_message(message),
            Message::PanelEdit(message) => self.edit_message(message),
            Message::SliderReleased => self.close_slider_gesture(),
            Message::Undo => self.undo(),
            Message::Redo => self.redo(),
            Message::OpenBrowser => self.browser_key += 1,
            Message::Panic => self.panic(),
            // The faces' bands and the watchers follow the new setting at
            // once (preferences.md, Reduced motion).
            Message::SystemMotion => self.refresh_values(),
            // The update read the new contrast, and the canvas's draw key
            // holds its style, so the next frame draws with it; it read the
            // window's scale too; and `quit_waits` looks at the time.
            Message::SystemContrast | Message::WindowRescaled | Message::QuitLimit => {}
            Message::ToolbarMeasured(width) => self.toolbar_width = Some(width),
            Message::DismissError(cause) => self.alerts.dismiss(cause),
            Message::HoldNote => self.hold_note(),
            Message::Learn(message) => self.learn_message(message),
            Message::Modulation(message) => self.modulation_message(message),
        }
    }

    /// What the canvas reports. A paste asks the clipboard for its text first.
    fn canvas_message(&mut self, event: CanvasEvent) {
        match event {
            CanvasEvent::Paste { world } => {
                let generation = self.generation;
                self.effect(kudelma_ui::Effects::clipboard_read(move |text| Message::Pasted {
                    world,
                    text,
                    generation,
                }));
            }
            // The library folder is read for the browser's list as it opens.
            event @ CanvasEvent::OpenBrowser { .. } => {
                self.canvas_event(event);
                self.read_library_for_browser();
            }
            event => self.canvas_event(event),
        }
    }

    /// What the system clipboard answered: a refusal to say, the end of a
    /// write, or the text of a paste.
    fn clipboard_message(&mut self, message: Message) {
        match message {
            Message::FieldPasteRefused => self.alerts.warn(crate::clipboard::COULD_NOT_READ.to_string()),
            Message::FieldCopyRefused => self.alerts.warn(crate::clipboard_write::COULD_NOT_WRITE.to_string()),
            Message::ClipboardWritten { request, written } => self.clipboard_written(request, written),
            Message::Pasted {
                world,
                text,
                generation,
            } => self.pasted(world, text, generation),
            other => debug_assert!(false, "not the clipboard's: {other:?}"),
        }
    }

    /// The control channel's commands, and the answers they wait for.
    fn control_message(&mut self, message: Message) {
        match message {
            Message::Control(call) => self.control(call),
            Message::ControlReply => self.control_reply(),
            Message::ControlFrame(now) => self.control_frame(now),
            Message::Located {
                call,
                target,
                found,
                then,
            } => self.located(call, &target, &found, then),
            Message::Captured {
                call,
                path,
                area,
                image,
            } => {
                self.captured(&call, &path, area, image);
            }
            other => debug_assert!(false, "not the control channel's: {other:?}"),
        }
    }

    /// The engine of `generation` drained its queue: a waiting commit goes
    /// again, unless another engine has taken its place.
    fn retry_commit(&mut self, generation: u64) {
        if generation == self.generation {
            self.retry_waiting_sends();
        }
    }

    /// Resets the clip light and peak hold of each meter on a module.
    fn reset_clips(&mut self, id: u32) {
        let id = surface::part_tile(&self.session.hierarchy, id);
        let meters = scene::meter_targets(&self.session.controller, &self.session.hierarchy, &[id]);
        for (meter, _) in meters {
            self.reset_clip(meter, true);
        }
    }

    /// Adds the probe picked in the probe menu, and closes the menu.
    fn probe_menu_message(&mut self, message: probe_menu::Message) {
        let Some(menu) = self.overlays.take_probe_menu() else {
            return;
        };
        match message {
            probe_menu::Message::Pick(probe) => self.add_probe(probe, menu.output, menu.world),
            probe_menu::Message::Insert => {
                if let Some(input) = menu.input {
                    self.open_insert_browser(input, Some(menu.world));
                }
            }
            probe_menu::Message::Close => {}
        }
    }

    /// Holds the test note, or lets it go.
    fn hold_note(&mut self) {
        if let Some(midi) = &self.session.engine.midi {
            self.session.engine.holding.toggle();
            kudelma_host_desktop::send_midi(
                midi,
                if self.session.engine.holding {
                    MidiEvent::note_on(0, 0, 57, 100)
                } else {
                    MidiEvent::note_off(0, 0, 57)
                },
            );
        }
    }

    /// The clipboard's text for a paste asked for at `world`.
    fn pasted(&mut self, world: Point, text: kudelma_ui::ClipboardText, generation: u64) {
        // The paste was for a patch that is no longer open.
        if generation == self.generation {
            self.paste(world, text);
        }
    }

    /// Leaves a mapping's range pair that went with the message.
    fn leave_gone_midi_range(&mut self, cause: kudelma_canvas::stats::FrameCause) {
        // A range editor can disappear before the window's focus answer:
        // that is leaving the pair, which commits it (Brylie, 2026-11-25).
        if !cause.is_live()
            && self.midi_range_fields().is_none()
            && let Some(param) = self.session.learn.range_draft_param()
        {
            self.leave_midi_range(param);
        }
    }

    /// Runs a shortcut on the patch, unless a text field has the keys.
    fn run_pending_shortcut(&mut self) {
        // A shortcut on the patch runs in its key's own turn unless a text
        // field has the keys, so Cmd+Z or Cmd+D right after a click into a
        // field leaves the patch alone (ui-layer.md, section 6, rule 6,
        // step 6; window_now.rs, shortcut.rs).
        if let Some(shortcut) = self.pending_shortcut.take()
            && self.focused_field_now().is_none()
        {
            self.run_shortcut(shortcut);
        }
    }

    /// Runs the idle engine, and moves on what waits for it: a commit, a
    /// save, a check of an audio file, and audio for a data slot.
    fn settle_engine(&mut self) {
        self.drain_idle_engine();
        // An idle engine drains commands here, so no watcher is needed.
        while self.session.engine.stream.idle_mut().is_some() && self.room_may_be_free() {
            self.retry_waiting_sends();
            self.drain_idle_engine();
        }
        self.pump_saves();
        self.pump_checks();
        self.pump_audio();
        while self.session.engine.stream.idle_mut().is_some() && self.audio_can_retry() {
            self.pump_audio();
            self.drain_idle_engine();
        }
    }

    /// Ends the run cleanly.
    fn quit_now(&mut self) {
        // Stop audio now, with a fade so it does not click, so a
        // recording is closed before the process ends, and leave no
        // control socket behind.
        self.stop_audio();
        control::close(&self.control);
        // A clean exit: the recovery folder goes (autosave.md, Clean exit).
        self.run_files.finish();
        self.effect(kudelma_ui::Effects::quit());
    }

    /// Moves the focus to what the message opened, or back from what it
    /// closed. The first change found, in this order, decides.
    fn follow_layers(&mut self, before: &LayersBefore) {
        if !before.help && self.overlays.help.is_some() {
            self.help_opened(before.owner);
        } else if before.help && self.overlays.help.is_none() {
            self.help_closed();
        } else if !before.chooser && self.overlays.chooser.is_some() {
            self.chooser_opened();
        } else if before.chooser && self.overlays.chooser.is_none() {
            self.chooser_closed();
        } else if !before.preferences && self.overlays.preferences().is_some() {
            // Preferences opens with the focus on Close, with a ring only
            // when it was opened from the keyboard (preferences.md, Keys and
            // focus; section 6, rule 4). Closing it gives back what had the
            // focus, as the runtime does when the input layer drops.
            self.effect(kudelma_ui::Effects::focus_as_input(settings::panel::close_id()));
        } else if !before.browser && self.overlays.browser().is_some() {
            self.effect(kudelma_ui::Effects::focus(browser::search_id()));
        }
    }

    /// Help opened over the view of `owner`: it takes the focus, and keeps
    /// the field that had it, to give it back.
    fn help_opened(&mut self, owner: InputOwner) {
        if matches!(
            owner,
            InputOwner::Browser | InputOwner::Patches | InputOwner::Chooser | InputOwner::Preferences
        ) {
            self.overlays.help_focus = self.focus.clone();
            if self.overlays.help_focus.is_some() {
                self.effect(kudelma_ui::Effects::unfocus());
            }
        }
        // Then the focus goes to Close, with a ring only when help was
        // opened from the keyboard (help-pages.md; section 6, rule 4).
        // After the unfocus, which would drop it.
        self.effect(kudelma_ui::Effects::focus_as_input(help::Help::first_stop()));
    }

    /// Help closed: the focus goes back to the view under it.
    fn help_closed(&mut self) {
        let owner = self.input_owner();
        let field = self
            .overlays
            .help_focus
            .take()
            .filter(|field| match owner {
                InputOwner::Browser => *field == browser::search_id(),
                InputOwner::Patches => patches::text_fields().contains(field),
                InputOwner::Chooser => self.chooser_stops().contains(field),
                // Help over Preferences gives the focus back to the
                // part that had it, if it is still a stop there.
                InputOwner::Preferences => self.preferences_stops().contains(field),
                _ => false,
            })
            .or_else(|| (owner == InputOwner::Browser).then(browser::search_id))
            .or_else(|| self.overlays.chooser.as_ref().map(licence_chooser::Chooser::first_stop))
            .or_else(|| (owner == InputOwner::Preferences).then(settings::panel::close_id));
        if let Some(field) = field {
            self.effect(kudelma_ui::Effects::focus(field));
        } else if self
            .focus
            .as_ref()
            .is_some_and(|part| part.is_under(&overlays::access::help_id()))
        {
            self.effect(kudelma_ui::Effects::unfocus());
        }
    }
}
