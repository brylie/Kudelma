//! How far a drag moves the value of a control.

use super::{MIN_PIXELS_PER_STEP, MIN_THROW, fader_track, xy_throw};
use crate::ControlPart;
use kudelma_style::Style;
use kudelma_ui_core::{Point, Rect};

/// How a drag on a number control turns pointer movement into a new value:
/// which way it reads, and how many screen pixels make the full range.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ValueDrag {
    /// True if movement along the screen's x axis counts. Otherwise y does.
    horizontal: bool,
    /// True if movement along either axis counts: right and up both raise.
    both: bool,
    /// Screen pixels for the full range.
    throw: f32,
}

impl ValueDrag {
    /// A knob: up raises, and the full range is 200 pixels at any zoom.
    pub const KNOB: Self = Self {
        horizontal: false,
        both: false,
        throw: MIN_THROW,
    };

    /// A fader: along its track. The full range is the track on screen, and
    /// at least 200 pixels, so a short fader is never coarse (panel-widgets.md,
    /// Fader).
    pub fn fader(rect: Rect, vertical: bool, zoom: f32, style: &Style) -> Self {
        let track = fader_track(rect, vertical, style);
        let length = if vertical { track.height } else { track.width };
        Self {
            horizontal: !vertical,
            both: false,
            throw: (length * zoom).max(MIN_THROW),
        }
    }

    /// A range: along its track, like a fader.
    pub fn range(rect: Rect, vertical: bool, zoom: f32, style: &Style) -> Self {
        Self::fader(rect, vertical, zoom, style)
    }

    /// A bar on one axis of an XY pad: along that axis, over the pad's throw.
    pub fn xy_axis(area: Rect, part: ControlPart, zoom: f32) -> Self {
        Self {
            horizontal: part != ControlPart::Second,
            both: false,
            throw: xy_throw(area, zoom),
        }
    }

    /// A number: up or right raises. A whole number takes `200 / steps` pixels per
    /// value, and at least 4, so a small range feels like a knob and a large
    /// range never skips a value (panel-widgets.md, Number).
    pub fn number(steps: u32) -> Self {
        let steps = steps as f32;
        Self {
            horizontal: false,
            both: true,
            throw: (steps * (MIN_THROW / steps.max(1.0)).max(MIN_PIXELS_PER_STEP)).max(MIN_THROW),
        }
    }

    /// Where a screen point lies along the drag, growing as the value does.
    pub fn along(&self, screen: Point) -> f32 {
        if self.both {
            screen.x - screen.y
        } else if self.horizontal {
            screen.x
        } else {
            -screen.y
        }
    }

    /// A new position after the pointer moved `moved` pixels along the drag.
    /// Shift is 10 times finer.
    pub fn moved(&self, position: f32, moved: f32, fine: bool) -> f32 {
        (position + self.delta(moved, fine)).clamp(0.0, 1.0)
    }

    /// How far `moved` pixels go, as a share of the full range. Not clamped:
    /// a change that is not one value's position can be as large as the move.
    pub fn delta(&self, moved: f32, fine: bool) -> f32 {
        let scale = if fine { 0.1 } else { 1.0 };
        moved / self.throw * scale
    }

    /// Whether this drag goes left and right. Otherwise it goes up and down.
    pub fn is_horizontal(&self) -> bool {
        self.horizontal
    }
}
