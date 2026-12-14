//! The sequencer set's entries in the lists of `scene/tests/`.

use loom_modules::seq;

/// The sequencer set's part of [`super::ROWS_OFF_CENTRE`].
pub(super) const ROWS_OFF_CENTRE: &[(&str, u8)] = &[
    // Each row's ring stands left of its row of the grid, and its length
    // and rate right of it; the grid starts on the row of Steps 1, and the
    // rings one row lower, beside the first lane.
    (seq::LANES.id, 3),
    (seq::LANES.id, 4),
    (seq::LANES.id, 5),
    (seq::LANES.id, 6),
    (seq::LANES.id, 7),
    (seq::LANES.id, 8),
    (seq::LANES.id, 9),
];
