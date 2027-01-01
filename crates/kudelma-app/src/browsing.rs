//! The module browser and the patches browser at work: opening them, and what
//! follows from a choice, such as a new module or probe.

use crate::overlays::Overlay;
use crate::{App, browser, chord_lists, patches, probe_menu, seeds};
use kudelma_core::{InputRef, ModuleDescriptor, ModuleId, OutputRef};
use kudelma_ui_core::Point;
use std::collections::BTreeSet;

impl App {
    /// Opens your patches browser over the library folder, which is read
    /// on a thread (patch-metadata.md, Your patches browser).
    pub(crate) fn open_patches(&mut self) {
        // The folder is made on first use, so a new player's library
        // starts empty rather than missing.
        let Some(folder) = self.library_folder() else {
            if self.rig.store.saved().library_folder().is_none() {
                self.alerts
                    .warn("No library folder: set `library` in the preferences file.".to_string());
            }
            return;
        };
        self.patches_open += 1;
        let (browser, read) = patches::PatchBrowser::open(self.patches_open, folder);
        self.overlays.open(Overlay::Patches(browser));
        self.effect(read);
        let [search, _] = patches::text_fields();
        self.effect(kudelma_ui::Effects::focus(search));
    }

    /// Handles a patches browser message: keep it open, close it, or open
    /// a patch, asking about unsaved changes first.
    pub(crate) fn patches_message(&mut self, message: patches::Message) {
        let Some(open) = self.overlays.patches_mut() else {
            return;
        };
        let (outcome, effects) = open.update(message);
        self.effect(effects);
        match outcome {
            patches::Outcome::Stay => {}
            patches::Outcome::Close => self.overlays.close_patches(),
            patches::Outcome::Open(path) => {
                self.overlays.close_patches();
                self.open_path(&path);
            }
        }
    }

    /// Handles a browser message: keep it open, close it, or add a module.
    pub(crate) fn browser_message(&mut self, message: browser::Message) {
        // The folder's items serve the slots' Swap lists too.
        if let browser::Message::Library(items) = &message {
            self.library = items.clone();
        }
        let Some(open) = self.overlays.browser_mut() else {
            return;
        };
        let cable = open.cable();
        // Items asked for by a browser that closed since: this one lists
        // only modules that fit its cable.
        if cable.is_some() && matches!(message, browser::Message::Library(_)) {
            return;
        }
        let (outcome, effects) = open.update(message);
        self.effect(effects);
        match outcome {
            browser::Outcome::Stay => {}
            browser::Outcome::Close => self.overlays.close_browser(),
            browser::Outcome::Add(descriptor, kudelma_canvas::BrowserPlacement::Pointer(world))
                if let Some(input) = cable =>
            {
                self.overlays.close_browser();
                self.insert_new(descriptor, input, world);
            }
            browser::Outcome::Add(descriptor, placement) => {
                self.overlays.close_browser();
                self.add_module(descriptor, placement);
            }
            browser::Outcome::Insert {
                item,
                linked,
                placement,
            } => {
                self.overlays.close_browser();
                self.insert_library_item(&item, linked, placement);
            }
            browser::Outcome::AddSlot(role, placement) => {
                self.overlays.close_browser();
                self.add_empty_slot(role, placement);
            }
            browser::Outcome::InsertBuiltin(builtin, placement) => {
                self.overlays.close_browser();
                self.insert_builtin(builtin, placement);
            }
        }
    }

    /// Starts reading the library folder for the open browser's list of
    /// sub-patches (sub-patches.md, Library). With no folder, the list
    /// holds modules only.
    pub(crate) fn read_library_for_browser(&mut self) {
        // A browser for a cable lists only modules that fit it.
        if self.overlays.browser().is_none_or(|open| open.cable().is_some()) {
            return;
        }
        if let Some(folder) = self.rig.store.saved().library_folder() {
            self.effect(browser::read_library(folder));
        }
    }

    /// Adds a module with its top-left corner at a world point and selects
    /// it, as one undo step.
    pub(crate) fn add_module(
        &mut self,
        descriptor: &'static ModuleDescriptor,
        placement: impl Into<kudelma_canvas::BrowserPlacement>,
    ) {
        let placement = placement.into();
        self.close_slider_gesture();
        if let Some(why) = self.refuses(descriptor) {
            self.alerts.warn(why.to_string());
            return;
        }
        // Its built-in wavetables, counted before it is added
        // (wavetables.md, rule 28).
        if let Some(why) = self.module_past(descriptor) {
            self.alerts.warn(format!("Cannot add {}: {why}", descriptor.name));
            return;
        }
        // Inside a sub-patch, a Sub-patch Input or Output is a port of it.
        if self.add_port_tile(&descriptor.kind(), placement) {
            return;
        }
        self.edit(|app| match app.session.new_module(descriptor) {
            Ok(id) => {
                // A second copy of a seeded module starts on a seed of its own.
                seeds::fresh_seeds(&mut app.session.controller, &[id]);
                chord_lists::first_chord(&mut app.session.controller, id);
                app.commit_added_tile(id, placement);
            }
            Err(e) => app.alerts.warn(format!("Could not add {}: {e}", descriptor.name)),
        });
    }

    /// Adds a scope or a meter fed by `output`, beside `world`, and selects
    /// it. The module and its cable are one undo step.
    pub(crate) fn add_probe(&mut self, probe: probe_menu::Probe, output: kudelma_canvas::PortRef, world: Point) {
        let Some(descriptor) = self.modules.iter().copied().find(|d| d.id == probe.id()) else {
            self.alerts
                .warn(format!("Cannot {}: no module `{}`", probe.verb(), probe.id()));
            return;
        };
        let corner = probe_menu::beside(world);
        let source = OutputRef {
            module: ModuleId(output.module),
            port: output.index,
        };
        // The output may be gone: the control channel can remove its module
        // while the menu is open.
        let exists = self
            .session
            .controller
            .graph()
            .node(source.module)
            .is_some_and(|node| source.port < node.descriptor.outputs.len());
        if !exists {
            self.alerts.warn(format!("Cannot {}: the output is gone", probe.verb()));
            return;
        }
        self.close_slider_gesture();
        self.session.step_name = Some(probe.verb().to_string());
        self.edit(|app| {
            let id = match app.session.new_module(descriptor) {
                Ok(id) => id,
                Err(e) => {
                    app.alerts.warn(format!("Cannot {}: {e}", probe.verb()));
                    return;
                }
            };
            if let Err(e) = app.session.controller.connect(source, InputRef { module: id, port: 0 }) {
                // A probe that is not connected shows nothing: take it back,
                // so the edit makes no step.
                let _ = app.session.controller.remove_module(id);
                app.commit();
                app.alerts.warn(format!("Cannot {}: {e}", probe.verb()));
                return;
            }
            app.session.positions.insert(id.0, (corner.x, corner.y));
            app.session.selection = BTreeSet::from([id.0]);
            app.commit();
            app.move_to_free_place(&[id.0], None);
        });
        // `record` clears it, but an edit inside a gesture does not record.
        self.session.step_name = None;
    }
}
