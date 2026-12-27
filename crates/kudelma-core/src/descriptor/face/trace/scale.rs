//! How a time trace's plot measures its values (module-faces.md, The time
//! trace, The scale).

/// The scale up a time trace's plot. A place on it is a number that grows
/// evenly up the plot.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TraceScale {
    /// Even: a place is the value itself.
    Even,
    /// Decibels: a line's value is an amplitude, and stands at its level in
    /// dB. A setting on the plot is in dB already. Needs a level, whose
    /// range the plot spans.
    Decibels,
    /// Logarithmic both ways from the middle, for a value of either sign
    /// that matters over many decades, as a slope does. Everything nearer 0
    /// than `least` stands on the middle line. Needs a level.
    BothWays {
        /// The smallest size told from 0.
        least: f32,
    },
}

/// The level that silence stands at on a dB scale: under any plot's foot.
const SILENCE_DB: f32 = -120.0;

impl TraceScale {
    /// Where a line's value stands.
    pub fn of_line(self, value: f32) -> f32 {
        match self {
            Self::Even => value,
            Self::Decibels => (20.0 * value.abs().log10()).max(SILENCE_DB),
            Self::BothWays { least } => (value.abs() / least).log10().max(0.0).copysign(value),
        }
    }

    /// Where a setting's value stands, as a mark's.
    pub fn of_level(self, value: f32) -> f32 {
        match self {
            Self::Even | Self::Decibels => value,
            Self::BothWays { .. } => self.of_line(value),
        }
    }

    /// Every place a setting's value stands at: its own, and on a scale that
    /// runs both ways also its mirror below the middle, as one setting is the
    /// limit upward and downward there.
    pub fn places_of_level(self, value: f32) -> impl Iterator<Item = f32> {
        let place = self.of_level(value);
        let mirror = matches!(self, Self::BothWays { .. }).then_some(-place);
        std::iter::once(place).chain(mirror)
    }

    /// The places of a line that moved from `low` to `high`, low first. On a
    /// dB scale a line that crossed 0 was silent on its way.
    pub fn of_span(self, [low, high]: [f32; 2]) -> [f32; 2] {
        if self != Self::Decibels {
            return [self.of_line(low), self.of_line(high)];
        }
        let least = if low <= 0.0 && high >= 0.0 {
            0.0
        } else {
            low.abs().min(high.abs())
        };
        [self.of_line(least), self.of_line(low.abs().max(high.abs()))]
    }

    /// The places a plot spans whose levels go from `low` to `high`:
    /// both ways from the middle on a scale that has two sides.
    pub fn reach(self, [low, high]: [f32; 2]) -> [f32; 2] {
        match self {
            Self::Even | Self::Decibels => [low, high],
            Self::BothWays { .. } => [-self.of_level(high), self.of_level(high)],
        }
    }

    /// The settings whose places are named beside a plot whose levels go
    /// from `low` to `high`: its ends, or, where it runs both ways, every
    /// hundredth of the largest, as the names show that it is not even.
    pub fn named(self, [low, high]: [f32; 2]) -> Vec<f32> {
        match self {
            Self::Even | Self::Decibels => vec![low, high],
            Self::BothWays { least } => std::iter::successors(Some(high), |value| Some(value / 100.0))
                .take_while(|value| *value > least)
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests;
