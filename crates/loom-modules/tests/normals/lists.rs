//! The module lists that the normal-input checks in `normals.rs` read,
//! joined from one part per module family in `lists/`. A new module adds its entries to its own
//! family's file, and its family to a list's parts here if the family has
//! none yet (CONTRIBUTING.md, Lists Git can merge).

use loom_test::lists::{count, join};

mod clock;
mod dynamics;
mod gate;
mod lfo;
mod logic;
mod note;
mod rand;

/// Inputs that switch to another source, or take no part, when nothing
/// reaches them (ADR-0043, decision 3): `(module id, input name, why)`.
pub(super) const SWITCHED: &[(&str, &str, &str)] = &join::<_, { count(SWITCHED_PARTS) }>(SWITCHED_PARTS);

/// The families' parts of [`SWITCHED`], one line each.
const SWITCHED_PARTS: &[&[(&str, &str, &str)]] = &[
    // keep-sorted start
    clock::SWITCHED,
    dynamics::SWITCHED,
    gate::SWITCHED,
    lfo::SWITCHED,
    logic::SWITCHED,
    note::SWITCHED,
    rand::SWITCHED,
    // keep-sorted end
];
