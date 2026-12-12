//! The io set's entries in the lists of `scene/tests/`.

use loom_modules::io;
/// The io set's part of [`super::ROWS_OFF_CENTRE`].
pub(super) const ROWS_OFF_CENTRE: &[(&str, u8)] = &[
    (io::AUDIO_IN.id, 2), // Gain under the list, Mute under the light.
];
