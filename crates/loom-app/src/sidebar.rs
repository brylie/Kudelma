//! The sidebar: the right column, with its tabs Inspector, Matrix, and
//! Outline, which the player opens and closes (visual-system.md, The
//! sidebar).
//!
//! While it is closed the column is not laid out, none of its parts is a
//! focus stop, and Ctrl+Tab passes it by. A command aimed at one of its
//! parts, such as O for the Outline, opens it first.

use crate::App;
use loom_ui::Effects;
use loom_ui_core::UiId;

/// The Sidebar button at the right end of the toolbar.
pub(crate) fn button_id() -> UiId {
    crate::toolbar::toolbar_id().with("sidebar")
}

/// True when `id` is a part of the sidebar: its tabs, its tab panel, or a
/// panel in it.
pub(crate) fn holds(id: &UiId) -> bool {
    [
        crate::tabs::tabs_id(),
        crate::tabs::content_id(),
        crate::inspector::panel::inspector_id(),
        crate::matrix::panel::matrix_id(),
        crate::outline::tree_id(),
        crate::outline::jump_id(),
    ]
    .iter()
    .any(|panel| id.is_under(panel))
}

impl App {
    /// Opens the sidebar, or closes it: the Sidebar button, View › Sidebar,
    /// and Cmd+I or Ctrl+I. Closing it while the focus is in it puts the
    /// focus on the Sidebar button, as closing the Panel pane puts it on
    /// View, so the keys never stay on a part that is gone.
    pub(crate) fn toggle_sidebar(&mut self) {
        if self.sidebar_open {
            self.close_sidebar();
        } else {
            self.sidebar_open = true;
        }
    }

    /// Opens the sidebar, for a command aimed at one of its parts.
    pub(crate) fn open_sidebar(&mut self) {
        self.sidebar_open = true;
    }

    /// Closes the sidebar. What it held lets go: the jump list closes, and
    /// the focus leaves it.
    fn close_sidebar(&mut self) {
        self.sidebar_open = false;
        self.session.outline.close_jump();
        self.session.outline.active = false;
        self.session.outline.inspector_action = None;
        if self.focus.as_ref().is_some_and(holds) {
            self.effect(Effects::focus_as_input(button_id()));
        }
    }
}

#[cfg(test)]
mod tests;
