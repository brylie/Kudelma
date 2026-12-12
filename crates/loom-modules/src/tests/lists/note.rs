//! The note set's entries in the lists of `tests.rs`.

/// The note set's part of [`super::INSPECTOR_ONLY`].
pub(super) const INSPECTOR_ONLY: &[(&str, &str)] = &[
    // Chord's scale setting and root are in the inspector (p2-modules.md,
    // Chord, Panel).
    ("loom.note.chord", "scale"),
    ("loom.note.chord", "root"),
    ("loom.note.variation", "scale"),
    ("loom.note.repeat", "scale"),
];

/// The note set's part of [`super::NON_KNOB`].
pub(super) const NON_KNOB: &[(&str, &str)] = &[
    ("loom.note.chord", "read"),
    // Chord's step reader, shared, so it keeps Chord's key.
    ("loom.note.arpeggiator", "read"),
    ("loom.note.chord", "mode"),
    ("loom.note.strum", "direction"),
    ("loom.note.strum", "mode"),
    ("loom.note.hold", "length_mode"),
    ("loom.note.hold", "latch"),
    ("loom.note.hold", "mode"),
    ("loom.note.arpeggiator", "read"),
    ("loom.note.arpeggiator", "pattern"),
    ("loom.note.arpeggiator", "mode"),
    ("loom.note.repeat", "pattern"),
    ("loom.note.repeat", "time_mode"),
    ("loom.note.repeat", "mode"),
];

/// The note set's part of [`super::TIMES_FROM_0`].
pub(super) const TIMES_FROM_0: &[(&str, &str)] = &[("loom.note.strum", "time"), ("loom.note.variation", "delay")];

/// The note set's part of [`super::KEYS_NOT_FROM_LABELS`].
pub(super) const KEYS_NOT_FROM_LABELS: &[(&str, &str)] = &[
    // Left as they are by the audit's ruling (ADR-0076, Q9).
    ("loom.note.chord", "read"),
    // Chord's step reader, shared, so it keeps Chord's key.
    ("loom.note.arpeggiator", "read"),
    // A sharp note name: the label writes `#`, which a key cannot hold.
    ("loom.mod.note-values", "c_sharp"),
    ("loom.mod.note-values", "d_sharp"),
    ("loom.mod.note-values", "f_sharp"),
    ("loom.mod.note-values", "g_sharp"),
    ("loom.mod.note-values", "a_sharp"),
];

/// The note set's part of [`super::STREAMS`].
#[rustfmt::skip]
pub(super) const STREAMS: &[&crate::rand::Streams] = &[
    &crate::note::variation::VARIATION_STREAMS,
    &crate::note::strum::STRUM_STREAMS,
    &crate::note::arpeggiator::ARPEGGIATOR_STREAMS,
];
