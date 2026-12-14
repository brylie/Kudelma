//! The sequencer set's entries in the lists of `scene/tests/`.

use loom_modules::seq;

/// The sequencer set's part of [`super::ROWS_OFF_CENTRE`].
pub(super) const ROWS_OFF_CENTRE: &[(&str, u8)] = &[
    // The grid's marker row stands alone on row 2, its cells right of the
    // rings' column: each lane's ring, length, and rate share the lane's
    // own rows, so only the marker row is off centre.
    (seq::LANES.id, 2),
];
