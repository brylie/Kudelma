//! A key the canvas did not take, in the one order the app asks who wants it.

use crate::input_owner::InputOwner;
use crate::{App, FileAction, Message, menus, shortcut};
use kudelma_ui_core::{Key, KeyEvent, Modifiers};
use std::time::Instant;

impl App {
    /// Gives a [`Message::Key`] to the first of these that takes it: the
    /// navigation keys, an open menu, Your patches, Tab between fields, a
    /// clipboard shortcut, the open overlay, Escape, a shortcut, and M.
    pub(crate) fn key_message(&mut self, message: &Message, now: Instant) {
        let Message::Key(event) = message else {
            return;
        };
        if self.navigation_key(event, now) {
            return;
        }
        // An open menu has its own keys (`menus.rs`): Enter sends what its item sends.
        if menus::is_menu_key(event) && matches!(self.input_owner(), InputOwner::ProbeMenu | InputOwner::TileMenu) {
            self.menu_key(event);
            return;
        }
        if self.opens_patches(event) {
            self.open_patches();
            return;
        }
        if let Some(back) = self.tab_step(event) {
            // The field with the keys, as the runtime has it in this
            // turn (window_now.rs).
            let from = self.focused_field_now().cloned();
            self.tab_between_fields(from.as_ref(), back);
            return;
        }
        if let Some(letter) = self.clipboard_key(message) {
            self.pending_shortcut = shortcut::Shortcut::clipboard(letter);
            return;
        }
        if self.input_owner() != InputOwner::Canvas {
            self.overlay_key(event);
            return;
        }
        let KeyEvent::Pressed {
            key, modifiers, repeat, ..
        } = event
        else {
            return;
        };
        if *key == Key::Escape && self.escape_key(*modifiers, *repeat) {
            return;
        }
        if modifiers.shortcut() {
            self.shortcut_key(*key, *modifiers);
        } else if modifiers.none()
            && !repeat
            && self.part_focus().is_none()
            && matches!(key, Key::Character(c) if c.eq_ignore_ascii_case(&'m'))
        {
            self.choose_map(None);
        }
    }

    /// True for Cmd+Shift+O or Ctrl+Shift+O with nothing open over the
    /// canvas, which opens Your patches.
    fn opens_patches(&self, event: &KeyEvent) -> bool {
        matches!(event, KeyEvent::Pressed { key, modifiers, .. }
            if modifiers.shortcut()
                && modifiers.shift
                && matches!(key, Key::Character(c) if c.eq_ignore_ascii_case(&'o'))
                && self.no_overlay())
    }

    /// The way Tab goes between the fields of the open view, true for back,
    /// or `None` for another key and for a view with no fields.
    fn tab_step(&self, event: &KeyEvent) -> Option<bool> {
        match event {
            KeyEvent::Pressed {
                key: Key::Tab,
                modifiers,
                ..
            } if !modifiers.shortcut() && !modifiers.control && !modifiers.alt && !self.tab_fields().is_empty() => {
                Some(modifiers.shift)
            }
            _ => None,
        }
    }

    /// Escape on the canvas: ends a safe touch, goes up one level, or
    /// cancels what waits. False when none of them is there to end.
    fn escape_key(&mut self, modifiers: Modifiers, repeat: bool) -> bool {
        if self.touch_is_safe() {
            self.end_safe_touch();
        } else if self.no_overlay() && !self.session.level.is_root() {
            // Escape with nothing else using it goes up one level
            // (sub-patches.md, Make, open, and dissolve): the canvas took it
            // first for a drag, pinned lines, control focus, or a selection.
            self.go_up();
        } else if !repeat && modifiers.none() && self.no_overlay() && !self.has_draft() {
            // The last thing that an Escape does (module-data.md, Escape). A held key
            // does not get here, so one long press does not go up and then cancel.
            self.cancel_waiting();
        } else {
            return false;
        }
        true
    }

    /// A key with Cmd or Ctrl held, with nothing open over the canvas.
    fn shortcut_key(&mut self, key: Key, modifiers: Modifiers) {
        // Ctrl+Z or Cmd+Z undoes; adding Shift redoes. Ctrl+Y also
        // redoes, except on macOS.
        let letter = match key {
            Key::Character(c) => Some(c.to_ascii_lowercase()),
            _ => None,
        };
        match (key, letter) {
            // Undo, redo, and the shortcuts on the selection wait for
            // a focus check: a text field being edited keeps them
            // (undo.md, Gestures; shortcut.rs).
            (_, Some('z')) if modifiers.shift => self.pending_shortcut = Some(shortcut::Shortcut::Redo),
            (_, Some('z')) => self.pending_shortcut = Some(shortcut::Shortcut::Undo),
            (_, Some('n')) => self.file_action(FileAction::New),
            (_, Some('o')) => self.file_action(FileAction::Open),
            (_, Some('s')) if modifiers.shift => self.file_action(FileAction::SaveAs),
            (_, Some('s')) => self.file_action(FileAction::Save),
            (_, Some('y')) if !cfg!(target_os = "macos") => self.pending_shortcut = Some(shortcut::Shortcut::Redo),
            // Cmd+, or Ctrl+, with no Shift: on a French layout,
            // Shift with the comma key types `?`, which is the help
            // key (ui-layer.md, section 6, rule 13).
            (_, Some(',')) if !modifiers.shift => self.toggle_preferences(),
            // Cmd+I or Ctrl+I opens or closes the sidebar: a
            // letter, so no fn key is needed (visual-system.md,
            // The sidebar).
            (_, Some('i')) if !modifiers.shift => self.toggle_sidebar(),
            // Ctrl+G makes a sub-patch; with Shift it dissolves one.
            (_, Some('g')) if modifiers.shift => self.pending_shortcut = Some(shortcut::Shortcut::DissolveSubpatch),
            (_, Some('g')) => self.pending_shortcut = Some(shortcut::Shortcut::MakeSubpatch),
            // Ctrl+Enter or Cmd+Enter opens the selected sub-patch.
            (Key::Enter, _) => self.pending_shortcut = Some(shortcut::Shortcut::OpenSelected),
            _ => {}
        }
    }
}
