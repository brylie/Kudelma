//! The voice family's entries in the lists of `extreme.rs`.

/// The voice family's part of [`super::EXCEPTIONS`].
pub(super) const EXCEPTIONS: &[(&str, &str, &str)] = &[(
    "loom.voice.assign",
    "gate",
    "A huge gate is a real rising edge, so a note really plays, and its released voice holds the note's values until its next note (polyphony spec, rule 24).",
)];

/// The voice family's part of [`super::HOLDS_UNTIL_NEXT_TRIGGER`].
pub(super) const HOLDS_UNTIL_NEXT_TRIGGER: &[(&str, Option<(&str, f32)>)] = &[("loom.voice.assign", None)];
