//! The ui set's entries in the lists of `tests.rs`.

use crate::ui;
use loom_core::{ParamKey, param};
/// The ui set's part of [`super::INSPECTOR_ONLY`].
pub(super) const INSPECTOR_ONLY: &[ParamKey] = &[
    param!(ui::BUTTON, "mode"),
    // Set once per patch, so they are in the inspector, not on the panel
    // (note-effects.md, Keyboard).
    param!(ui::KEYBOARD, "voices"),
    param!(ui::KEYBOARD, "mode"),
];

/// The ui set's part of [`super::SWITCHES`].
pub(super) const SWITCHES: &[ParamKey] = &[param!(ui::BUTTON, "on")];
