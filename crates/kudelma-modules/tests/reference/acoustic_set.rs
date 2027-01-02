//! Reference renders of the acoustic set's modules.

use super::*;
use kudelma_core::{input, param};

/// The acoustic modules with reference renders below.
pub(super) static TESTED: &[&kudelma_core::ModuleDescriptor] = &[
    &acoustic::BARS,
    &acoustic::BELLS,
    &acoustic::MARIMBA,
    &acoustic::XYLOPHONE,
    &acoustic::VIBRAPHONE,
    &acoustic::GLOCKENSPIEL,
    &acoustic::TUBULAR_BELLS,
    &acoustic::HAND_CHIMES,
    &acoustic::TUBULAR_GLOCKENSPIEL,
    &acoustic::BALAFON,
    &acoustic::CYMBAL,
    &acoustic::KICK,
    &acoustic::SNARE,
    &acoustic::TOM,
    &acoustic::RIM,
    &acoustic::BASS_DRUM,
    &acoustic::TIMPANI,
    &acoustic::FRAME_DRUM,
    &acoustic::HAND_DRUM,
    &acoustic::DJEMBE,
    &acoustic::BONGO,
    &acoustic::TABLA,
    &acoustic::CLAP,
    &acoustic::AGOGO,
    &acoustic::COWBELL,
    &acoustic::CLAVES,
    &acoustic::WOODBLOCK,
    &acoustic::HAT,
    &acoustic::CRASH,
    &acoustic::RIDE,
    &acoustic::PLUCKED_STRING,
    &acoustic::NYLON_GUITAR,
    &acoustic::STEEL_GUITAR,
    &acoustic::HARP,
    &acoustic::LUTE,
    &acoustic::KOTO,
    &acoustic::KORA,
    &acoustic::SHAKER,
    &acoustic::BOWED_STRING,
    &acoustic::VIOLIN,
    &acoustic::VIOLA,
    &acoustic::CELLO,
    &acoustic::DOUBLE_BASS,
    &acoustic::VIOLA_DA_GAMBA,
    &acoustic::ERHU,
    &acoustic::STRING_SECTION,
    &acoustic::BASSOON,
    &acoustic::BASS_CLARINET,
    &acoustic::CLARINET,
    &acoustic::DUDUK,
    &acoustic::FLUTE,
    &acoustic::HORN,
    &acoustic::OBOE,
    &acoustic::OCARINA,
    &acoustic::PAN_FLUTE,
    &acoustic::PICCOLO,
    &acoustic::SOPRANO_RECORDER,
    &acoustic::TROMBONE,
    &acoustic::TRUMPET,
    &acoustic::TUBA,
    &acoustic::SOPRANO_SAX,
    &acoustic::ALTO_SAX,
    &acoustic::TENOR_SAX,
    &acoustic::BARITONE_SAX,
];

/// Reference render for `core.acoustic.bars`: a vibraphone struck
/// twice, the second time higher and softer, with Let ring off.
#[test]
fn bars() {
    Harness::new(&acoustic::BARS)
        .seconds(0.25)
        .input(
            input!(acoustic::BARS, "gate"),
            Signal::from_fn(|frame| f32::from(u8::from(frame % 6000 < 4000))),
        )
        .input(
            input!(acoustic::BARS, "pitch"),
            Signal::from_fn(|frame| if frame < 6000 { 0.0 } else { 0.07 }),
        )
        .input(
            input!(acoustic::BARS, "velocity"),
            Signal::from_fn(|frame| if frame < 6000 { 1.0 } else { 0.5 }),
        )
        .param(param!(acoustic::BARS, "instrument"), 2.0)
        .param(param!(acoustic::BARS, "let_ring"), 0.0)
        .check(reference!("bars"));
}

/// Strike C6 twice on the glockenspiel. The second blow is light.
#[test]
fn bars_glockenspiel() {
    Harness::new(&acoustic::BARS)
        .seconds(0.5)
        .input(
            input!(acoustic::BARS, "gate"),
            Signal::from_fn(|frame| f32::from(u8::from(frame % 12000 < 480))),
        )
        .input(
            input!(acoustic::BARS, "pitch"),
            Signal::from_fn(|_| kudelma_core::signal::pitch::from_midi_note(84.0)),
        )
        .input(
            input!(acoustic::BARS, "velocity"),
            Signal::from_fn(|frame| if frame < 12000 { 1.0 } else { 0.4 }),
        )
        .param(param!(acoustic::BARS, "instrument"), 3.0)
        .check(reference!("bars_glockenspiel"));
}

