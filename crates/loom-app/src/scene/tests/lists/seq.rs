//! The sequencer set's entries in the lists of `scene/tests/`.

use loom_modules::seq;

/// The sequencer set's part of [`super::ROWS_OFF_CENTRE`].
pub(super) const ROWS_OFF_CENTRE: &[(&str, u8)] = &[
    // Each row's Steps and Rate stand beside its row of the grid, which
    // starts on the row of Steps 1.
    (seq::LANES.id, 6),
    (seq::LANES.id, 8),
    (seq::LANES.id, 10),
];
