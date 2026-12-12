//! The module lists that the scene checks in `scene/tests.rs` read,
//! joined from one part per module family in `lists/`. A new module adds its entries to its own
//! family's file, and its family to a list's parts here if the family has
//! none yet (CONTRIBUTING.md, Lists Git can merge).

use loom_test::lists::{count, join};

mod clock;
mod env;
mod gate;
mod io;
mod midi;
mod note;
mod voice;

/// The controls whose longest values are cut in their caption's place while
/// they have the focus: a Clock note length's dotted and triplet names, which
/// Gate Shaper's two note knobs, Note Repeat's note knob, and Repeater's note
/// knob share. The value field and the inspector show them whole. An octave is
/// a whole number, so its value fits.
pub(super) const VALUES_CUT: &[(&str, &str)] = &join::<_, { count(VALUES_CUT_PARTS) }>(VALUES_CUT_PARTS);

/// The families' parts of [`VALUES_CUT`], one line each.
const VALUES_CUT_PARTS: &[&[(&str, &str)]] = &[
    // keep-sorted start
    clock::VALUES_CUT,
    gate::VALUES_CUT,
    note::VALUES_CUT,
    // keep-sorted end
];

/// The rows that are not centred, each with its reason: they keep the columns
/// of the row over them, or centring would make two captions touch. Module
/// and row.
pub(super) const ROWS_OFF_CENTRE: &[(&str, u8)] = &join::<_, { count(ROWS_OFF_CENTRE_PARTS) }>(ROWS_OFF_CENTRE_PARTS);

/// The families' parts of [`ROWS_OFF_CENTRE`], one line each.
const ROWS_OFF_CENTRE_PARTS: &[&[(&str, u8)]] = &[
    // keep-sorted start
    env::ROWS_OFF_CENTRE,
    io::ROWS_OFF_CENTRE,
    midi::ROWS_OFF_CENTRE,
    note::ROWS_OFF_CENTRE,
    voice::ROWS_OFF_CENTRE,
    // keep-sorted end
];
