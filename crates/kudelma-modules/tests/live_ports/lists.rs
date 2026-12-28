//! The ports that `live_ports.rs` cannot see at work, each with the reason.

use kudelma_core::{InputKey, ModuleDescriptor, OutputKey, input, output};
use kudelma_modules::{display, io, mix, pitch, route, structure, transport, ui};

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
