//! The lfo set's entries in the lists of `normals.rs`.

use loom_core::{InputKey, input};
use loom_modules::lfo;
/// The lfo set's part of [`super::SWITCHED`].
pub(super) const SWITCHED: &[(InputKey, &str)] =
    &[(input!(lfo::LFO, "phase"), "Free mode runs at the rate while unplugged")];
