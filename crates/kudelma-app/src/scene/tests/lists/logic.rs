//! The logic set's entries in the lists of `scene/tests/`.

use kudelma_modules::logic;

/// The logic set's part of [`super::ROWS_OFF_CENTRE`].
pub(super) const ROWS_OFF_CENTRE: &[(&str, u8)] = &[
    // The arrow of the last move stands to the right of the number.
    (logic::STATE_MACHINE.id, 0),
];
