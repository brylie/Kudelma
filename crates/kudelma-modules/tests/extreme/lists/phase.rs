//! The phase set's entries in the lists of `extreme.rs`.

use super::super::*;
use kudelma_core::{input, param};
use kudelma_modules::phase;

/// The phase set's part of [`super::EXCEPTIONS`].
pub(super) const EXCEPTIONS: &[(kudelma_core::InputKey, &str)] = &[(input!(phase::COUPLED, "reset"), RESTARTS)];

/// The phase set's part of [`super::ALL_INPUT_EXCEPTIONS`].
pub(super) const ALL_INPUT_EXCEPTIONS: &[AllInputException] = &[
    AllInputException {
        module: phase::COUPLED.id,
        inputs: Inputs::Any,
        settings: &[],
        reason: RESTARTS,
    },
    AllInputException {
        module: phase::SPAN.id,
        inputs: Inputs::DefaultPlaying,
        settings: &[(param!(phase::SPAN, "mode"), 1.0)],
        reason: "In Once, a huge Start is a real trigger, so a run really plays, over its 4 bars, 8 s at 120 BPM. The clean render's Start never rises.",
    },
];
