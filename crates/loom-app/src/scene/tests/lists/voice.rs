//! The voice set's entries in the lists of `scene/tests/`.

use loom_modules::voice;
/// The voice set's part of [`super::ROWS_OFF_CENTRE`].
pub(super) const ROWS_OFF_CENTRE: &[(&str, u8)] = &[
    (voice::ASSIGN.id, 2), // Voices under Mode, beside the light.
    (voice::ASSIGN.id, 4), // Unison under Voices.
];
