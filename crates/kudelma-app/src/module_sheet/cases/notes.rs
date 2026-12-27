//! The sheet cases of the modules that choose which notes sound.

use super::Case;
use super::Set::{self, Number};

/// Melody Chain as a player meets it: in a seven-note scale, not the module
/// view's twelve notes, so its face shows the register a melody uses.
pub(super) const MARKOV: &[Case] = &[
    Case::of("Played in C major", &[]).in_major(),
    Case::of(
        "A range past the keyboard",
        &[("lowest", Number(24.0)), ("span", Number(48.0))],
    )
    .in_major(),
];

/// Note Split before a note, and after one that passed and one too loud.
pub(super) const NOTE_FILTER: &[Case] = &[
    Case::of("C3 to C5, no note yet", NOTE_RANGE),
    Case::of(
        "Three notes: one name for both ends",
        &[("lowest_note", Number(-12.0)), ("highest_note", Number(-10.0))],
    ),
    Case::of(
        "One note",
        &[("lowest_note", Number(-12.0)), ("highest_note", Number(-12.0))],
    ),
    Case::of(
        "The two highest notes",
        &[("lowest_note", Number(66.0)), ("highest_note", Number(67.0))],
    ),
    Case::of("E4 inside", NOTE_RANGE).driven().holding("pitch", 4.0 / 120.0),
    Case::of(
        "E4 too loud",
        &[
            ("lowest_note", Number(-12.0)),
            ("highest_note", Number(12.0)),
            ("highest_velocity", Number(0.6)),
        ],
    )
    .driven()
    .holding("pitch", 4.0 / 120.0),
];

/// The range of [`NOTE_FILTER`]'s cases.
const NOTE_RANGE: &[(&str, Set)] = &[("lowest_note", Number(-12.0)), ("highest_note", Number(12.0))];
