//! The acoustic set's entries in the lists of `normals.rs`.

use kudelma_core::{InputKey, input};
use kudelma_modules::acoustic;

/// Breath length picks the source while the player has no leader.
const LUNGS: &str = "with no cable the player spends air on Turns or holds a drone on Endless (wind-instruments.md)";

/// The acoustic set's part of [`super::SWITCHED`].
pub(super) const SWITCHED: &[(InputKey, &str)] = &[
    (
        input!(acoustic::CYMBAL, "pedal"),
        "with no cable the Pedal knob is the foot, so a moved knob opens the plates (cymbal.md, Ports)",
    ),
    (
        input!(acoustic::DRUM, "pitch"),
        "each drum has a size of its own, so with no cable it plays its usual note (drum.md, Ports)",
    ),
    (input!(acoustic::BASSOON, "lungs"), LUNGS),
    (input!(acoustic::BASS_CLARINET, "lungs"), LUNGS),
    (input!(acoustic::CLARINET, "lungs"), LUNGS),
    (input!(acoustic::DUDUK, "lungs"), LUNGS),
    (input!(acoustic::FLUTE, "lungs"), LUNGS),
    (input!(acoustic::HORN, "lungs"), LUNGS),
    (input!(acoustic::OBOE, "lungs"), LUNGS),
    (input!(acoustic::OCARINA, "lungs"), LUNGS),
    (input!(acoustic::PAN_FLUTE, "lungs"), LUNGS),
    (input!(acoustic::PICCOLO, "lungs"), LUNGS),
    (input!(acoustic::SOPRANO_RECORDER, "lungs"), LUNGS),
    (input!(acoustic::TROMBONE, "lungs"), LUNGS),
    (input!(acoustic::TRUMPET, "lungs"), LUNGS),
    (input!(acoustic::TUBA, "lungs"), LUNGS),
    (input!(acoustic::SOPRANO_SAX, "lungs"), LUNGS),
    (input!(acoustic::ALTO_SAX, "lungs"), LUNGS),
    (input!(acoustic::TENOR_SAX, "lungs"), LUNGS),
    (input!(acoustic::BARITONE_SAX, "lungs"), LUNGS),
];
