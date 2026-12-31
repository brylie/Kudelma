//! Which of a dragged handle's two values a screen reader hears
//! (module-faces.md, What a drag says).

use super::{CLICK_SLOP, ControlPart};

/// The axis of a dragged handle that a screen reader hears now, through its
/// knob twin. A reader speaks one focused control, so one axis is told at a
/// time: the one that the pointer moves along.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct ToldAxis {
    /// 0 along, 1 across.
    axis: usize,
    /// How far, in screen pixels, the pointer has moved along the other axis
    /// ahead of this one. A hand that shakes stays under the click slop, so
    /// the two do not take turns.
    lead: f32,
    /// Whether the other value changed since it was last told.
    unheard: bool,
}

impl ToldAxis {
    /// The first axis that moves a twin, at a press.
    pub(super) fn of<T>(axes: &[Option<T>; 2]) -> Self {
        Self {
            axis: usize::from(axes[0].is_none()),
            lead: 0.0,
            unheard: false,
        }
    }

    /// The first value heard of a control of two values.
    pub(super) fn on(part: ControlPart) -> Self {
        Self {
            axis: usize::from(part == ControlPart::Second),
            lead: 0.0,
            unheard: false,
        }
    }

    /// The value told now, of a control of two values.
    pub(super) fn part(&self) -> ControlPart {
        if self.axis == 0 {
            ControlPart::Main
        } else {
            ControlPart::Second
        }
    }

    /// Takes a move of `dragged` pixels along each axis, 0 where no value
    /// changed.
    pub(super) fn moved(&mut self, dragged: [f32; 2]) {
        let (own, other) = (dragged[self.axis], dragged[1 - self.axis]);
        self.unheard |= other > 0.0;
        self.lead = (self.lead + other - own).max(0.0);
        if self.lead > CLICK_SLOP {
            self.turn();
            self.unheard = own > 0.0;
        }
    }

    /// The drag ends: the other value is told if it has changed unheard.
    pub(super) fn ends(&mut self) {
        if self.unheard {
            self.turn();
        }
    }

    /// Tells the other axis from here on.
    fn turn(&mut self) {
        *self = Self {
            axis: 1 - self.axis,
            lead: 0.0,
            unheard: false,
        };
    }

    /// The knob twin of the axis told now, by its widget index.
    pub(super) fn twin<T: TwinOf>(&self, axes: &[Option<T>; 2]) -> Option<usize> {
        axes[self.axis].as_ref().map(TwinOf::twin)
    }
}

/// An axis of a handle that names its knob twin.
pub(super) trait TwinOf {
    /// The twin's widget index.
    fn twin(&self) -> usize;
}

impl TwinOf for (usize, super::ControlPart) {
    fn twin(&self) -> usize {
        self.0
    }
}

impl TwinOf for (usize, super::ControlPart, f32) {
    fn twin(&self) -> usize {
        self.0
    }
}

#[cfg(test)]
mod tests;
