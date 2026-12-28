//! A value past what its control can set, in words.

/// The end of a control's travel its value is past.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Beyond {
    /// Below the lowest value the control can set.
    Below,
    /// Above the highest.
    Above,
}

impl Beyond {
    /// What a screen reader says of it.
    pub fn words(self) -> &'static str {
        match self {
            Beyond::Below => "below the range",
            Beyond::Above => "above the range",
        }
    }

    /// What the hover text of a control that shows `value` says of it.
    pub fn sentence(self, value: &str) -> String {
        let side = match self {
            Beyond::Below => "below",
            Beyond::Above => "above",
        };
        format!("{value} is {side} this control's range.")
    }
}
