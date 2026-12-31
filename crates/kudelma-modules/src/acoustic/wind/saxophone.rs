//! The mouthpiece controls common to the four saxophones.
//! Each instrument chooses its own panel, movement and player.

use super::*;

/// The inspector keeps all the movements within reach on every size.
pub(super) const PARAMS: [ParamSpec; 10] = [
    reed_pressure(0.54),
    fraction(
        "reed_opening",
        "Reed opening",
        "The gap at rest. A wider opening uses more air and takes more pressure to \
                close.",
        [0.15, 0.85],
        0.5,
    ),
    share(
        "jaw_drop",
        "Jaw drop",
        "How far the lower jaw falls. Ease it down to lower the note and lift it to \
                return to the key.",
        0.0,
    ),
    share(
        "subtone",
        "Subtone",
        "How much the lip cushions the reed. Raise it for a softer sound with more air \
                and fewer high harmonics.",
        0.0,
    ),
    share(
        "growl",
        "Growl",
        "How strongly the player hums into the mouthpiece. Listen for a rough edge on \
                the note.",
        0.0,
    ),
    control(
        "jaw_vibrato",
        "Jaw vibrato",
        "How far the jaw rocks the pitch either way after the attack. At zero you still \
                hear small changes in the breath.",
        "cents",
        [0.0, 35.0],
        0.0,
    )
    .smooth(GLIDE)
    .reads_zero_as("0 cents"),
    TECHNIQUE,
    LENGTH,
    SEED,
    OCTAVE,
];

/// Bind each key to the descriptor of the instrument being played.
macro_rules! bind {
    ($descriptor:ident) => {
        /// Number of continuous controls.
        const KNOBS: usize = 6;
        const PRESSURE: usize = param_index!($descriptor, "pressure");
        const REED_OPENING: usize = param_index!($descriptor, "reed_opening");
        const JAW_DROP: usize = param_index!($descriptor, "jaw_drop");
        const SUBTONE: usize = param_index!($descriptor, "subtone");
        const GROWL: usize = param_index!($descriptor, "growl");
        const JAW_VIBRATO: usize = param_index!($descriptor, "jaw_vibrato");

        /// Translate the patch controls to the instrument's physical quantities.
        #[inline]
        fn settings(p: &[f32]) -> Settings {
            Settings {
                pressure: p[PRESSURE],
                reed_opening: p[REED_OPENING],
                jaw_drop: p[JAW_DROP],
                subtone: p[SUBTONE],
                growl: p[GROWL],
                jaw_vibrato: p[JAW_VIBRATO],
            }
        }
    };
}

pub(super) use bind;
