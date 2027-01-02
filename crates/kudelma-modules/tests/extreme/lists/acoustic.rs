//! The acoustic set's entries in the lists of `extreme.rs`.

use super::super::*;
use kudelma_core::{input, param};
use kudelma_modules::acoustic;

/// Why a huge gate leaves a struck bar ringing.
const STRIKE_RINGS: &str = "A huge gate is a real rising edge, so it really strikes, with the pitch and the velocity \
                            read at that moment, and the bar rings on for seconds, as a real one does.";

/// Why a huge pitch or velocity changes a struck bar past its own note.
const STRIKE_KEEPS: &str = "A strike reads the pitch and the velocity. A huge one is held to the highest note or a full \
                            blow, so that note really sounds, and the bar rings on into the notes after it.";

/// Why a huge gate leaves a plucked string ringing.
const PLUCK_RINGS: &str = "A huge gate is a real rising edge, so it really plucks, and the string rings on for seconds, \
                           as a real one does.";

/// Why a huge pitch changes a plucked string after it is gone.
const BEND_KEEPS: &str = "The string follows its pitch, so a huge one really bends it to its highest note, where the \
                          waves on it die away much sooner.";

/// Why a huge velocity changes a plucked string after it is gone.
const PLUCK_KEEPS: &str = "A pluck reads the velocity. A huge one is held to a full pull, and the string that was \
                           pulled that far rings on.";

/// Why a huge gate leaves a drum ringing.
const STROKE_RINGS: &str = "A huge gate is a real rising edge, so it really strikes, and the skin rings on for a \
                            second or more, as a real one does.";

/// A full stroke lasts past the settling window on the larger skins.
const CONTACT_RINGS: &str = "A huge velocity makes a full stroke. The head and the lower band of the hand or \
                              mallet contact still sound at the end of the settling time.";

/// Both agogô bells last beyond the settling time. Compare every
/// sample with a full hit in `an_extreme_agogo_stroke_is_a_normal_full_hit`.
const BELL_RINGS: &str = "A large gate triggers a stroke and a large velocity gives full force. The selected \
                          bell still rings a quarter second later.";

/// Why a huge gate, velocity, or pedal leaves a cymbal ringing.
const PLATES_RING: &str = "A huge gate is a real rising edge and a huge velocity a full stroke, so the stick really \
                           strikes, and a huge pedal is held to closed, so the plates really clap. The plates ring \
                           on after it, as real ones do, with a hiss drawn from the next random numbers.";

/// Why a huge gate, velocity, or motion leaves a shaken instrument playing other hits.
const HITS_MOVE_ON: &str = "A huge gate is a real rising edge, a huge velocity a full stroke, and a huge motion a hard \
                            throw, so the beads or the stick really hit. Each hit draws the next random numbers, so \
                            the hits after it are others of the same kind.";

/// Why a huge gate leaves beads settling.
const BEADS_SETTLE: &str = "A huge gate and a huge motion really throw the beads, which take up to half a second to \
                            settle, and bells ring on after that. The peas of the maracas fall back and bounce \
                            again, the last of them 363 ms after the throw. The shaker also returns. Its output \
                            matches an ordinary throw sample for sample in \
                            `the_shaker_settles_like_an_ordinary_throw_after_huge_inputs`. All come to rest, as \
                            `a_hard_throw_ends_in_silence` checks in kudelma-dsp.";

/// Why a huge input leaves a bowed string in another part of its swing.
const BOW_MOVES_ON: &str = "A huge gate or arm really draws the bow, a huge velocity draws it at full speed, and a huge \
                            pitch bends the note to its highest. So the bow stands elsewhere after it, and the string \
                            is in another part of its swing, which a bow keeps going for as long as it is drawn.";

/// Why a huge gate leaves a bowed string sounding after it.
const BOWED_RINGS: &str = "A huge gate is a real rising edge, so it really starts a note. A short stroke is played to \
                           its end, a plucked string rings on, and the bow stays where it was drawn to.";

