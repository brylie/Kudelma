//! The lfo set's entries in the lists of `extreme.rs`.

use loom_core::input;
use loom_modules::lfo;
/// The lfo set's part of [`super::EXCEPTIONS`].
pub(super) const EXCEPTIONS: &[(loom_core::InputKey, &str)] = &[(
    input!(lfo::LFO, "reset"),
    "A huge gate is a real rising edge, so the free wave really restarts from phase 0.",
)];
