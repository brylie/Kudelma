//! The ui set's entries in the lists of `tests.rs`.

use crate::ui;
use kudelma_core::{ParamKey, param};
/// The ui set's part of [`super::INSPECTOR_ONLY`].
pub(super) const INSPECTOR_ONLY: &[ParamKey] = &[
    param!(ui::BUTTON, "mode"),
    // Set once per patch, so they are in the inspector, not on the panel
    // (note-effects.md, Keyboard).
    param!(ui::KEYBOARD, "voices"),
    param!(ui::KEYBOARD, "mode"),
    // The letters stand for it: a press asks, and the scene comes at its line
    // (scene.md, Changing scene).
    param!(ui::SCENE, "scene"),
];

/// The ui set's part of [`super::SWITCHES`].
pub(super) const SWITCHES: &[ParamKey] = &[param!(ui::BUTTON, "on")];

/// The ui set's part of [`super::NON_KNOB`]: Macro's Range is a list
/// beside its knob (ADR-0095).
pub(super) const NON_KNOB: &[ParamKey] = &[
    param!(ui::MACRO, "range"),
    param!(ui::SCENE, "unit"),
    param!(ui::SCENE, "start_at"),
    param!(ui::SCENE, "curve"),
    // The two ends of its bar.
    param!(ui::SCENE, "from"),
    param!(ui::SCENE, "to"),
];
