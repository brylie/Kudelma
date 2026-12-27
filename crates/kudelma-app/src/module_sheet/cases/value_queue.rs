//! Value Queue's cases: a store part full, full, empty, over its size, and
//! with values below 0 (module-faces.md, The value bars).

use super::Case;
use super::Set::{Choice, Number};

/// An LFO that is stored once a wave of another, so a store fills with
/// values that differ.
#[derive(Debug, Clone, Copy)]
pub(in crate::module_sheet) struct Pushed {
    /// How many values come in a second.
    pub(in crate::module_sheet) rate: f32,
    /// How far the values go to each side of `offset`.
    pub(in crate::module_sheet) amount: f32,
    /// The middle of the values.
    pub(in crate::module_sheet) offset: f32,
    /// What Size is set to once they are stored.
    pub(in crate::module_sheet) lowered: Option<f32>,
}

impl Case {
    /// The case with `count` values stored in one second, up to `amount` to
    /// each side of `offset`.
    const fn stored(mut self, count: f32, amount: f32, offset: f32) -> Self {
        self.pushed = Some(Pushed {
            rate: count,
            amount,
            offset,
            lowered: None,
        });
        // A little under the last wave, whose start would store one more.
        self.seconds = Some(1.0 - 0.5 / count);
        self.played()
    }

    /// The case with Size set to `size` after its values are stored.
    const fn then_size(mut self, size: f32) -> Self {
        if let Some(pushed) = &mut self.pushed {
            pushed.lowered = Some(size);
        }
        self
    }
}

/// Value Queue's stores.
pub(super) const VALUE_QUEUE: &[Case] = &[
    Case::of("Empty", &[]),
    Case::of("5 of 8, Queue", &[]).stored(5.0, 0.5, 0.5),
    Case::of("5 of 8, Stack", &[("order", Choice("Stack"))]).stored(5.0, 0.5, 0.5),
    Case::of("Full", &[]).stored(8.0, 0.4, 0.5),
    Case::of("Two octaves of notes: a scale of 0.2", &[]).stored(6.0, 0.09, 0.1),
    Case::of("Below 0: the base line in the middle", &[]).stored(7.0, 0.9, 0.0),
    Case::of("Two octaves, both ways, full", &[]).stored(8.0, 0.15, 0.0),
    Case::of("Size 1, full", &[("size", Number(1.0))]).stored(1.0, 0.5, 0.5),
    Case::of("Size 2, Stack", &[("size", Number(2.0)), ("order", Choice("Stack"))]).stored(2.0, 0.5, 0.5),
    Case::of("Size 64, 50 stored", &[("size", Number(64.0))]).stored(50.0, 0.5, 0.5),
    Case::of("Size 64, 45 stored, below 0", &[("size", Number(64.0))]).stored(45.0, 1.0, 0.0),
    Case::of("6 stored, then Size lowered to 4", &[])
        .stored(6.0, 0.5, 0.5)
        .then_size(4.0),
    Case::of("Size assigned", &[]).assigned("size"),
    Case::of("Size's handle hovered", &[]).hovered("size"),
    Case::of("Size's handle focused", &[]).focused("size"),
];
