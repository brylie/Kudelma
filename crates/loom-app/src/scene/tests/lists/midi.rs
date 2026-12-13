//! The midi set's entries in the lists of `scene/tests/`.

use loom_modules::midi;
/// The midi set's part of [`super::ROWS_OFF_CENTRE`].
pub(super) const ROWS_OFF_CENTRE: &[(&str, u8)] = &[
    (midi::NOTE_IN.id, 2), // Voices under Mode, beside the light.
];
