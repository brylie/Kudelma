//! The acoustic set's entries in the lists of `tests.rs`.

use crate::acoustic;
use kudelma_core::{ParamKey, param};

/// The acoustic set's part of [`super::MULTIPLES`]: how big it is and how long
/// it rings next to the real one are ratios. The
/// speed of the stick over the distance of the notches is how often it ticks, which
/// is heard as a frequency is.
pub(super) const MULTIPLES: &[ParamKey] = &[
    param!(acoustic::BARS_AND_BELLS, "ring"),
    param!(acoustic::CYMBAL, "ring"),
    param!(acoustic::CYMBAL, "size"),
    param!(acoustic::DRUM, "ring"),
    param!(acoustic::PLUCKED_STRING, "ring"),
    param!(acoustic::SHAKER_AND_SCRAPER, "settling"),
    param!(acoustic::SHAKER_AND_SCRAPER, "notches"),
    param!(acoustic::SHAKER_AND_SCRAPER, "stroke"),
    param!(acoustic::SHAKER_AND_SCRAPER, "size"),
    param!(acoustic::SHAKER_AND_SCRAPER, "ring"),
];

/// The acoustic set's part of [`super::NON_KNOB`].
pub(super) const NON_KNOB: &[ParamKey] = &[
    param!(acoustic::BARS_AND_BELLS, "instrument"),
    param!(acoustic::BARS_AND_BELLS, "let_ring"),
    param!(acoustic::BOWED_STRING, "instrument"),
    param!(acoustic::BOWED_STRING, "technique"),
    param!(acoustic::BOWED_STRING, "bow_length"),
    param!(acoustic::CYMBAL, "instrument"),
    param!(acoustic::DRUM, "instrument"),
    param!(acoustic::PLUCKED_STRING, "instrument"),
    param!(acoustic::PLUCKED_STRING, "technique"),
    param!(acoustic::PLUCKED_STRING, "let_ring"),
    param!(acoustic::SHAKER_AND_SCRAPER, "instrument"),
    param!(acoustic::STRING_SECTION, "instrument"),
    param!(acoustic::STRING_SECTION, "technique"),
    param!(acoustic::STRING_SECTION, "bow_length"),
    param!(acoustic::STRING_SECTION, "players"),
];

/// The acoustic set's part of [`super::STREAMS`].
#[rustfmt::skip]
pub(super) const STREAMS: &[&crate::rand::Streams] = &[
    &acoustic::BOWED_STREAMS,
    &acoustic::CYMBAL_STREAMS,
    &acoustic::DRUM_STREAMS,
    &acoustic::SECTION_STREAMS,
    &acoustic::SHAKEN_STREAMS,
];
