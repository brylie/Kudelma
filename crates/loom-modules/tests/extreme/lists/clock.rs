//! The clock set's entries in the lists of `extreme.rs`.

use super::super::*;
use loom_core::input;
use loom_modules::clock;

/// The clock set's part of [`super::EXCEPTIONS`].
pub(super) const EXCEPTIONS: &[(loom_core::InputKey, &str)] = &[
    (input!(clock::QUANTISE, "trigger"), QUANTISE_ORDER),
    (input!(clock::QUANTISE, "reset"), QUANTISE_ORDER),
];