/// A real stroke can still be heard in a different part of the wave.
/// Check the exact sound against the same change at the input limits
/// in `an_extreme_gesture_sounds_exactly_like_the_limit`.
const WIND_MOVES_ON: &str = "A huge gate starts or releases a note. Pitch slides to one end of the bore, velocity \
                             changes the pressure and Lungs can start an inhale. They leave the wave and the \
                             player's air in a different state while the note rings out.";

/// The acoustic set's part of [`super::EXCEPTIONS`].
pub(super) const EXCEPTIONS: &[(kudelma_core::InputKey, &str)] = &[
    (input!(acoustic::BARS, "gate"), STRIKE_RINGS),
    (input!(acoustic::BARS, "pitch"), STRIKE_KEEPS),
    (input!(acoustic::BARS, "velocity"), STRIKE_KEEPS),
    (input!(acoustic::BELLS, "gate"), STRIKE_RINGS),
    (input!(acoustic::BELLS, "pitch"), STRIKE_KEEPS),
    (input!(acoustic::BELLS, "velocity"), STRIKE_KEEPS),
    (input!(acoustic::MARIMBA, "gate"), STRIKE_RINGS),
    (input!(acoustic::MARIMBA, "pitch"), STRIKE_KEEPS),
    (input!(acoustic::MARIMBA, "velocity"), STRIKE_KEEPS),
    (input!(acoustic::XYLOPHONE, "gate"), STRIKE_RINGS),
    (input!(acoustic::XYLOPHONE, "pitch"), STRIKE_KEEPS),
    (input!(acoustic::XYLOPHONE, "velocity"), STRIKE_KEEPS),
    (input!(acoustic::VIBRAPHONE, "gate"), STRIKE_RINGS),
    (input!(acoustic::VIBRAPHONE, "pitch"), STRIKE_KEEPS),
    (input!(acoustic::VIBRAPHONE, "velocity"), STRIKE_KEEPS),
    (input!(acoustic::GLOCKENSPIEL, "gate"), STRIKE_RINGS),
    (input!(acoustic::GLOCKENSPIEL, "pitch"), STRIKE_KEEPS),
    (input!(acoustic::GLOCKENSPIEL, "velocity"), STRIKE_KEEPS),
    (input!(acoustic::TUBULAR_BELLS, "gate"), STRIKE_RINGS),
    (input!(acoustic::HAND_CHIMES, "gate"), STRIKE_RINGS),
    (input!(acoustic::TUBULAR_GLOCKENSPIEL, "gate"), STRIKE_RINGS),
    (input!(acoustic::BALAFON, "gate"), STRIKE_RINGS),
    (input!(acoustic::TUBULAR_BELLS, "pitch"), STRIKE_KEEPS),
    (input!(acoustic::HAND_CHIMES, "pitch"), STRIKE_KEEPS),
    (input!(acoustic::TUBULAR_GLOCKENSPIEL, "pitch"), STRIKE_KEEPS),
    (input!(acoustic::BALAFON, "pitch"), STRIKE_KEEPS),
    (input!(acoustic::TUBULAR_BELLS, "velocity"), STRIKE_KEEPS),
    (input!(acoustic::HAND_CHIMES, "velocity"), STRIKE_KEEPS),
    (input!(acoustic::TUBULAR_GLOCKENSPIEL, "velocity"), STRIKE_KEEPS),
    (input!(acoustic::BALAFON, "velocity"), STRIKE_KEEPS),
    (input!(acoustic::BOWED_STRING, "pitch"), BOW_MOVES_ON),
    (input!(acoustic::BOWED_STRING, "gate"), BOW_MOVES_ON),
    (input!(acoustic::BOWED_STRING, "velocity"), BOW_MOVES_ON),
    (input!(acoustic::BOWED_STRING, "arm"), BOW_MOVES_ON),
    (input!(acoustic::VIOLIN, "pitch"), BOW_MOVES_ON),
    (input!(acoustic::VIOLIN, "gate"), BOW_MOVES_ON),
    (input!(acoustic::VIOLIN, "velocity"), BOW_MOVES_ON),
    (input!(acoustic::VIOLIN, "arm"), BOW_MOVES_ON),
    (input!(acoustic::VIOLA, "pitch"), BOW_MOVES_ON),
    (input!(acoustic::VIOLA, "gate"), BOW_MOVES_ON),
    (input!(acoustic::VIOLA, "velocity"), BOW_MOVES_ON),
    (input!(acoustic::VIOLA, "arm"), BOW_MOVES_ON),
    (input!(acoustic::CELLO, "pitch"), BOW_MOVES_ON),
    (input!(acoustic::CELLO, "gate"), BOW_MOVES_ON),
    (input!(acoustic::CELLO, "arm"), BOW_MOVES_ON),
    (input!(acoustic::DOUBLE_BASS, "pitch"), BOW_MOVES_ON),
    (input!(acoustic::DOUBLE_BASS, "gate"), BOW_MOVES_ON),
    (input!(acoustic::DOUBLE_BASS, "velocity"), BOW_MOVES_ON),
    (input!(acoustic::DOUBLE_BASS, "arm"), BOW_MOVES_ON),
    (input!(acoustic::VIOLA_DA_GAMBA, "pitch"), BOW_MOVES_ON),
    (input!(acoustic::VIOLA_DA_GAMBA, "gate"), BOW_MOVES_ON),
    (input!(acoustic::VIOLA_DA_GAMBA, "velocity"), BOW_MOVES_ON),
    (input!(acoustic::VIOLA_DA_GAMBA, "arm"), BOW_MOVES_ON),
    (input!(acoustic::ERHU, "pitch"), BOW_MOVES_ON),
    (input!(acoustic::ERHU, "gate"), BOW_MOVES_ON),
    (input!(acoustic::ERHU, "velocity"), BOW_MOVES_ON),
    (input!(acoustic::ERHU, "arm"), BOW_MOVES_ON),
    (input!(acoustic::CYMBAL, "gate"), PLATES_RING),
    (input!(acoustic::CYMBAL, "velocity"), PLATES_RING),
    (input!(acoustic::TOM, "gate"), STROKE_RINGS),
    (input!(acoustic::BASS_DRUM, "gate"), STROKE_RINGS),
    (input!(acoustic::TIMPANI, "gate"), STROKE_RINGS),
    (input!(acoustic::TIMPANI, "velocity"), CONTACT_RINGS),
    (input!(acoustic::FRAME_DRUM, "velocity"), CONTACT_RINGS),
    (input!(acoustic::FRAME_DRUM, "gate"), STROKE_RINGS),
    (input!(acoustic::HAND_DRUM, "gate"), STROKE_RINGS),
    (input!(acoustic::BONGO, "gate"), STROKE_RINGS),
    (input!(acoustic::DJEMBE, "gate"), STROKE_RINGS),
    (input!(acoustic::TABLA, "gate"), STROKE_RINGS),
    (input!(acoustic::AGOGO, "gate"), BELL_RINGS),
    (input!(acoustic::AGOGO, "velocity"), BELL_RINGS),
    (input!(acoustic::HAT, "gate"), PLATES_RING),
    (input!(acoustic::HAT, "velocity"), PLATES_RING),
    (input!(acoustic::CRASH, "gate"), PLATES_RING),
    (input!(acoustic::CRASH, "velocity"), PLATES_RING),
    (input!(acoustic::RIDE, "gate"), PLATES_RING),
    (input!(acoustic::RIDE, "velocity"), PLATES_RING),
    (input!(acoustic::PLUCKED_STRING, "gate"), PLUCK_RINGS),
    (input!(acoustic::PLUCKED_STRING, "pitch"), BEND_KEEPS),
    (input!(acoustic::PLUCKED_STRING, "velocity"), PLUCK_KEEPS),
    (input!(acoustic::NYLON_GUITAR, "pitch"), BEND_KEEPS),
    (input!(acoustic::STEEL_GUITAR, "pitch"), BEND_KEEPS),
    (input!(acoustic::STEEL_GUITAR, "velocity"), PLUCK_KEEPS),
    (input!(acoustic::HARP, "gate"), PLUCK_RINGS),
    (input!(acoustic::HARP, "pitch"), BEND_KEEPS),
    (input!(acoustic::HARP, "velocity"), PLUCK_KEEPS),
    (input!(acoustic::LUTE, "pitch"), BEND_KEEPS),
    (input!(acoustic::LUTE, "velocity"), PLUCK_KEEPS),
    (input!(acoustic::KOTO, "gate"), PLUCK_RINGS),
    (input!(acoustic::KOTO, "pitch"), BEND_KEEPS),
    (input!(acoustic::KOTO, "velocity"), PLUCK_KEEPS),
    (input!(acoustic::KORA, "gate"), PLUCK_RINGS),
    (input!(acoustic::KORA, "pitch"), BEND_KEEPS),
    (input!(acoustic::KORA, "velocity"), PLUCK_KEEPS),
    (input!(acoustic::SHAKER, "gate"), HITS_MOVE_ON),
    (input!(acoustic::SHAKER, "velocity"), HITS_MOVE_ON),
    (input!(acoustic::SHAKER, "motion"), HITS_MOVE_ON),
    (input!(acoustic::STRING_SECTION, "pitch"), BOW_MOVES_ON),
    (input!(acoustic::STRING_SECTION, "gate"), BOW_MOVES_ON),
    (input!(acoustic::STRING_SECTION, "arm"), BOW_MOVES_ON),
    (input!(acoustic::STRING_SECTION, "velocity"), BOW_MOVES_ON),
    (input!(acoustic::BASSOON, "pitch"), WIND_MOVES_ON),
    (input!(acoustic::BASSOON, "gate"), WIND_MOVES_ON),
    (input!(acoustic::BASSOON, "lungs"), WIND_MOVES_ON),
    (input!(acoustic::BASS_CLARINET, "pitch"), WIND_MOVES_ON),
    (input!(acoustic::BASS_CLARINET, "gate"), WIND_MOVES_ON),
    (input!(acoustic::BASS_CLARINET, "velocity"), WIND_MOVES_ON),
    (input!(acoustic::CLARINET, "pitch"), WIND_MOVES_ON),
    (input!(acoustic::CLARINET, "gate"), WIND_MOVES_ON),
    (input!(acoustic::CLARINET, "velocity"), WIND_MOVES_ON),
    (input!(acoustic::CLARINET, "lungs"), WIND_MOVES_ON),
    (input!(acoustic::DUDUK, "pitch"), WIND_MOVES_ON),
    (input!(acoustic::DUDUK, "gate"), WIND_MOVES_ON),
    (input!(acoustic::DUDUK, "lungs"), WIND_MOVES_ON),
    (input!(acoustic::FLUTE, "pitch"), WIND_MOVES_ON),
    (input!(acoustic::FLUTE, "gate"), WIND_MOVES_ON),
    (input!(acoustic::FLUTE, "lungs"), WIND_MOVES_ON),
    (input!(acoustic::HORN, "pitch"), WIND_MOVES_ON),
    (input!(acoustic::HORN, "gate"), WIND_MOVES_ON),
    (input!(acoustic::HORN, "lungs"), WIND_MOVES_ON),
    (input!(acoustic::OBOE, "pitch"), WIND_MOVES_ON),
    (input!(acoustic::OBOE, "gate"), WIND_MOVES_ON),
    (input!(acoustic::OBOE, "lungs"), WIND_MOVES_ON),
    (input!(acoustic::OCARINA, "pitch"), WIND_MOVES_ON),
    (input!(acoustic::OCARINA, "lungs"), WIND_MOVES_ON),
    (input!(acoustic::PICCOLO, "pitch"), WIND_MOVES_ON),
    (input!(acoustic::PICCOLO, "gate"), WIND_MOVES_ON),
    (input!(acoustic::TROMBONE, "pitch"), WIND_MOVES_ON),
    (input!(acoustic::TROMBONE, "gate"), WIND_MOVES_ON),
    (input!(acoustic::TROMBONE, "velocity"), WIND_MOVES_ON),
    (input!(acoustic::TROMBONE, "lungs"), WIND_MOVES_ON),
    (input!(acoustic::ALTO_SAX, "pitch"), WIND_MOVES_ON),
    (input!(acoustic::ALTO_SAX, "gate"), WIND_MOVES_ON),
    (input!(acoustic::ALTO_SAX, "lungs"), WIND_MOVES_ON),
    (input!(acoustic::BARITONE_SAX, "pitch"), WIND_MOVES_ON),
    (input!(acoustic::BARITONE_SAX, "gate"), WIND_MOVES_ON),
    (input!(acoustic::BARITONE_SAX, "lungs"), WIND_MOVES_ON),
    (input!(acoustic::SOPRANO_SAX, "pitch"), WIND_MOVES_ON),
    (input!(acoustic::SOPRANO_SAX, "gate"), WIND_MOVES_ON),
    (input!(acoustic::SOPRANO_SAX, "lungs"), WIND_MOVES_ON),
    (input!(acoustic::TENOR_SAX, "pitch"), WIND_MOVES_ON),
    (input!(acoustic::TENOR_SAX, "gate"), WIND_MOVES_ON),
    (input!(acoustic::TENOR_SAX, "velocity"), WIND_MOVES_ON),
    (input!(acoustic::TENOR_SAX, "lungs"), WIND_MOVES_ON),
    (input!(acoustic::TUBA, "pitch"), WIND_MOVES_ON),
    (input!(acoustic::TUBA, "gate"), WIND_MOVES_ON),
    (input!(acoustic::TUBA, "lungs"), WIND_MOVES_ON),
];