/// Reference render for `core.acoustic.bells`: a tubular bell struck at G4,
/// then a softer one a fourth higher, with Beats at 2 Hz and Let ring off for
/// the second.
#[test]
fn bells() {
    Harness::new(&acoustic::BELLS)
        .seconds(0.5)
        .input(
            input!(acoustic::BELLS, "gate"),
            Signal::from_fn(|frame| f32::from(u8::from(frame % 12000 < 8000))),
        )
        .input(
            input!(acoustic::BELLS, "pitch"),
            Signal::from_fn(|frame| {
                kudelma_core::signal::pitch::from_midi_note(if frame < 12000 { 67.0 } else { 72.0 })
            }),
        )
        .input(
            input!(acoustic::BELLS, "velocity"),
            Signal::from_fn(|frame| if frame < 12000 { 1.0 } else { 0.5 }),
        )
        .param(param!(acoustic::BELLS, "instrument"), 0.0)
        .param(param!(acoustic::BELLS, "beats"), 2.0)
        .param(param!(acoustic::BELLS, "let_ring"), 0.0)
        .check(reference!("bells"));
}

/// A singing bowl struck once at A3, and left to ring.
#[test]
fn bells_singing_bowl() {
    Harness::new(&acoustic::BELLS)
        .seconds(0.5)
        .input(
            input!(acoustic::BELLS, "gate"),
            Signal::from_fn(|frame| f32::from(u8::from(frame < 480))),
        )
        .input(
            input!(acoustic::BELLS, "pitch"),
            Signal::from_fn(|_| kudelma_core::signal::pitch::from_midi_note(57.0)),
        )
        .param(param!(acoustic::BELLS, "instrument"), 1.0)
        .check(reference!("bells_singing_bowl"));
}

/// Reference render for `core.acoustic.plucked-string`: a koto plucked, bent up
/// while it rings as a hand presses the string, and plucked again softer, with
/// Let ring off.
#[test]
fn plucked_string() {
    Harness::new(&acoustic::PLUCKED_STRING)
        .seconds(0.25)
        .input(
            input!(acoustic::PLUCKED_STRING, "gate"),
            Signal::from_fn(|frame| f32::from(u8::from(frame % 6000 < 4800))),
        )
        .input(
            input!(acoustic::PLUCKED_STRING, "pitch"),
            Signal::from_fn(|frame| ((frame as f32 - 1500.0) / 1500.0).clamp(0.0, 1.0) / 60.0),
        )
        .input(
            input!(acoustic::PLUCKED_STRING, "velocity"),
            Signal::from_fn(|frame| if frame < 6000 { 1.0 } else { 0.5 }),
        )
        .param(param!(acoustic::PLUCKED_STRING, "instrument"), 4.0)
        .param(param!(acoustic::PLUCKED_STRING, "let_ring"), 0.0)
        .check(reference!("plucked_string"));
}

/// A softer B3 stops a ringing G3 on the nylon guitar.
#[test]
fn plucked_string_nylon() {
    Harness::new(&acoustic::PLUCKED_STRING)
        .seconds(0.5)
        .input(
            input!(acoustic::PLUCKED_STRING, "gate"),
            Signal::from_fn(|frame| f32::from(u8::from(frame % 12000 < 480))),
        )
        .input(
            input!(acoustic::PLUCKED_STRING, "pitch"),
            Signal::from_fn(|frame| {
                kudelma_core::signal::pitch::from_midi_note(if frame < 12000 { 55.0 } else { 59.0 })
            }),
        )
        .input(
            input!(acoustic::PLUCKED_STRING, "velocity"),
            Signal::from_fn(|frame| if frame < 12000 { 1.0 } else { 0.4 }),
        )
        .check(reference!("plucked_string_nylon"));
}

