//! What the ports of the built-in modules are for when two modules are
//! joined (`docs/design/join.md`). Only a module with something to say is
//! here: a port with no mark joins nothing, and the only audio port on a
//! side is the main sound without a mark. The registry checks each entry,
//! and `tests/join.rs` finds a module that is missing.

use crate::{acoustic, chaos, dynamics, env, filter, fx, gate, midi, mix, note, osc, pitch, route, seq, ui, voice};
use kudelma_core::JoinMark::{MainSound, NoteGate, NotePitch, NotePressure, NoteTimbre, NoteVelocity};
use kudelma_core::{JoinMarks, input_index, output_index};

/// The marks of one module, each port by its name.
macro_rules! marks {
    ($module:path, in: [$($input:literal => $in_mark:ident),*], out: [$($output:literal => $out_mark:ident),*]) => {
        JoinMarks {
            module: &$module,
            inputs: &[$((input_index!($module, $input), $in_mark)),*],
            outputs: &[$((output_index!($module, $output), $out_mark)),*],
        }
    };
}

/// Every module with marks, in name order. A new module adds its own line.
pub static JOINS: &[JoinMarks] = &[
    // keep-sorted start
    marks!(acoustic::ALTO_SAX, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::BARITONE_SAX, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::BARS, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::BASSOON, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::BASS_CLARINET, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::BASS_DRUM, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::BELLS, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::BONGO, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::BOWED_STRING, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::CELLO, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::CLAP, in: ["gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::CLARINET, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::CRASH, in: ["gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::CYMBAL, in: ["gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::DJEMBE, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::DOUBLE_BASS, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::DUDUK, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::ERHU, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::FLUTE, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::FRAME_DRUM, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::HAND_DRUM, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::HARP, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::HAT, in: ["gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::HORN, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::KICK, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::KORA, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::KOTO, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::LUTE, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::NYLON_GUITAR, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::OBOE, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::OCARINA, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::PAN_FLUTE, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::PICCOLO, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::PLUCKED_STRING, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::RIDE, in: ["gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::RIM, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::SHAKER, in: ["gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::SNARE, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::SOPRANO_RECORDER, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::SOPRANO_SAX, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::STEEL_GUITAR, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::STRING_SECTION, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::TABLA, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::TENOR_SAX, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::TIMPANI, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::TOM, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::TROMBONE, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::TRUMPET, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::TUBA, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::VIOLA, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::VIOLA_DA_GAMBA, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(acoustic::VIOLIN, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(chaos::CHAOTIC_SOURCE, in: ["pitch" => NotePitch], out: ["out" => MainSound]),
    marks!(dynamics::DYNAMICS, in: ["in" => MainSound], out: []),
    marks!(env::ENVELOPE, in: ["gate" => NoteGate], out: []),
    marks!(env::SEGMENT_ENVELOPE, in: ["gate" => NoteGate], out: []),
    marks!(filter::ONEPOLE, in: [], out: ["low_pass" => MainSound]),
    marks!(filter::SVF, in: [], out: ["low_pass" => MainSound]),
    marks!(fx::ring::RING, in: ["in" => MainSound], out: []),
    marks!(fx::subharmonic::SUBHARMONIC, in: [], out: ["out" => MainSound]),
    marks!(gate::MARKOV, in: [], out: ["pitch" => NotePitch, "gate" => NoteGate]),
    marks!(midi::NOTE_IN, in: [], out: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity, "pressure" => NotePressure, "timbre" => NoteTimbre]),
    marks!(mix::CROSSFADE, in: ["a" => MainSound, "b" => MainSound], out: []),
    marks!(mix::MIXER, in: ["in1" => MainSound, "in2" => MainSound, "in3" => MainSound, "in4" => MainSound], out: []),
    marks!(mix::STEREO_MIXER, in: ["in1" => MainSound, "in2" => MainSound, "in3" => MainSound, "in4" => MainSound], out: []),
    marks!(note::ARPEGGIATOR, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity]),
    marks!(note::CHORD_SEQUENCER, in: [], out: ["pitch" => NotePitch, "gate" => NoteGate]),
    marks!(note::FILTER, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: []),
    marks!(note::HOLD, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity, "pressure" => NotePressure, "timbre" => NoteTimbre], out: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity, "pressure" => NotePressure, "timbre" => NoteTimbre]),
    marks!(note::NOTE_VALUES, in: ["pitch" => NotePitch, "gate" => NoteGate], out: []),
    marks!(note::REPEAT, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity, "pressure" => NotePressure, "timbre" => NoteTimbre], out: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity, "pressure" => NotePressure, "timbre" => NoteTimbre]),
    marks!(note::STRUM, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity, "pressure" => NotePressure, "timbre" => NoteTimbre], out: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity, "pressure" => NotePressure, "timbre" => NoteTimbre]),
    marks!(note::VARIATION, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity], out: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity]),
    marks!(osc::ADDITIVE, in: ["pitch" => NotePitch], out: []),
    marks!(osc::MODAL, in: ["strike" => NoteGate, "pitch" => NotePitch], out: []),
    marks!(osc::OSCILLATOR, in: ["pitch" => NotePitch], out: []),
    marks!(osc::WAVETABLE, in: ["pitch" => NotePitch], out: []),
    marks!(pitch::CHORD, in: ["root" => NotePitch, "gate" => NoteGate], out: ["pitch" => NotePitch, "gate" => NoteGate]),
    marks!(pitch::GLIDE, in: ["pitch" => NotePitch], out: ["pitch" => NotePitch]),
    marks!(pitch::MATH, in: ["pitch" => NotePitch], out: ["pitch" => NotePitch]),
    marks!(pitch::QUANTISE, in: ["in" => NotePitch], out: ["out" => NotePitch]),
    marks!(route::MATRIX, in: ["in1" => MainSound, "in2" => MainSound, "in3" => MainSound, "in4" => MainSound], out: []),
    marks!(route::SELECTOR, in: ["in1" => MainSound, "in2" => MainSound, "in3" => MainSound, "in4" => MainSound, "in5" => MainSound, "in6" => MainSound, "in7" => MainSound, "in8" => MainSound], out: []),
    marks!(seq::NOTE_CYCLE, in: [], out: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity]),
    marks!(seq::PHRASE_SEQUENCER, in: [], out: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity]),
    marks!(ui::KEYBOARD, in: [], out: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity]),
    marks!(voice::ASSIGN, in: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity, "pressure" => NotePressure, "timbre" => NoteTimbre], out: ["pitch" => NotePitch, "gate" => NoteGate, "velocity" => NoteVelocity, "pressure" => NotePressure, "timbre" => NoteTimbre]),
    marks!(voice::PARTS, in: ["pitch" => NotePitch, "gate" => NoteGate], out: []),
    // keep-sorted end
];
