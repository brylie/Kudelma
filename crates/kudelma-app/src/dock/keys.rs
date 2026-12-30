//! Which keys the dock lets go on to the rest of the app, while it or a part
//! in it has the focus (note-editor.md, Acceptance criteria: none of its keys
//! reaches the canvas).

use crate::App;
use kudelma_ui_core::{Key, KeyEvent};

/// The letters that act on the whole window with the shortcut key held: undo
/// and redo, save, open, new, Preferences, help, the sidebar, and quit.
const WINDOW: &[char] = &['z', 'y', 's', 'o', 'n', ',', '/', 'i', 'q', 'w'];

impl App {
    /// True when the dock keeps `key`, which no part of it used. A tile can be
    /// selected on the canvas while the dock has the focus, so a Delete that
    /// went on would take a module out of the patch.
    pub(crate) fn dock_keeps(&self, key: &KeyEvent) -> bool {
        self.dock_has_focus() && !goes_on(key)
    }

    /// Escape on a part of the dock that did not use it: what is typed in a
    /// number field goes, and its box is back, or learn mode or Pick ends.
    pub(crate) fn dock_escape(&self, key: &KeyEvent) -> Vec<crate::Message> {
        let escape = matches!(key, KeyEvent::Pressed { key: Key::Escape, .. });
        let forget = super::Message::Notes(super::notes::Message::Forget);
        if escape && self.field_draft().is_some() {
            vec![crate::Message::Dock(forget)]
        } else if escape && self.touch_is_safe() {
            vec![crate::Message::Dock(super::Message::Leave)]
        } else {
            Vec::new()
        }
    }
}

/// True for a key that acts on the whole window: a release, the keys that move
/// from region to region, and [`WINDOW`]'s shortcuts.
fn goes_on(key: &KeyEvent) -> bool {
    let KeyEvent::Pressed { key, modifiers, .. } = key else {
        return true;
    };
    match key {
        Key::Tab | Key::F1 | Key::F6 | Key::F10 | Key::Modifier => true,
        Key::Character(letter) => modifiers.shortcut() && WINDOW.contains(&letter.to_ascii_lowercase()),
        _ => false,
    }
}
