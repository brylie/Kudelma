//! What makes a touch safe in learn mode (`docs/design/midi-learn.md`, Making
//! a mapping) and in Pick mode (`docs/design/scene.md`, Picking on the canvas):
//! nothing on screen changes a value, and nothing is silent.
//!
//! The canvas tells of a press or a key as [`CanvasEvent::Learn`]. A menu, a
//! typed value, and a screen reader reach the app by other ways, so
//! [`App::kept_safe`] stops those here, in one place.

use crate::menus::MenuItem;
use crate::surface::WidgetIndex;
use crate::{App, Message, dock, phrases};
use kudelma_canvas::{CanvasEvent, ControlPart, SAFE_HINT, WidgetViewKind};

/// What the status line says of a handle on a face, which moves the knobs of
/// its tile. Pick mode says the same with its own verb.
const KNOBS_INSTEAD: &str = "Arm the knobs on this tile instead.";

/// What the status line says in Pick mode where [`SAFE_HINT`] is learn mode's.
const PICK_SAFE: &str = "Picking is on, so nothing changes here. Escape ends it.";

impl App {
    /// While a touch changes no value, why: the words of the mode that is on.
    pub(crate) fn safe_hint(&self) -> Option<&'static str> {
        let words = if self.session.learn.is_on() {
            SAFE_HINT
        } else {
            PICK_SAFE
        };
        self.touch_is_safe().then_some(words)
    }

    /// A press or a key on a control in learn mode arms its parameter, or says
    /// why it does not. One press cannot say which of two values the player
    /// means, or which of a crossing grid's, so those are armed in the
    /// inspector (midi-learn.md, Making a mapping).
    pub(crate) fn learn_press(&mut self, module: u32, widget: usize) {
        let index = WidgetIndex(widget);
        let target = self.control_target(module, index, ControlPart::Main);
        if target.as_ref().is_some_and(|t| t.kind.is_two_numbers()) {
            self.alerts
                .say("This control has two values. Arm each one in the inspector.".to_string());
        } else if self.control_target(module, index, ControlPart::Level(0)).is_some() {
            self.alerts.say(kudelma_canvas::CROSSING_LEARN_HINT.to_string());
        } else if let Some(target) = target {
            self.arm((target.module.0, target.index));
        } else {
            let tile = self.shown_tile(module);
            let shown = tile.and_then(|tile| tile.panel.widgets.get(widget));
            // A warning, because a screen reader speaks it.
            match shown.map(|widget| &widget.kind) {
                Some(WidgetViewKind::Face(_)) => self.alerts.warn(KNOBS_INSTEAD),
                Some(WidgetViewKind::Grid(_) | WidgetViewKind::Curve(_) | WidgetViewKind::Select { .. }) => {
                    self.alerts.warn(SAFE_HINT);
                }
                _ => {}
            }
        }
    }

    /// True in those modes for an event that would change a value or a pattern,
    /// and says why it does not. Run is the transport, so it works as always.
    pub(crate) fn kept_safe(&mut self, event: &CanvasEvent) -> bool {
        let Some(why) = self.safe_hint() else {
            return false;
        };
        match *event {
            // The edit after it says why.
            CanvasEvent::GridPress { .. } | CanvasEvent::CurvePress { .. } => return true,
            CanvasEvent::SetControl { module, widget, .. } if self.is_run(module, widget) => return false,
            // A list that only changes the view picks as always.
            CanvasEvent::AppListPicked { module, widget, .. } if !self.list_edits(module, widget) => return false,
            _ if !changes_a_value(event) => return false,
            _ => {}
        }
        self.alerts.warn(why);
        true
    }

    /// True for an app list whose pick edits the patch, such as a chord's Root.
    fn list_edits(&self, tile: u32, widget: usize) -> bool {
        let tile = self.shown_tile(tile);
        let shown = tile.and_then(|tile| tile.panel.widgets.get(widget)?.app_list());
        shown.is_some_and(|list| list.edits)
    }

    /// True in those modes for what would change the notes or a phrase in the
    /// dock, and says why it does not. It is open beside the patch, maybe since
    /// before the mode began.
    pub(crate) fn dock_kept_safe(&mut self, message: &dock::Message) -> bool {
        let changes = match message {
            dock::Message::Notes(message) => message.edits(),
            dock::Message::Phrase(message) => phrase_changes(message),
            _ => false,
        };
        let why = self.safe_hint().filter(|_| changes);
        if let Some(why) = why {
            self.alerts.warn(why);
        }
        why.is_some()
    }

    /// In those modes, turns off the `items` that would change a value or a
    /// pattern. Each keeps its place and says why, as every item does that
    /// cannot act now (panels.md, Canvas context menu).
    pub(crate) fn keep_items_safe(&self, items: &mut [MenuItem]) {
        let Some(why) = self.safe_hint() else { return };
        for item in items {
            if (item.message.as_ref()).is_some_and(|message| self.message_changes_a_value(message)) {
                item.message = None;
                item.description = Some(why.to_string());
            }
        }
    }

    /// True for a menu item's message that changes a value or a pattern.
    fn message_changes_a_value(&self, message: &Message) -> bool {
        match *message {
            Message::Canvas(ref event) | Message::Pane(ref event) | Message::Larger(ref event) => {
                changes_a_value(event)
            }
            Message::GridReset { .. } | Message::GridRemoveStep { .. } | Message::CrossingMenu { .. } => true,
            // A scene's Rename opens the same field, for a name.
            Message::GridSetValue { tile, widget, .. } => {
                let tile = self.shown_tile(tile);
                let shown = tile.and_then(|tile| tile.panel.widgets.get(widget));
                !shown.is_some_and(|widget| matches!(widget.kind, WidgetViewKind::Scenes))
            }
            Message::Dock(dock::Message::Phrase(ref phrase)) => phrase_changes(phrase),
            _ => false,
        }
    }
}

/// True for an item of a phrase's menu that changes the phrase, and for the
/// clipboard's answer to one, which can come after the mode began.
fn phrase_changes(message: &phrases::Message) -> bool {
    matches!(
        message,
        phrases::Message::Paste(..) | phrases::Message::Pasted { .. } | phrases::Message::Remove(..)
    )
}

/// True for an event that sets a value, or edits a pattern, a curve, or a
/// phrase.
fn changes_a_value(event: &CanvasEvent) -> bool {
    matches!(
        event,
        CanvasEvent::SetControl { .. }
            | CanvasEvent::SetValue { .. }
            | CanvasEvent::TypedValue { .. }
            | CanvasEvent::TypedPart { .. }
            | CanvasEvent::ResetControl { .. }
            | CanvasEvent::GridEdit { .. }
            | CanvasEvent::CurveEdit { .. }
            | CanvasEvent::AddStep { .. }
            | CanvasEvent::AppListPicked { .. }
            | CanvasEvent::LetterPressed { .. }
    )
}

#[cfg(test)]
mod tests;
