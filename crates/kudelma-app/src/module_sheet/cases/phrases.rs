//! The cases of the modules that play drawn phrases.

use super::Case;
use super::Set::{Choice, Number};

/// Note Cycle's cases: the two phrases that cannot sound.
pub(super) const NOTE_CYCLE: &[Case] = &[
    Case::of("No notes", &[]).storing("clip", "Notes(notes: [])").played(),
    Case::of("All notes past the end", &[])
        .storing(
            "clip",
            "Notes(notes: [Note(pitch: 0.0, start: 32.0, length: 1.0, velocity: 0.8)])",
        )
        .played(),
];

/// Phrase Sequencer's cases: the widest row, and an empty phrase that plays. The
/// cells with a phrase that is next are the sheet's own.
pub(super) const PHRASE_SEQUENCER: &[Case] = &[
    Case::of(
        "64 bars, 256 rounds, 16 voices",
        &[
            ("length_a", Number(64.0)),
            ("stop_after", Choice("Rounds")),
            ("stop_count", Number(256.0)),
            ("voices", Number(16.0)),
        ],
    )
    .played(),
    Case::of("An empty phrase plays", &[("phrases", Number(2.0))])
        .storing("phrase_a", "Notes(notes: [])")
        .played(),
];
