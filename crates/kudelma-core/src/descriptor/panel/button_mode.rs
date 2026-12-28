//! What a press on a button does to its parameter (panel-widgets.md, Button).

/// How a [`WidgetKind::Button`](super::WidgetKind::Button) answers a gesture.
///
/// The canvas reports a press, a release, or an arrow. The editor uses this
/// to choose the parameter value, so the canvas stays a reporter of input
/// (ADR-0010). Spec: `docs/design/clock.md`, Button details.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonMode {
    /// A press flips the gate. A release leaves it.
    Toggle,
    /// The gate is high only while the button is held.
    Momentary,
}

impl ButtonMode {
    /// `1` is momentary. Any lower value is toggle.
    ///
    /// A mode parameter is a whole number from 0 to 1, so these are the only
    /// values the editor stores.
    #[must_use]
    pub fn from_value(value: f32) -> Self {
        if value >= 1.0 { Self::Momentary } else { Self::Toggle }
    }

    /// The value to write when the button is pressed.
    ///
    /// Toggle flips `current`. Momentary goes high.
    #[must_use]
    pub fn press(self, current: f32) -> Option<f32> {
        Some(match self {
            Self::Toggle => {
                if current >= 0.5 {
                    0.0
                } else {
                    1.0
                }
            }
            Self::Momentary => 1.0,
        })
    }

    /// The value to write when the hold ends.
    ///
    /// Toggle keeps its gate, so this is `None`. Momentary goes low.
    #[must_use]
    pub fn release(self) -> Option<f32> {
        match self {
            Self::Toggle => None,
            Self::Momentary => Some(0.0),
        }
    }

    /// The value to write for an arrow key, if the key changes anything.
    ///
    /// `high` is up or right. Toggle sets 0 or 1. Momentary ignores arrows.
    /// A toggle that is already there returns `None`.
    #[must_use]
    pub fn arrow(self, current: f32, high: bool) -> Option<f32> {
        match self {
            Self::Momentary => None,
            Self::Toggle => {
                let next = if high { 1.0 } else { 0.0 };
                ((current >= 0.5) != high).then_some(next)
            }
        }
    }
}