/// A harp D4. Let the soundboard ring, then stop it with the gate.
#[test]
fn plucked_string_harp() {
    Harness::new(&acoustic::PLUCKED_STRING)
        .seconds(0.5)
        .input(
            input!(acoustic::PLUCKED_STRING, "gate"),
            Signal::from_fn(|frame| f32::from(u8::from(frame < 18000))),
        )
        .input(
            input!(acoustic::PLUCKED_STRING, "pitch"),
            Signal::from_fn(|_| kudelma_core::signal::pitch::from_midi_note(62.0)),
        )
        .param(param!(acoustic::PLUCKED_STRING, "instrument"), 2.0)
        .param(param!(acoustic::PLUCKED_STRING, "let_ring"), 0.0)
        .check(reference!("plucked_string_harp"));
}

/// Strike each head twice, first hard and then soft.
macro_rules! stroke {
    ($name:ident,$d:ident,$file:literal) => {
        #[doc=concat!("Reference strokes for ",stringify!($d),".")]
        #[test]
        fn $name() {
            Harness::new(&acoustic::$d)
                .seconds(0.25)
                .input(
                    input!(acoustic::$d, "gate"),
                    Signal::from_fn(|frame| f32::from(u8::from(frame % 6000 < 480))),
                )
                .input(
                    input!(acoustic::$d, "velocity"),
                    Signal::from_fn(|frame| if frame < 6000 { 1.0 } else { 0.45 }),
                )
                .check(reference!($file));
        }
    };
}
stroke!(solo_marimba, MARIMBA, "solo_marimba");
stroke!(solo_xylophone, XYLOPHONE, "solo_xylophone");
stroke!(solo_vibraphone, VIBRAPHONE, "solo_vibraphone");
stroke!(solo_glockenspiel, GLOCKENSPIEL, "solo_glockenspiel");
stroke!(solo_tubular_bells, TUBULAR_BELLS, "solo_tubular_bells");
stroke!(solo_hand_chimes, HAND_CHIMES, "solo_hand_chimes");
stroke!(
    solo_tubular_glockenspiel,
    TUBULAR_GLOCKENSPIEL,
    "solo_tubular_glockenspiel"
);
stroke!(solo_balafon, BALAFON, "solo_balafon");
stroke!(kit_kick, KICK, "kit_kick");
stroke!(kit_snare, SNARE, "kit_snare");
stroke!(kit_tom, TOM, "kit_tom");
stroke!(kit_rim, RIM, "kit_rim");
stroke!(kit_bass_drum, BASS_DRUM, "kit_bass_drum");
stroke!(kit_timpani, TIMPANI, "kit_timpani");
stroke!(kit_frame_drum, FRAME_DRUM, "kit_frame_drum");
stroke!(kit_hand_drum, HAND_DRUM, "kit_hand_drum");
stroke!(kit_djembe, DJEMBE, "kit_djembe");
stroke!(kit_bongo, BONGO, "kit_bongo");
stroke!(kit_tabla, TABLA, "kit_tabla");
stroke!(kit_clap, CLAP, "kit_clap");
stroke!(kit_agogo, AGOGO, "kit_agogo");
stroke!(kit_cowbell, COWBELL, "kit_cowbell");
stroke!(kit_claves, CLAVES, "kit_claves");
stroke!(kit_woodblock, WOODBLOCK, "kit_woodblock");
stroke!(kit_hat, HAT, "kit_hat");
stroke!(kit_crash, CRASH, "kit_crash");
stroke!(kit_ride, RIDE, "kit_ride");

/// Reference render for `core.acoustic.cymbal`: a closed hi-hat struck, then
/// struck open, and the foot closes it with a chick while it rings.
#[test]
fn cymbal() {
    Harness::new(&acoustic::CYMBAL)
        .seconds(0.25)
        .input(
            input!(acoustic::CYMBAL, "gate"),
            Signal::from_fn(|frame| f32::from(u8::from(frame % 6000 < 1200))),
        )
        .input(
            input!(acoustic::CYMBAL, "pedal"),
            Signal::from_fn(|frame| if (5000..10_000).contains(&frame) { 0.0 } else { 1.0 }),
        )
        .check(reference!("cymbal"));
}

