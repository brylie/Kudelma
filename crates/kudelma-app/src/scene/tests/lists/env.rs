//! The env set's entries in the lists of `scene/tests/`.

use kudelma_modules::env;
/// The env set's part of [`super::ROWS_OFF_CENTRE`].
pub(super) const ROWS_OFF_CENTRE: &[(&str, u8)] = &[
    // The knobs and the gate light end at the level meter, which stands the
    // panel's full height on the right.
    (env::ENVELOPE_FOLLOWER.id, 3),
];
