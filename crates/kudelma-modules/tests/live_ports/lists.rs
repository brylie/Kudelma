//! The ports that `live_ports.rs` cannot see at work, each with the reason.

use kudelma_core::{InputKey, ModuleDescriptor, OutputKey, input, output};
use kudelma_modules::{
    display, filter, fx, gate, io, logic, midi, mix, note, phase, pitch, route, seq, structure, transport, ui, voice,
};

/// Modules whose signal the engine moves, not the instance that a test plays.
pub(super) const OF_THE_ENGINE: &[(&ModuleDescriptor, &str)] = &[
    (&io::AUDIO_IN, "the engine gives it the sound"),
    (&io::AUDIO_OUT, "the engine adds its input to the sound"),
    (&io::UNIT_DELAY, "it is a delay of the engine, with no instance"),
    (&route::RECEIVE, "the engine joins it to its Send"),
    (&route::SEND, "the engine joins it to its Receives"),
    (&structure::INPUT, "it is a port of a sub-patch, which loading joins"),
    (&structure::OUTPUT, "it is a port of a sub-patch, which loading joins"),
    (&transport::TRANSPORT, "its instance reads the engine's clock"),
    (
        &ui::SCENE,
        "the engine runs its changes, and `scene.rs` tests each port",
    ),
];

/// Outputs that no case moves.
pub(super) const STILL_OUTPUTS: &[(OutputKey, &str)] = &[];

/// Inputs that no output follows.
pub(super) const IDLE_INPUTS: &[(InputKey, &str)] = &[(
    input!(mix::JOIN, "right"),
    "a test with two mono inputs hears the left side of Out only",
)];

/// Inputs that change nothing on a module as it is added, and that no choice
/// of the module's wakes.
pub(super) const ASLEEP: &[(InputKey, &str)] = &[
    (input!(filter::ONEPOLE, "pitch"), KEY_TRACK),
    (input!(filter::LADDER, "pitch"), KEY_TRACK),
    (input!(filter::slope::SLOPE, "pitch"), KEY_TRACK),
    (input!(filter::SVF, "pitch"), KEY_TRACK),
    (
        input!(fx::buffer_repeat::BUFFER_REPEAT, "repeat"),
        "a slice is longer than the gates of this test",
    ),
    (input!(gate::EUCLID, "reset"), "it counts clocks from the start again"),
    (input!(gate::MARKOV, "pitch"), LEARN),
    (input!(gate::MARKOV, "played"), LEARN),
    (input!(logic::STATE_MACHINE, "event2"), "no move is set for the event"),
    (input!(logic::STATE_MACHINE, "event3"), "no move is set for the event"),
    (input!(logic::STATE_MACHINE, "event4"), "no move is set for the event"),
    (input!(midi::NOTE_IN, "level"), QUIETEST),
    (input!(note::STRUM, "reset"), "Up has no order to start again"),
    (
        input!(phase::SCALE, "reset"),
        "at 1 to 1 there is no count to start again",
    ),
    (input!(pitch::SCALE, "reset"), ONE_SCALE),
    (input!(pitch::SCALE, "trigger"), ONE_SCALE),
    (input!(route::SELECTOR, "in5"), "past Count"),
    (input!(route::SELECTOR, "in6"), "past Count"),
    (input!(route::SELECTOR, "in7"), "past Count"),
    (input!(route::SELECTOR, "in8"), "past Count"),
    (input!(seq::PHRASE_SEQUENCER, "next"), ONE_PHRASE),
    (input!(seq::PHRASE_SEQUENCER, "previous"), ONE_PHRASE),
    (input!(seq::PHRASE_SEQUENCER, "random"), ONE_PHRASE),
    (input!(voice::ASSIGN, "level"), QUIETEST),
];

/// Why a filter's Pitch is quiet as it is added.
const KEY_TRACK: &str = "Key track is off, and a new cable turns it on (filters.md, Key track, rule 9)";
/// Why Melody Chain's notes to learn from are quiet as it is added.
const LEARN: &str = "Learn is off, which a player turns on for a take";
/// Why Level is quiet as a module is added.
const QUIETEST: &str = "only Quietest reads it, which needs more than one voice";
/// Why Scale and Tuning does not move as it is added.
const ONE_SCALE: &str = "with one scale there is no other to move to";
/// Why the Phrase Sequencer does not move as it is added.
const ONE_PHRASE: &str = "with one phrase there is no other to move to";

/// Outputs that give an input again, unchanged.
pub(super) const REPEATS: &[(OutputKey, &str)] = &[
    (output!(display::METER, "out"), DISPLAY),
    (output!(display::NUMBER, "out"), DISPLAY),
    (output!(display::SCOPE, "out"), DISPLAY),
    (output!(display::SPECTRUM, "out"), DISPLAY),
    (output!(display::XY, "x"), DISPLAY),
    (output!(display::XY, "y"), DISPLAY),
    (
        output!(mix::JOIN, "out"),
        "a test with two mono inputs hears the left side of Out only",
    ),
    (
        output!(pitch::CHORD, "gate"),
        "the first voice always holds a note, and one past the chord gets 0",
    ),
];

/// Why a display gives its input again.
const DISPLAY: &str = "a display stands in a cable, and the sound goes on through it";
