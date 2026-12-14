//! The chaos set's entries in the lists of `extreme.rs`.

use super::super::*;
use loom_core::input;
use loom_modules::chaos;

/// The chaos set's part of [`super::EXCEPTIONS`].
pub(super) const EXCEPTIONS: &[(loom_core::InputKey, &str)] = &[
    (input!(chaos::ATTRACTOR, "reset"), RESTARTS),
    (input!(chaos::ITERATED_MAP, "reset"), RESTARTS),
];
