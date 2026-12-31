//! Where the focus goes, and what the app keeps of it: the moves the keys and
//! menus ask for, and the window's word on where it went.

use crate::{App, Message, canvas};

impl App {
    /// Moves the focus, or notes where it went.
    pub(crate) fn focus_message(&mut self, message: Message) {
        match message {
            Message::EnterFields { backwards } => self.enter_fields(backwards),
            Message::MenuTab { back } => {
                if let Some(menu) = self.runtime_menu() {
                    self.close_menu(menu.kind);
                    // After the frame that shows the menu closed: by then
                    // the runtime has given back the focus the menu opened
                    // over, and told the app (`FocusMoved`), so the step
                    // goes on from there.
                    self.effect(kudelma_ui::Effects::after_draw(Message::FocusStep { back }));
                }
            }
            Message::FocusStep { back } => self.step_from_menu(back),
            Message::FocusCanvasPart(id) => self.focus_canvas_part(&id),
            Message::InputKind { key } => {
                self.focus_by_key = key;
                // A pointer press decides from now on, so a stop a key left
                // earlier no longer counts.
                if !key {
                    self.focus_left_by_key = false;
                }
            }
            Message::MenuMove { to } => self.menu_move(to),
            Message::ToolbarFocus(stop) => self.toolbar_focus(stop),
            Message::WindowUnfocused => {
                self.unfocused += 1;
                // Its key comes up elsewhere.
                self.end_held_arrow();
            }
            Message::PressedOutside { canvas, pane } => {
                self.pressed_outside.canvas += u64::from(canvas);
                self.pressed_outside.pane += u64::from(pane);
            }
            Message::CanvasKey(key) => self.canvas_keys.push(key),
            Message::FocusMoved(focus) => self.follow_focus(focus),
            other => debug_assert!(false, "not about the focus: {other:?}"),
        }
    }

    /// Follows the runtime's focus to `focus`, and works out whether the keys
    /// brought it to the canvas.
    fn follow_focus(&mut self, focus: Option<kudelma_ui_core::UiId>) {
        // Focus the keys bring to the canvas from another stop shows
        // the tile's ring: Escape out of the outline or an inspector
        // field, Enter on an outline row (visual-system.md, When each
        // shows). Such a key often drops the focus first, and the
        // canvas takes it a turn later, so a stop left by a key
        // counts. Focus the canvas takes from nothing otherwise
        // follows a shortcut's selection, such as paste or undo
        // after a press, which moves no focus: the press decides.
        let canvas = crate::canvas::canvas_id();
        let from_a_stop = self.focus.as_ref().is_some_and(|old| *old != canvas);
        if focus.as_ref() == Some(&canvas)
            && self.window_now.by_key
            && (from_a_stop || (self.focus.is_none() && self.focus_left_by_key))
        {
            self.focus_by_key = true;
        }
        self.focus_left_by_key = focus.is_none() && from_a_stop && self.window_now.by_key;
        // A press in the pane leaves the canvas as it was, for
        // Escape to go back to. Keys note it as they go.
        let pane = canvas::View::Pane;
        let to_the_pane = self.focus.as_ref() == Some(&canvas) && focus == Some(pane.id());
        if to_the_pane && !self.window_now.by_key && self.a11y.focus_in(pane).is_none() {
            let control = self.a11y.focus_in(canvas::View::Canvas);
            self.session.outline.leave_canvas(control);
        }
        let line_stays = self.line_stays(focus.as_ref());
        self.focus_moved(focus);
        if !self.view_has_focus(pane) {
            self.end_held_arrow();
        }
        if !line_stays {
            self.hint_at_the_pane();
        }
    }
}
