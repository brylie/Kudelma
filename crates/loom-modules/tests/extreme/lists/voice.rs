//! The voice set's entries in the lists of `extreme.rs`.

use loom_core::input;
use loom_modules::voice;
/// The voice set's part of [`super::EXCEPTIONS`].
pub(super) const EXCEPTIONS: &[(loom_core::InputKey, &str)] = &[(
    input!(voice::ASSIGN, "gate"),
    "A huge gate is a real rising edge, so a note really plays, and its released voice holds the note's values until its next note (polyphony spec, rule 24).",
)];

/// The voice set's part of [`super::HOLDS_UNTIL_NEXT_TRIGGER`].
pub(super) const HOLDS_UNTIL_NEXT_TRIGGER: &[(&str, Option<(loom_core::ParamKey, f32)>)] = &[(voice::ASSIGN.id, None)];
