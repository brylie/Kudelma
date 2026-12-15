//! A number's step buttons (panel-widgets.md, Number): a press on − or +
//! steps the value by one, and a held press repeats after
//! [`ARROW_WAIT`] at the scroll step, as the step grid's scrollbar arrows
//! do. The whole hold is one gesture, so one undo step. A button at its end
//! of the range takes no press.

use super::*;
use crate::controls::{StepButton, step_button_at};

/// How many whole steps Page Up and Page Down move a number with step
/// buttons (panel-widgets.md, Number).
pub(crate) const PAGE_STEPS: f32 = 4.0;

/// A held step button.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct StepPress {
    /// The number's module.
    pub module: u32,
    /// The number's widget.
    pub widget: usize,
    /// Which button is held.
    pub button: StepButton,
    /// The value's position after the last step, from 0 to 1. The canvas
    /// keeps it, so a repeat steps from where the last one left the value
    /// before the app shows it.
    pub position: f32,
    /// When the press next repeats, or `None` once it reaches its end.
    pub due: Option<Instant>,
}

impl CanvasModel<'_> {
    /// The step button of `widget` on `module` under `world`, if it is a
    /// number with step buttons.
    pub(super) fn step_button_under(&self, module: u32, widget: usize, world: Point) -> Option<StepButton> {
        if !matches!(
            self.widget_kind(module, widget),
            Some(WidgetViewKind::Number { buttons: true, .. })
        ) {
            return None;
        }
        let rect = self.scene.module(module)?.widget_bounds(widget)?;
        step_button_at(rect, world, self.style)
    }

    /// A press on a step button: it steps once at once, then repeats while
    /// held. A button at its end of the range takes no press.
    pub(super) fn press_step_button(
        &self,
        state: &mut CanvasInput,
        (module, widget, button): (u32, usize, StepButton),
        now: Instant,
        out: &mut Reaction,
    ) {
        let position = self.position(module, widget);
        if button.at_end(position) {
            return;
        }
        let mut press = StepPress {
            module,
            widget,
            button,
            position,
            due: None,
        };
        self.begin(state, Interaction::StepButton(press), out);
        self.step_press(&mut press, out);
        press.due = (!button.at_end(press.position)).then_some(now + ARROW_WAIT);
        state.interaction = Interaction::StepButton(press);
    }

    /// Steps a held button's value by one whole step, kept in its range.
    fn step_press(&self, press: &mut StepPress, out: &mut Reaction) {
        let steps = match self.widget_kind(press.module, press.widget) {
            Some(WidgetViewKind::Number { steps, .. }) if *steps > 0 => *steps as f32,
            _ => return,
        };
        let next = ((press.position * steps).round() + press.button.sign()).clamp(0.0, steps) / steps;
        if next != press.position {
            press.position = next;
            self.set_control(out, press.module, press.widget, next);
        }
    }

    /// Repeats a held step button when it is due at `now`.
    pub(super) fn step_button_tick(&self, state: &mut CanvasInput, now: Instant, out: &mut Reaction) {
        let Interaction::StepButton(mut press) = state.interaction else {
            return;
        };
        if press.due.is_none_or(|due| now < due) {
            return;
        }
        self.step_press(&mut press, out);
        press.due = (!press.button.at_end(press.position)).then_some(now + self.scroll_step());
        state.interaction = Interaction::StepButton(press);
    }

    /// What `key` does to the focused number with step buttons, a spin
    /// button ([WAI-ARIA APG, Spinbutton](https://www.w3.org/WAI/ARIA/apg/patterns/spinbutton/)):
    /// Page Up and Page Down step by [`PAGE_STEPS`], Home and End go to the
    /// ends, and with the shortcut key held (`command`) Up and Down stand
    /// for the Page keys and Left and Right for Home and End, for a compact
    /// keyboard (panel-widgets.md, Number). The plain arrows are every
    /// number's own. Gives the module, the widget, and the position the key
    /// sets.
    pub(super) fn spin_key(&self, state: &CanvasInput, key: &Key, command: bool) -> Option<(u32, usize, f32)> {
        let (module, widget) = state.focus.control()?;
        let Some(WidgetViewKind::Number {
            buttons: true, steps, ..
        }) = self.widget_kind(module, widget)
        else {
            return None;
        };
        let steps = (*steps).max(1) as f32;
        let at = (self.position(module, widget) * steps).round();
        let next = match (key, command) {
            (Key::Home, false) | (Key::Left, true) => 0.0,
            (Key::End, false) | (Key::Right, true) => steps,
            (Key::PageUp, false) | (Key::Up, true) => at + PAGE_STEPS,
            (Key::PageDown, false) | (Key::Down, true) => at - PAGE_STEPS,
            _ => return None,
        };
        Some((module, widget, next.clamp(0.0, steps) / steps))
    }

    /// When a held step button next repeats.
    pub(super) fn step_button_due(state: &CanvasInput) -> Option<Instant> {
        match state.interaction {
            Interaction::StepButton(press) => press.due,
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests;
