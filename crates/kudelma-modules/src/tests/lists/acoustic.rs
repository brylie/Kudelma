//! The acoustic set's entries in the lists of `tests.rs`.

use crate::acoustic;
use kudelma_core::{ParamKey, param};

/// The acoustic set's part of [`super::MULTIPLES`]: how big it is and how long
/// it rings next to the real one are ratios.
pub(super) const MULTIPLES: &[ParamKey] = &[
    param!(acoustic::BARS, "ring"),
    param!(acoustic::BELLS, "ring"),
    param!(acoustic::CYMBAL, "ring"),
    param!(acoustic::CYMBAL, "size"),
    param!(acoustic::DRUM, "ring"),
    param!(acoustic::PLUCKED_STRING, "ring"),
    param!(acoustic::SHAKER, "settling"),
    param!(acoustic::SHAKER, "size"),
    param!(acoustic::SHAKER, "ring"),
];

/// The acoustic set's part of [`super::INSPECTOR_ONLY`]: Octave is set once
/// for a part, as a cello line under a violin's, and rarely played.
pub(super) const INSPECTOR_ONLY: &[ParamKey] = &[
    param!(acoustic::BARS, "octave"),
    param!(acoustic::BELLS, "octave"),
    param!(acoustic::BOWED_STRING, "octave"),
    param!(acoustic::DRUM, "octave"),
    param!(acoustic::PLUCKED_STRING, "octave"),
    param!(acoustic::STRING_SECTION, "octave"),
    param!(acoustic::BASSOON, "octave"),
    param!(acoustic::BASS_CLARINET, "octave"),
    param!(acoustic::CLARINET, "octave"),
    param!(acoustic::DUDUK, "octave"),
    param!(acoustic::FLUTE, "octave"),
    param!(acoustic::HORN, "octave"),
    param!(acoustic::OBOE, "octave"),
    param!(acoustic::OCARINA, "octave"),
    param!(acoustic::PAN_FLUTE, "octave"),
    param!(acoustic::PICCOLO, "octave"),
    param!(acoustic::SOPRANO_RECORDER, "octave"),
    param!(acoustic::TROMBONE, "octave"),
];

/// The acoustic set's part of [`super::NON_KNOB`].
pub(super) const NON_KNOB: &[ParamKey] = &[
    param!(acoustic::BARS, "instrument"),
    param!(acoustic::BARS, "let_ring"),
    param!(acoustic::BELLS, "instrument"),
    param!(acoustic::BELLS, "let_ring"),
    param!(acoustic::BOWED_STRING, "instrument"),
    param!(acoustic::BOWED_STRING, "technique"),
    param!(acoustic::BOWED_STRING, "bow_length"),
    param!(acoustic::CYMBAL, "instrument"),
    param!(acoustic::DRUM, "instrument"),
    param!(acoustic::PLUCKED_STRING, "instrument"),
    param!(acoustic::PLUCKED_STRING, "technique"),
    param!(acoustic::PLUCKED_STRING, "let_ring"),
    param!(acoustic::SHAKER, "instrument"),
    param!(acoustic::STRING_SECTION, "instrument"),
    param!(acoustic::STRING_SECTION, "technique"),
    param!(acoustic::STRING_SECTION, "bow_length"),
    param!(acoustic::STRING_SECTION, "players"),
    param!(acoustic::BASSOON, "technique"),
    param!(acoustic::BASSOON, "breath_length"),
    param!(acoustic::BASS_CLARINET, "technique"),
    param!(acoustic::BASS_CLARINET, "breath_length"),
    param!(acoustic::CLARINET, "technique"),
    param!(acoustic::CLARINET, "breath_length"),
    param!(acoustic::DUDUK, "technique"),
    param!(acoustic::DUDUK, "breath_length"),
    param!(acoustic::FLUTE, "technique"),
    param!(acoustic::FLUTE, "breath_length"),
    param!(acoustic::HORN, "technique"),
    param!(acoustic::HORN, "breath_length"),
    param!(acoustic::OBOE, "technique"),
    param!(acoustic::OBOE, "breath_length"),
    param!(acoustic::OCARINA, "technique"),
    param!(acoustic::OCARINA, "breath_length"),
    param!(acoustic::OCARINA, "vessel"),
    param!(acoustic::PAN_FLUTE, "technique"),
    param!(acoustic::PAN_FLUTE, "breath_length"),
    param!(acoustic::PICCOLO, "technique"),
    param!(acoustic::PICCOLO, "breath_length"),
    param!(acoustic::PICCOLO, "bore"),
    param!(acoustic::SOPRANO_RECORDER, "technique"),
    param!(acoustic::SOPRANO_RECORDER, "breath_length"),
    param!(acoustic::TROMBONE, "technique"),
    param!(acoustic::TROMBONE, "breath_length"),
];

/// The acoustic set's part of [`super::STREAMS`].
#[rustfmt::skip]
pub(super) const STREAMS: &[&crate::rand::Streams] = &[
    &acoustic::BOWED_STREAMS,
    &acoustic::CYMBAL_STREAMS,
    &acoustic::DRUM_STREAMS,
    &acoustic::SECTION_STREAMS,
    &acoustic::SHAKEN_STREAMS,
    &acoustic::BASSOON_STREAMS,
    &acoustic::BASS_CLARINET_STREAMS,
    &acoustic::CLARINET_STREAMS,
    &acoustic::DUDUK_STREAMS,
    &acoustic::FLUTE_STREAMS,
    &acoustic::HORN_STREAMS,
    &acoustic::OBOE_STREAMS,
    &acoustic::OCARINA_STREAMS,
    &acoustic::PAN_FLUTE_STREAMS,
    &acoustic::PICCOLO_STREAMS,
    &acoustic::SOPRANO_RECORDER_STREAMS,
    &acoustic::TROMBONE_STREAMS,
];
