//! The Escape-Time Fractal starts at the edge of the set, where all four of its
//! outputs do something (`docs/design/living-systems.md`, Escape-Time Fractal).

use super::Step;

/// A saved fractal stays in the middle of its view, where one with no X or Y of
/// its own was. A value that the file has stays.
pub(super) const PLACE: Step = Step {
    kind: "core.pattern.escape-time@1",
    title: "Escape-Time Fractal",
    change: |module| {
        module.fill("x", 0.0);
        module.fill("y", 0.0);
    },
};

#[cfg(test)]
mod tests;