/// A pluck or stroke that still sounds after the settling time. Some
/// instruments recover on a particular technique or when damped.
macro_rules! strike_run {
    ($instrument:ident, $inputs:ident, $reason:ident $(, $name:literal, $value:literal)?) => {
        AllInputException {
            module: acoustic::$instrument.id,
            inputs: Inputs::$inputs,
            settings: &[$((param!(acoustic::$instrument, $name), $value))?],
            reason: $reason,
        }
    };
}

/// Only these strokes on the busy signal still sound different after
/// the settling time. Shorter strokes can have died away by then.
macro_rules! wind_stroke {
    ($instrument:ident, $technique:literal) => {
        AllInputException {
            module: acoustic::$instrument.id,
            inputs: Inputs::Busy,
            settings: &[(param!(acoustic::$instrument, "technique"), $technique)],
            reason: WIND_MOVES_ON,
        }
    };
}

/// The acoustic set's part of [`super::ALL_INPUT_EXCEPTIONS`].
pub(super) const ALL_INPUT_EXCEPTIONS: &[AllInputException] = &[
    strike_run!(BARS, Any, STRIKE_RINGS, "let_ring", 1.0),
    strike_run!(BARS, Busy, STRIKE_KEEPS, "let_ring", 0.0),
    strike_run!(BELLS, Any, STRIKE_RINGS, "let_ring", 1.0),
    strike_run!(BELLS, Busy, STRIKE_KEEPS, "let_ring", 0.0),
    strike_run!(MARIMBA, Any, STRIKE_RINGS, "let_ring", 1.0),
    strike_run!(MARIMBA, Busy, STRIKE_KEEPS, "let_ring", 0.0),
    strike_run!(XYLOPHONE, Any, STRIKE_RINGS, "let_ring", 1.0),
    strike_run!(XYLOPHONE, Busy, STRIKE_KEEPS, "let_ring", 0.0),
    strike_run!(VIBRAPHONE, Any, STRIKE_RINGS, "let_ring", 1.0),
    strike_run!(VIBRAPHONE, Busy, STRIKE_KEEPS, "let_ring", 0.0),
    strike_run!(GLOCKENSPIEL, Any, STRIKE_RINGS, "let_ring", 1.0),
    strike_run!(GLOCKENSPIEL, Busy, STRIKE_KEEPS, "let_ring", 0.0),
    strike_run!(TUBULAR_BELLS, Any, STRIKE_RINGS, "let_ring", 1.0),
    strike_run!(HAND_CHIMES, Any, STRIKE_RINGS, "let_ring", 1.0),
    strike_run!(TUBULAR_GLOCKENSPIEL, Any, STRIKE_RINGS, "let_ring", 1.0),
    strike_run!(BALAFON, Any, STRIKE_RINGS, "let_ring", 1.0),
    strike_run!(TUBULAR_BELLS, Busy, STRIKE_KEEPS, "let_ring", 0.0),
    strike_run!(HAND_CHIMES, Busy, STRIKE_KEEPS, "let_ring", 0.0),
    strike_run!(TUBULAR_GLOCKENSPIEL, Busy, STRIKE_KEEPS, "let_ring", 0.0),
    strike_run!(BALAFON, Busy, STRIKE_KEEPS, "let_ring", 0.0),
    AllInputException {
        module: acoustic::CYMBAL.id,
        inputs: Inputs::Busy,
        settings: &[],
        reason: PLATES_RING,
    },
    strike_run!(TOM, Default, STROKE_RINGS),
    strike_run!(BASS_DRUM, Default, STROKE_RINGS),
    strike_run!(TIMPANI, Default, STROKE_RINGS),
    strike_run!(TIMPANI, Busy, CONTACT_RINGS),
    strike_run!(FRAME_DRUM, Default, STROKE_RINGS),
    strike_run!(FRAME_DRUM, Busy, CONTACT_RINGS),
    strike_run!(DJEMBE, Default, STROKE_RINGS, "stroke", 0.0),
    strike_run!(DJEMBE, Default, STROKE_RINGS, "stroke", 1.0),
    strike_run!(HAND_DRUM, Default, STROKE_RINGS),
    strike_run!(HAND_DRUM, Busy, CONTACT_RINGS),
    strike_run!(BONGO, Default, STROKE_RINGS, "stroke", 0.0),
    strike_run!(BONGO, Default, STROKE_RINGS, "stroke", 2.0),
    strike_run!(TABLA, Default, STROKE_RINGS, "stroke", 0.0),
    strike_run!(TABLA, Default, STROKE_RINGS, "stroke", 1.0),
    strike_run!(TABLA, Default, STROKE_RINGS, "stroke", 2.0),
    strike_run!(AGOGO, Any, BELL_RINGS),
    strike_run!(HAT, Busy, PLATES_RING),
    strike_run!(CRASH, Any, PLATES_RING),
    strike_run!(RIDE, Any, PLATES_RING),
    strike_run!(PLUCKED_STRING, Default, PLUCK_RINGS, "let_ring", 1.0),
    strike_run!(PLUCKED_STRING, Busy, PLUCK_RINGS),
    strike_run!(NYLON_GUITAR, Default, PLUCK_RINGS, "let_ring", 1.0),
    strike_run!(NYLON_GUITAR, Busy, PLUCK_RINGS, "technique", 0.0),
    strike_run!(NYLON_GUITAR, Busy, PLUCK_RINGS, "technique", 2.0),
    strike_run!(STEEL_GUITAR, Default, PLUCK_RINGS, "let_ring", 1.0),
    strike_run!(STEEL_GUITAR, Busy, PLUCK_RINGS, "technique", 0.0),
    strike_run!(STEEL_GUITAR, Busy, PLUCK_RINGS, "technique", 2.0),
    strike_run!(HARP, Default, PLUCK_RINGS, "let_ring", 1.0),
    strike_run!(HARP, Busy, PLUCK_RINGS),
    strike_run!(LUTE, Default, PLUCK_RINGS, "let_ring", 1.0),
    strike_run!(LUTE, Busy, PLUCK_RINGS, "technique", 0.0),
    strike_run!(LUTE, Busy, PLUCK_RINGS, "technique", 2.0),
    strike_run!(KOTO, Default, PLUCK_RINGS, "let_ring", 1.0),
    strike_run!(KOTO, Busy, PLUCK_RINGS, "let_ring", 1.0),
    strike_run!(KORA, Default, PLUCK_RINGS, "let_ring", 1.0),
    strike_run!(KORA, Busy, PLUCK_RINGS),
    AllInputException {
        module: acoustic::SHAKER.id,
        inputs: Inputs::Busy,
        settings: &[],
        reason: HITS_MOVE_ON,
    },
    AllInputException {
        module: acoustic::SHAKER.id,
        inputs: Inputs::Default,
        settings: &[(param!(acoustic::SHAKER, "instrument"), 0.0)],
        reason: BEADS_SETTLE,
    },
    AllInputException {
        module: acoustic::SHAKER.id,
        inputs: Inputs::Default,
        settings: &[(param!(acoustic::SHAKER, "instrument"), 1.0)],
        reason: BEADS_SETTLE,
    },
    AllInputException {
        module: acoustic::SHAKER.id,
        inputs: Inputs::Default,
        settings: &[(param!(acoustic::SHAKER, "instrument"), 2.0)],
        reason: BEADS_SETTLE,
    },
    AllInputException {
        module: acoustic::SHAKER.id,
        inputs: Inputs::Default,
        settings: &[(param!(acoustic::SHAKER, "instrument"), 3.0)],
        reason: BEADS_SETTLE,
    },
    strike_run!(BOWED_STRING, Busy, BOW_MOVES_ON),
    strike_run!(BOWED_STRING, Default, BOWED_RINGS),
    strike_run!(VIOLIN, Busy, BOW_MOVES_ON),
    strike_run!(VIOLIN, Default, BOWED_RINGS),
    strike_run!(VIOLA, Busy, BOW_MOVES_ON),
    strike_run!(VIOLA, Default, BOWED_RINGS),
    strike_run!(CELLO, Busy, BOW_MOVES_ON),
    strike_run!(CELLO, Default, BOWED_RINGS),
    strike_run!(DOUBLE_BASS, Busy, BOW_MOVES_ON),
    strike_run!(DOUBLE_BASS, Default, BOWED_RINGS),
    strike_run!(VIOLA_DA_GAMBA, Busy, BOW_MOVES_ON),
    strike_run!(VIOLA_DA_GAMBA, Default, BOWED_RINGS),
    strike_run!(ERHU, Busy, BOW_MOVES_ON),
    // A plucked erhu has already settled.
    strike_run!(ERHU, Default, BOWED_RINGS, "technique", 0.0),
    strike_run!(ERHU, Default, BOWED_RINGS, "technique", 1.0),
    strike_run!(ERHU, Default, BOWED_RINGS, "technique", 2.0),
    strike_run!(ERHU, Default, BOWED_RINGS, "technique", 3.0),
    strike_run!(ERHU, Default, BOWED_RINGS, "technique", 4.0),
    strike_run!(ERHU, Default, BOWED_RINGS, "technique", 5.0),
    strike_run!(ERHU, Default, BOWED_RINGS, "technique", 6.0),
    strike_run!(ERHU, Default, BOWED_RINGS, "technique", 7.0),
    AllInputException {
        module: acoustic::STRING_SECTION.id,
        inputs: Inputs::Busy,
        settings: &[],
        reason: BOW_MOVES_ON,
    },
    AllInputException {
        module: acoustic::STRING_SECTION.id,
        inputs: Inputs::Default,
        settings: &[(param!(acoustic::STRING_SECTION, "technique"), 1.0)],
        reason: BOWED_RINGS,
    },
    AllInputException {
        module: acoustic::STRING_SECTION.id,
        inputs: Inputs::Default,
        settings: &[(param!(acoustic::STRING_SECTION, "technique"), 2.0)],
        reason: BOWED_RINGS,
    },
    AllInputException {
        module: acoustic::STRING_SECTION.id,
        inputs: Inputs::Default,
        settings: &[(param!(acoustic::STRING_SECTION, "technique"), 3.0)],
        reason: BOWED_RINGS,
    },
    AllInputException {
        module: acoustic::STRING_SECTION.id,
        inputs: Inputs::Default,
        settings: &[(param!(acoustic::STRING_SECTION, "technique"), 4.0)],
        reason: BOWED_RINGS,
    },
    AllInputException {
        module: acoustic::STRING_SECTION.id,
        inputs: Inputs::Default,
        settings: &[(param!(acoustic::STRING_SECTION, "technique"), 5.0)],
        reason: BOWED_RINGS,
    },
    AllInputException {
        module: acoustic::STRING_SECTION.id,
        inputs: Inputs::Default,
        settings: &[(param!(acoustic::STRING_SECTION, "technique"), 8.0)],
        reason: BOWED_RINGS,
    },
    wind_stroke!(BASSOON, 0.0),
    wind_stroke!(BASSOON, 1.0),
    wind_stroke!(BASSOON, 2.0),
    wind_stroke!(BASSOON, 3.0),
    wind_stroke!(BASS_CLARINET, 0.0),
    wind_stroke!(BASS_CLARINET, 1.0),
    wind_stroke!(BASS_CLARINET, 2.0),
    wind_stroke!(CLARINET, 0.0),
    wind_stroke!(CLARINET, 1.0),
    wind_stroke!(CLARINET, 2.0),
    AllInputException {
        module: acoustic::DUDUK.id,
        inputs: Inputs::Busy,
        settings: &[],
        reason: WIND_MOVES_ON,
    },
    wind_stroke!(FLUTE, 0.0),
    wind_stroke!(FLUTE, 1.0),
    wind_stroke!(FLUTE, 2.0),
    wind_stroke!(FLUTE, 3.0),
    wind_stroke!(HORN, 0.0),
    wind_stroke!(HORN, 1.0),
    wind_stroke!(HORN, 2.0),
    wind_stroke!(HORN, 3.0),
    wind_stroke!(OBOE, 0.0),
    wind_stroke!(OBOE, 1.0),
    wind_stroke!(OBOE, 2.0),
    wind_stroke!(OBOE, 3.0),
    wind_stroke!(OCARINA, 0.0),
    wind_stroke!(OCARINA, 1.0),
    wind_stroke!(OCARINA, 2.0),
    wind_stroke!(OCARINA, 3.0),
    wind_stroke!(PICCOLO, 0.0),
    wind_stroke!(PICCOLO, 1.0),
    wind_stroke!(PICCOLO, 2.0),
    wind_stroke!(PICCOLO, 3.0),
    wind_stroke!(TROMBONE, 0.0),
    wind_stroke!(TROMBONE, 1.0),
    wind_stroke!(TROMBONE, 2.0),
    wind_stroke!(TROMBONE, 3.0),
    wind_stroke!(ALTO_SAX, 0.0),
    wind_stroke!(ALTO_SAX, 1.0),
    wind_stroke!(ALTO_SAX, 2.0),
    wind_stroke!(ALTO_SAX, 3.0),
    wind_stroke!(BARITONE_SAX, 0.0),
    wind_stroke!(BARITONE_SAX, 1.0),
    wind_stroke!(BARITONE_SAX, 2.0),
    wind_stroke!(BARITONE_SAX, 3.0),
    wind_stroke!(SOPRANO_SAX, 0.0),
    wind_stroke!(SOPRANO_SAX, 1.0),
    wind_stroke!(SOPRANO_SAX, 2.0),
    wind_stroke!(SOPRANO_SAX, 3.0),
    wind_stroke!(TENOR_SAX, 0.0),
    wind_stroke!(TENOR_SAX, 1.0),
    wind_stroke!(TENOR_SAX, 2.0),
    wind_stroke!(TENOR_SAX, 3.0),
    wind_stroke!(TUBA, 0.0),
    wind_stroke!(TUBA, 1.0),
    wind_stroke!(TUBA, 2.0),
    wind_stroke!(TUBA, 3.0),
];