/// Reference render for `core.acoustic.shaker`: maracas struck by a
/// gate, whose end is the stroke back, and then shaken by a moving hand.
#[test]
fn shaker() {
    Harness::new(&acoustic::SHAKER)
        .seconds(0.5)
        .input(
            input!(acoustic::SHAKER, "gate"),
            Signal::from_fn(|frame| f32::from(u8::from(frame < 4800))),
        )
        .input(
            input!(acoustic::SHAKER, "motion"),
            Signal::from_fn(|frame| {
                let turn = (frame as f32 - 12_000.0).max(0.0) / 48_000.0 * 6.0;
                (std::f32::consts::TAU * turn).sin()
            }),
        )
        .check(reference!("shaker"));
}

/// The same shaker makes a strong stroke, a lighter return and a soft stroke.
#[test]
fn shaker_shaker() {
    Harness::new(&acoustic::SHAKER)
        .seconds(0.7)
        .input(
            input!(acoustic::SHAKER, "gate"),
            Signal::from_fn(|frame| f32::from(u8::from(frame % 16800 < 6000))),
        )
        .input(
            input!(acoustic::SHAKER, "velocity"),
            Signal::from_fn(|frame| if frame < 16800 { 1.0 } else { 0.4 }),
        )
        .param(param!(acoustic::SHAKER, "instrument"), 1.0)
        .param(param!(acoustic::SHAKER, "seed"), 42.0)
        .check(reference!("shaker_shaker"));
}

/// Reference render for `core.acoustic.bowed-string`: a viola bowed by a gate while
/// its note slides, and then drawn by the arm alone.
#[test]
fn bowed_string() {
    Harness::new(&acoustic::BOWED_STRING)
        .seconds(0.5)
        .input(
            input!(acoustic::BOWED_STRING, "gate"),
            Signal::from_fn(|frame| f32::from(u8::from(frame < 12_000))),
        )
        .input(
            input!(acoustic::BOWED_STRING, "pitch"),
            Signal::from_fn(|frame| ((frame as f32 - 6000.0) / 3000.0).clamp(0.0, 1.0) / 60.0),
        )
        .input(
            input!(acoustic::BOWED_STRING, "arm"),
            Signal::from_fn(|frame| ((frame as f32 - 14_000.0) / 48_000.0).max(0.0)),
        )
        .check(reference!("bowed_string"));
}

/// The string that a hand plucks, on a cello, with no bow.
#[test]
fn bowed_string_plucked() {
    Harness::new(&acoustic::BOWED_STRING)
        .seconds(0.25)
        .input(
            input!(acoustic::BOWED_STRING, "gate"),
            Signal::from_fn(|frame| f32::from(u8::from(frame < 6000))),
        )
        .param(param!(acoustic::BOWED_STRING, "instrument"), 2.0)
        .param(param!(acoustic::BOWED_STRING, "technique"), 8.0)
        .check(reference!("bowed_string_plucked"));
}

/// Reference render for `core.acoustic.string-section`: four violas that differ,
/// and stop.
#[test]
fn string_section() {
    Harness::new(&acoustic::STRING_SECTION)
        .seconds(0.5)
        .input(
            input!(acoustic::STRING_SECTION, "gate"),
            Signal::from_fn(|frame| f32::from(u8::from(frame < 18_000))),
        )
        .param(param!(acoustic::STRING_SECTION, "players"), 2.0)
        .check(reference!("string_section"));
}

/// With no wander and no lean, the section is as it was before them: this is the
/// render `string_section` had then (bowed-string.md, rules 19 and 20).
#[test]
fn string_section_still() {
    Harness::new(&acoustic::STRING_SECTION)
        .seconds(0.5)
        .input(
            input!(acoustic::STRING_SECTION, "gate"),
            Signal::from_fn(|frame| f32::from(u8::from(frame < 18_000))),
        )
        .param(param!(acoustic::STRING_SECTION, "players"), 2.0)
        .param(param!(acoustic::STRING_SECTION, "wander"), 0.0)
        .param(param!(acoustic::STRING_SECTION, "lean"), 0.0)
        .check(reference!("string_section_still"));
}

/// A slow Legato note that leans in, and a second that comes 0.22 s after it and
/// does not (rule 20).
#[test]
fn string_section_legato() {
    Harness::new(&acoustic::STRING_SECTION)
        .seconds(1.0)
        .input(
            input!(acoustic::STRING_SECTION, "gate"),
            Signal::from_fn(|frame| f32::from(u8::from(frame < 10_000 || (10_480..45_000).contains(&frame)))),
        )
        .param(param!(acoustic::STRING_SECTION, "technique"), 1.0)
        .param(param!(acoustic::STRING_SECTION, "players"), 2.0)
        .check(reference!("string_section_legato"));
}

