//! The acoustic set's entries in the lists of `normals.rs`.

use kudelma_core::{InputKey, input};
use kudelma_modules::acoustic;

/// Breath length picks the source while the player has no leader.
const LUNGS: &str = "with no cable the player spends air on Turns or holds a drone on Endless (wind-instruments.md)";

/// A pitch cable takes the place of the local tuning knob.
const MALLET: &str = "Tune supplies the note when Pitch is empty (bars-and-bells.md)";

/// The acoustic set's part of [`super::SWITCHED`].
pub(super) const SWITCHED: &[(InputKey, &str)] = &[
    (input!(acoustic::MARIMBA, "pitch"), MALLET),
    (input!(acoustic::XYLOPHONE, "pitch"), MALLET),
    (input!(acoustic::VIBRAPHONE, "pitch"), MALLET),
    (input!(acoustic::GLOCKENSPIEL, "pitch"), MALLET),
    (input!(acoustic::TUBULAR_BELLS, "pitch"), MALLET),
    (input!(acoustic::HAND_CHIMES, "pitch"), MALLET),
    (input!(acoustic::TUBULAR_GLOCKENSPIEL, "pitch"), MALLET),
    (input!(acoustic::BALAFON, "pitch"), MALLET),
    (
        input!(acoustic::CYMBAL, "pedal"),
        "with no cable the Pedal knob is the foot, so a moved knob opens the plates (cymbal.md, Ports)",
    ),
    (
        input!(acoustic::KICK, "pitch"),
        "Tune supplies the note when Pitch is empty (drum.md)",
    ),
    (
        input!(acoustic::SNARE, "pitch"),
        "Tune supplies the note when Pitch is empty (drum.md)",
    ),
    (
        input!(acoustic::TOM, "pitch"),
        "Tune supplies the note when Pitch is empty (drum.md)",
    ),
    (
        input!(acoustic::RIM, "pitch"),
        "Tune supplies the note when Pitch is empty (drum.md)",
    ),
    (
        input!(acoustic::BASS_DRUM, "pitch"),
        "Tune supplies the note when Pitch is empty (drum.md)",
    ),
    (
        input!(acoustic::TIMPANI, "pitch"),
        "Tune supplies the note when Pitch is empty (drum.md)",
    ),
    (
        input!(acoustic::FRAME_DRUM, "pitch"),
        "Tune supplies the note when Pitch is empty (drum.md)",
    ),
    (
        input!(acoustic::HAND_DRUM, "pitch"),
        "Tune supplies the note when Pitch is empty (drum.md)",
    ),
    (
        input!(acoustic::DJEMBE, "pitch"),
        "Tune supplies the note when Pitch is empty (drum.md)",
    ),
    (
        input!(acoustic::BONGO, "pitch"),
        "Tune supplies the note when Pitch is empty (drum.md)",
    ),
    (
        input!(acoustic::TABLA, "pitch"),
        "Tune supplies the note when Pitch is empty (drum.md)",
    ),
    (
        input!(acoustic::HAT, "open"),
        "Open sets the gap when the jack is empty (drum.md)",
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
