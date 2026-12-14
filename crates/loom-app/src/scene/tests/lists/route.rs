//! The route set's entries in the lists of `scene/tests/`.

use loom_modules::route;
/// The route set's part of [`super::ROWS_OFF_CENTRE`].
pub(super) const ROWS_OFF_CENTRE: &[(&str, u8)] = &[
    // Each row of mutes keeps the columns of its knobs, right of the
    // row headings.
    (route::MATRIX.id, 4),
    (route::MATRIX.id, 9),
    (route::MATRIX.id, 14),
    (route::MATRIX.id, 19),
];