/// A sustained note in this player's usual register, a slur up two
/// semitones, then release. Keep the attack and the start of the decay.
fn wind_note(
    d: &'static kudelma_core::ModuleDescriptor,
    gate: kudelma_core::InputKey,
    pitch: kudelma_core::InputKey,
    key: f32,
) -> Harness {
    Harness::new(d)
        .seconds(0.5)
        .input(gate, Signal::from_fn(|frame| trigger(frame < 18_000)))
        .input(
            pitch,
            Signal::from_fn(move |frame| {
                kudelma_core::signal::pitch::from_midi_note(if frame < 12_000 { key } else { key + 2.0 })
            }),
        )
}

/// Bassoon from MIDI key 57.
#[test]
fn wind_bassoon() {
    wind_note(
        &acoustic::BASSOON,
        input!(acoustic::BASSOON, "gate"),
        input!(acoustic::BASSOON, "pitch"),
        57.0,
    )
    .check(reference!("wind_bassoon"));
}

/// Bass Clarinet from MIDI key 40.
#[test]
fn wind_bass_clarinet() {
    wind_note(
        &acoustic::BASS_CLARINET,
        input!(acoustic::BASS_CLARINET, "gate"),
        input!(acoustic::BASS_CLARINET, "pitch"),
        40.0,
    )
    .check(reference!("wind_bass_clarinet"));
}

/// Clarinet from MIDI key 62.
#[test]
fn wind_clarinet() {
    wind_note(
        &acoustic::CLARINET,
        input!(acoustic::CLARINET, "gate"),
        input!(acoustic::CLARINET, "pitch"),
        62.0,
    )
    .check(reference!("wind_clarinet"));
}

/// Duduk from MIDI key 57.
#[test]
fn wind_duduk() {
    wind_note(
        &acoustic::DUDUK,
        input!(acoustic::DUDUK, "gate"),
        input!(acoustic::DUDUK, "pitch"),
        57.0,
    )
    .check(reference!("wind_duduk"));
}

/// Flute from MIDI key 69.
#[test]
fn wind_flute() {
    wind_note(
        &acoustic::FLUTE,
        input!(acoustic::FLUTE, "gate"),
        input!(acoustic::FLUTE, "pitch"),
        69.0,
    )
    .check(reference!("wind_flute"));
}

/// Horn from MIDI key 53.
#[test]
fn wind_horn() {
    wind_note(
        &acoustic::HORN,
        input!(acoustic::HORN, "gate"),
        input!(acoustic::HORN, "pitch"),
        53.0,
    )
    .check(reference!("wind_horn"));
}

/// Oboe from MIDI key 70.
#[test]
fn wind_oboe() {
    wind_note(
        &acoustic::OBOE,
        input!(acoustic::OBOE, "gate"),
        input!(acoustic::OBOE, "pitch"),
        70.0,
    )
    .check(reference!("wind_oboe"));
}

/// Ocarina from MIDI key 76.
#[test]
fn wind_ocarina() {
    wind_note(
        &acoustic::OCARINA,
        input!(acoustic::OCARINA, "gate"),
        input!(acoustic::OCARINA, "pitch"),
        76.0,
    )
    .check(reference!("wind_ocarina"));
}

/// Pan Flute from MIDI key 69.
#[test]
fn wind_pan_flute() {
    wind_note(
        &acoustic::PAN_FLUTE,
        input!(acoustic::PAN_FLUTE, "gate"),
        input!(acoustic::PAN_FLUTE, "pitch"),
        69.0,
    )
    .check(reference!("wind_pan_flute"));
}

/// Piccolo from MIDI key 80.
#[test]
fn wind_piccolo() {
    wind_note(
        &acoustic::PICCOLO,
        input!(acoustic::PICCOLO, "gate"),
        input!(acoustic::PICCOLO, "pitch"),
        80.0,
    )
    .check(reference!("wind_piccolo"));
}

/// Soprano Recorder from MIDI key 72.
#[test]
fn wind_recorder() {
    wind_note(
        &acoustic::SOPRANO_RECORDER,
        input!(acoustic::SOPRANO_RECORDER, "gate"),
        input!(acoustic::SOPRANO_RECORDER, "pitch"),
        72.0,
    )
    .check(reference!("wind_recorder"));
}

