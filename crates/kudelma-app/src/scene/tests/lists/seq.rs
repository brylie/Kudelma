//! The sequencer set's entries in the lists of `scene/tests/`.

use kudelma_modules::seq;

/// The sequencer set's part of [`super::ROWS_OFF_CENTRE`].
pub(super) const ROWS_OFF_CENTRE: &[(&str, u8)] = &[
    // Each row's list, cells, length, and rate fill the panel. Over them,
    // Read and Division start at the left, and the view of the cells ends at
    // the grid's end. The headings over the length and the rate share their
    // line with the grid's top, right of the lists.
    (seq::LANES.id, 0),
    (seq::LANES.id, 3),
];
