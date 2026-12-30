//! The drag of a control with two values, a range or an XY pad, and which of
//! the two a screen reader hears meanwhile (panel-widgets.md, What a drag of
//! two values says).

use super::told_axis::ToldAxis;
use super::*;

/// What is heard of an XY pad once a press moved its point from `before` to
/// `next`, over a full range of `throw` pixels: the value across, or the other
/// one where the point jumped further that way.
pub(super) fn told_after(before: (f32, f32), next: (f32, f32), throw: f32) -> ToldAxis {
    let mut told = ToldAxis::on(ControlPart::Main);
    told.moved([(next.0 - before.0).abs() * throw, (next.1 - before.1).abs() * throw]);
    told
}

impl RangeGrab {
    /// The value heard first of what this takes: the handle's own, and the
    /// low one of the band. `None` while the first movement has yet to say
    /// which handle it is.
    pub(super) fn told(self) -> Option<ToldAxis> {
        match self {
            Self::Handle { part, .. } => Some(ToldAxis::on(part)),
            Self::Band => Some(ToldAxis::on(ControlPart::Main)),
            Self::Either => None,
        }
    }
}

impl CanvasModel<'_> {
    /// Starts a drag of an XY pad or a range, which a screen reader hears
    /// through the value it takes first.
    pub(super) fn begin_pair(&self, state: &mut CanvasInput, drag: Interaction, out: &mut Reaction) {
        if let Interaction::Pad { told: Some(told), .. } | Interaction::Range { told: Some(told), .. } = &drag {
            state.focus.set_dragged_part(Some(told.part()));
        }
        self.begin(state, drag, out);
    }

    /// Moves the point of the XY pad, or the handle or the band of the range,
    /// held by the pointer, now at `screen`, by how far the pointer moved
    /// since the last move.
    pub(super) fn move_pair(&self, state: &mut CanvasInput, screen: Point, out: &mut Reaction) {
        let fine = state.modifiers.shift;
        let (control, before, next, moved, told) = match &mut state.interaction {
            Interaction::Pad {
                module,
                widget,
                throw,
                last,
                position,
                told,
            } => {
                let scale = if fine { 0.1 } else { 1.0 } / *throw;
                let moved = screen - *last;
                *last = screen;
                let before = *position;
                *position = (
                    (before.0 + moved.x * scale).clamp(0.0, 1.0),
                    (before.1 - moved.y * scale).clamp(0.0, 1.0),
                );
                ((*module, *widget), before, *position, [moved.x, moved.y], told)
            }
            Interaction::Range {
                module,
                widget,
                grab,
                drag,
                last,
                position,
                told,
            } => {
                let along = drag.along(screen);
                let moved = along - *last;
                *last = along;
                let before = *position;
                let (next_grab, low, high) = grab.moved(before.0, before.1, drag.delta(moved, fine));
                *grab = next_grab;
                *position = (low, high);
                if told.is_none() {
                    *told = next_grab.told();
                }
                ((*module, *widget), before, *position, [moved; 2], told)
            }
            _ => return,
        };
        if let Some(told) = told {
            told.moved([
                if next.0 == before.0 { 0.0 } else { moved[0].abs() },
                if next.1 == before.1 { 0.0 } else { moved[1].abs() },
            ]);
            state.focus.set_dragged_part(Some(told.part()));
        }
        self.set_pad(out, control.0, control.1, before, next);
    }

    /// The end of a drag of two values: the one that changed while the other
    /// was heard is said now.
    pub(super) fn end_pair(state: &mut CanvasInput, told: Option<ToldAxis>) {
        if let Some(mut told) = told {
            told.ends();
            state.focus.set_dragged_part(Some(told.part()));
        }
    }
}