/// Trombone from MIDI key 46.
#[test]
fn wind_trombone() {
    wind_note(
        &acoustic::TROMBONE,
        input!(acoustic::TROMBONE, "gate"),
        input!(acoustic::TROMBONE, "pitch"),
        46.0,
    )
    .check(reference!("wind_trombone"));
}

/// Trumpet from MIDI key 60.
#[test]
fn wind_trumpet() {
    wind_note(
        &acoustic::TRUMPET,
        input!(acoustic::TRUMPET, "gate"),
        input!(acoustic::TRUMPET, "pitch"),
        60.0,
    )
    .check(reference!("wind_trumpet"));
}

/// Tuba from MIDI key 36.
#[test]
fn wind_tuba() {
    wind_note(
        &acoustic::TUBA,
        input!(acoustic::TUBA, "gate"),
        input!(acoustic::TUBA, "pitch"),
        36.0,
    )
    .check(reference!("wind_tuba"));
}

/// Soprano Saxophone from MIDI key 69.
#[test]
fn wind_soprano_sax() {
    wind_note(
        &acoustic::SOPRANO_SAX,
        input!(acoustic::SOPRANO_SAX, "gate"),
        input!(acoustic::SOPRANO_SAX, "pitch"),
        69.0,
    )
    .check(reference!("wind_soprano_sax"));
}

/// Alto Saxophone from MIDI key 60.
#[test]
fn wind_alto_sax() {
    wind_note(
        &acoustic::ALTO_SAX,
        input!(acoustic::ALTO_SAX, "gate"),
        input!(acoustic::ALTO_SAX, "pitch"),
        60.0,
    )
    .check(reference!("wind_alto_sax"));
}

/// Tenor Saxophone from MIDI key 55.
#[test]
fn wind_tenor_sax() {
    wind_note(
        &acoustic::TENOR_SAX,
        input!(acoustic::TENOR_SAX, "gate"),
        input!(acoustic::TENOR_SAX, "pitch"),
        55.0,
    )
    .check(reference!("wind_tenor_sax"));
}

/// Baritone Saxophone from MIDI key 41.
#[test]
fn wind_baritone_sax() {
    wind_note(
        &acoustic::BARITONE_SAX,
        input!(acoustic::BARITONE_SAX, "gate"),
        input!(acoustic::BARITONE_SAX, "pitch"),
        41.0,
    )
    .check(reference!("wind_baritone_sax"));
}

/// Play two notes in the instrument's register with different strengths.
macro_rules! string_notes {
    ($test:ident, $module:ident, $key:literal, $file:literal) => {
        #[doc = concat!("A quiet and a firm note on ", stringify!($module), ".")]
        #[test]
        fn $test() {
            Harness::new(&acoustic::$module)
                .seconds(0.5)
                .input(
                    input!(acoustic::$module, "gate"),
                    Signal::from_fn(|i| trigger(i % 12_000 < 9600)),
                )
                .input(
                    input!(acoustic::$module, "pitch"),
                    Signal::from_fn(|_| kudelma_core::signal::pitch::from_midi_note($key)),
                )
                .input(
                    input!(acoustic::$module, "velocity"),
                    Signal::from_fn(|i| if i < 12_000 { 0.4 } else { 1.0 }),
                )
                .check(reference!($file));
        }
    };
}

string_notes!(nylon_guitar, NYLON_GUITAR, 55.0, "nylon_guitar");
string_notes!(steel_guitar, STEEL_GUITAR, 52.0, "steel_guitar");
string_notes!(harp, HARP, 62.0, "harp");
string_notes!(lute, LUTE, 60.0, "lute");
string_notes!(koto, KOTO, 62.0, "koto");
string_notes!(kora, KORA, 60.0, "kora");
string_notes!(violin, VIOLIN, 69.0, "violin");
string_notes!(viola, VIOLA, 60.0, "viola");
string_notes!(cello, CELLO, 48.0, "cello");
string_notes!(double_bass, DOUBLE_BASS, 40.0, "double_bass");
string_notes!(viola_da_gamba, VIOLA_DA_GAMBA, 50.0, "viola_da_gamba");
string_notes!(erhu, ERHU, 69.0, "erhu");
