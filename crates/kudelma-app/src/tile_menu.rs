//! What a tile's menu sends: each item closes the menu, then acts.

use crate::{App, Message};
use kudelma_core::ModuleId;
use std::collections::BTreeSet;

impl App {
    /// Closes the tile's menu, and does what its item asks. A script or a
    /// screen reader may send one with no menu open, which closes nothing.
    pub(crate) fn tile_menu_message(&mut self, message: Message) {
        self.overlays.close_tile_menu();
        match message {
            Message::CloseTileMenu => {}
            Message::GridReset {
                tile,
                widget,
                lane,
                step,
            } => {
                // A menu item is a new action: it ends a step an inspector
                // slider left open, so the reset is a step of its own.
                self.close_slider_gesture();
                // The menu resets the part of the step its grid shows.
                let shows = self.session.data_widgets.shown(tile, widget);
                let edit = step.map_or(kudelma_canvas::GridEdit::ResetAll { lane }, |step| {
                    kudelma_canvas::GridEdit::Reset { lane, step }
                });
                self.grid_edit(tile, widget, &edit, false, shows);
            }
            Message::GridSetValue {
                tile,
                widget,
                lane,
                step,
            } => {
                // A menu item is a new action, as the reset above: the
                // value typed is a step of its own.
                self.close_slider_gesture();
                self.type_on_cell((tile, widget), (lane, step));
            }
            Message::OpenTile(id) => {
                self.open_tile(id);
            }
            Message::MakeSubPatch(id) => {
                self.session.selection.insert(id);
                self.make_subpatch();
            }
            Message::DissolveSubPatch(id) => {
                self.session.selection = BTreeSet::from([id]);
                self.dissolve_subpatch();
            }
            Message::SaveToLibrary(id) => {
                self.save_to_library(ModuleId(id));
            }
            Message::SaveSelectionToLibrary(id) => {
                self.save_from_menu(id);
            }
            Message::Unlink(id) => {
                self.unlink(id);
            }
            Message::MakeSlot { module, role } => {
                self.make_slot(module, &role);
            }
            Message::SwapSlot { slot, to } => {
                self.swap_slot(slot, to);
            }
            Message::DissolveSlot(id) => {
                self.dissolve_slot(id);
            }
            Message::ShowModuleHelp(id) => {
                self.overlays.help = self.tile_help(id);
            }
            Message::OpenLarger { tile, widget } => {
                self.open_larger(self.view_of_tile(tile), tile, widget);
            }
            other => debug_assert!(false, "not a tile menu's: {other:?}"),
        }
    }
}
