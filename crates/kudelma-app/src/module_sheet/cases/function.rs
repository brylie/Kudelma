//! Function's cases: the curve as B moves, each kind of jump, and the dot
//! past an end (module-faces.md, The function curve).

use super::Case;
use super::Set::Choice;

/// Function's curves.
pub(super) const FUNCTION: &[Case] = &[
    Case::of("Power, B 2", &[])
        .holding("a", 0.64)
        .and_holding("b", 2.0)
        .played(),
    Case::of("Power, B 0.3", &[])
        .holding("a", 0.64)
        .and_holding("b", 0.3)
        .played(),
    Case::of("Power, B -1: the two sides are not joined", &[])
        .holding("a", 0.64)
        .and_holding("b", -1.0)
        .played(),
    Case::of("Round, B 0.25", &[("function", Choice("Round"))])
        .holding("a", 0.3)
        .and_holding("b", 0.25)
        .played(),
    Case::of(
        "Round to a semitone: steps too close to see",
        &[("function", Choice("Round"))],
    )
    .holding("a", 0.3)
    .and_holding("b", 0.008_333)
    .played(),
    Case::of("Sign at 0: the dot on the jump", &[("function", Choice("Sign"))])
        .holding("a", 0.0)
        .played(),
    Case::of(
        "Maximum, B 1: a flat curve at the top",
        &[("function", Choice("Maximum"))],
    )
    .holding("a", -0.5)
    .played(),
    Case::of("A past its end", &[("function", Choice("Minimum"))])
        .holding("a", 2.5)
        .and_holding("b", 0.5)
        .played(),
    Case::of("Out past its end", &[("function", Choice("Mean"))])
        .holding("a", 0.8)
        .and_holding("b", 3.0)
        .played(),
    Case::of("Exponential", &[("function", Choice("Exponential"))])
        .holding("a", 0.5)
        .played(),
    Case::of("Logarithm", &[("function", Choice("Logarithm"))])
        .holding("a", 0.2)
        .played(),
    Case::of("Sine, a phase past 1", &[("function", Choice("Sine"))])
        .holding("a", 1.15)
        .played(),
    Case::of("Function assigned", &[]).assigned("function"),
];
