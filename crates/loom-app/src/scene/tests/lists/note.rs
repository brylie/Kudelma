//! The note set's entries in the lists of `scene/tests/`.

use loom_core::{ParamKey, param};
use loom_modules::note;
/// The note set's part of [`super::VALUES_CUT`].
pub(super) const VALUES_CUT: &[ParamKey] = &[param!(note::REPEAT, "note")];

/// The note set's part of [`super::ROWS_OFF_CENTRE`].
pub(super) const ROWS_OFF_CENTRE: &[(&str, u8)] = &[
    (note::STRUM.id, 2), // Voices and Seed under the lists, beside the knob.
];
