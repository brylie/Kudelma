//! What a widget kind is: which side its name is on, and the questions
//! code that treats kinds alike asks of it.

use super::{NameSide, PartText, WidgetViewKind};

impl WidgetViewKind {
    /// A select list of the choices `options`, named above, with nothing
    /// else said or held back.
    pub fn list(options: &[&str]) -> Self {
        Self::Select {
            options: options.iter().map(|&name| name.into()).collect(),
            icons: Vec::new(),
            held: &[],
            app: None,
            words: super::ListWords::default(),
            name: NameSide::Above,
        }
    }

    /// The side its name is on.
    pub fn name_side(&self) -> NameSide {
        match self {
            Self::Toggle { name, .. }
            | Self::Number { name, .. }
            | Self::Select { name, .. }
            | Self::TwoWay { name, .. }
            | Self::Range { name, .. }
            | Self::Light { name, .. } => *name,
            _ => NameSide::Above,
        }
    }

    /// The row of a step grid that this list says the kind of, from 0, if it
    /// is such a list.
    pub fn list_lane(&self) -> Option<u8> {
        match self {
            Self::Select { words, .. } => words.lane,
            _ => None,
        }
    }

    /// This list as the one that says what row `lane` of a step grid is for,
    /// if it is one.
    #[must_use]
    pub fn in_lane(mut self, lane: Option<u8>) -> Self {
        if let Self::Select { words, .. } = &mut self {
            words.lane = lane;
        }
        self
    }

    /// The same widget with its name on `side`, for a kind that can have it
    /// on either.
    #[must_use]
    pub fn named(mut self, side: NameSide) -> Self {
        if let Self::Toggle { name, .. }
        | Self::Number { name, .. }
        | Self::Select { name, .. }
        | Self::TwoWay { name, .. }
        | Self::Range { name, .. }
        | Self::Light { name, .. } = &mut self
        {
            *name = side;
        }
        self
    }

    /// For a two-way box at `position`: the name it shows, and the name a
    /// click changes it to. `None` for any other widget.
    pub fn two_way_names(&self, position: f32) -> Option<(&str, &str)> {
        let Self::TwoWay { options, .. } = self else {
            return None;
        };
        let [first, second] = options.as_slice() else {
            return None;
        };
        Some(if position >= 0.5 {
            (second, first)
        } else {
            (first, second)
        })
    }

    /// True for a one-number control: a knob, a fader, or a number box. Code
    /// that treats them alike asks this, not a list.
    pub fn is_one_number(&self) -> bool {
        matches!(self, Self::Knob { .. } | Self::Fader { .. } | Self::Number { .. })
    }

    /// The text of each value of a widget that binds two, or `None`.
    pub fn parts(&self) -> Option<&[PartText; 2]> {
        match self {
            Self::XyPad { parts, .. } | Self::Range { parts, .. } => Some(parts),
            _ => None,
        }
    }

    /// True for a widget that binds two values.
    pub fn is_two_numbers(&self) -> bool {
        self.parts().is_some()
    }

    /// True for a display that takes a resized tile's extra size. A new kind
    /// that grows belongs here, so its tile gets a handle and the widget
    /// fills the room (`docs/design/panels.md`, Resizable tiles).
    pub fn is_growable(&self) -> bool {
        matches!(
            self,
            Self::Scope { .. } | Self::LevelHistory | Self::Spectrum | Self::XyScope { .. } | Self::Meter { .. }
        )
    }

    /// True for a display drawn from [`crate::ScopeTraces`], in its own
    /// buffer.
    pub fn draws_a_trace(&self) -> bool {
        matches!(
            self,
            Self::Scope { .. } | Self::LevelHistory | Self::Spectrum | Self::XyScope { .. }
        ) || matches!(self, Self::Face(face) if face.draws_a_trace())
    }
}
