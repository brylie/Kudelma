//! Which modules follow the transport, for the sweeps that run each module
//! a second time on a playing transport (module-test-harness.md, "Playing
//! runs").
//!
//! A module that never calls `ctx.transport()` and has no input with a
//! transport port default renders the same on a stopped and a playing
//! transport at the same tempo. Its stopped run already proves the claim, so
//! the playing sweeps leave it out. The guard test
//! `transport_readers::every_transport_reader_is_listed` keeps [`READERS`]
//! complete.

use kudelma_core::{ModuleDescriptor, ModuleRole, PortDefault};
use kudelma_modules::{clock, env, fx, gate, lfo, note, phase, seq, time, transport, ui};

/// Every module source file under `crates/kudelma-modules/src` that calls
/// `ctx.transport()`, with the name of each module descriptor it declares
/// and the descriptor. A file that reads the transport for a module
/// declared elsewhere lists that module, with its name.
pub const READERS: &[(&str, &[(&str, &ModuleDescriptor)])] = &[
    ("clock.rs", &[("CLOCK", &clock::CLOCK)]),
    ("clock/quantise.rs", &[("QUANTISE", &clock::QUANTISE)]),
    ("env/function.rs", &[("FUNCTION_GENERATOR", &env::FUNCTION_GENERATOR)]),
    ("env/segment.rs", &[("SEGMENT_ENVELOPE", &env::SEGMENT_ENVELOPE)]),
    (
        "fx/buffer_repeat.rs",
        &[("BUFFER_REPEAT", &fx::buffer_repeat::BUFFER_REPEAT)],
    ),
    ("fx/delay.rs", &[("DELAY", &fx::delay::DELAY)]),
    (
        "fx/modulated_delay.rs",
        &[("MODULATED_DELAY", &fx::modulated_delay::MODULATED_DELAY)],
    ),
    ("fx/phaser.rs", &[("PHASER", &fx::phaser::PHASER)]),
    ("gate.rs", &[("EUCLID", &gate::EUCLID)]),
    ("gate/automaton.rs", &[("AUTOMATON", &gate::AUTOMATON)]),
    ("gate/markov.rs", &[("MARKOV", &gate::MARKOV)]),
    ("gate/repeater.rs", &[("REPEATER", &gate::REPEATER)]),
    ("gate/shaper.rs", &[("SHAPER", &gate::SHAPER)]),
    ("lfo.rs", &[("LFO", &lfo::LFO)]),
    ("note/arpeggiator.rs", &[("ARPEGGIATOR", &note::ARPEGGIATOR)]),
    ("note/chord.rs", &[("CHORD_SEQUENCER", &note::CHORD_SEQUENCER)]),
    ("note/hold.rs", &[("HOLD", &note::HOLD)]),
    ("note/repeat.rs", &[("REPEAT", &note::REPEAT)]),
    (
        "phase/cycle.rs",
        &[
            ("SCALE", &phase::SCALE),
            ("SHIFT", &phase::SHIFT),
            ("WARP", &phase::WARP),
            ("MIRROR", &phase::MIRROR),
            ("SPLIT", &phase::SPLIT),
        ],
    ),
    (
        "phase.rs",
        &[
            ("WRAP", &phase::WRAP),
            ("SCALE", &phase::SCALE),
            ("SHIFT", &phase::SHIFT),
        ],
    ),
    ("phase/span.rs", &[("SPAN", &phase::SPAN)]),
    ("seq/lanes.rs", &[("LANES", &seq::LANES)]),
    ("seq/note_cycle.rs", &[("NOTE_CYCLE", &seq::NOTE_CYCLE)]),
    ("seq/phrases.rs", &[("PHRASE_SEQUENCER", &seq::PHRASE_SEQUENCER)]),
    ("time.rs", &[("DELAY", &time::DELAY), ("ALLPASS", &time::ALLPASS)]),
    ("transport.rs", &[("TRANSPORT", &transport::TRANSPORT)]),
    ("ui/scene.rs", &[("SCENE", &ui::SCENE)]),
];

/// True when an unpatched input with this default reads the transport.
fn reads_transport(default: PortDefault) -> bool {
    match default {
        PortDefault::BarPhase | PortDefault::BeatPhase | PortDefault::Playing | PortDefault::TransportReset => true,
        PortDefault::Value(_) | PortDefault::OwnPhase => false,
    }
}

/// True when `descriptor` can render differently on a playing transport than
/// on a stopped one: it reads the transport itself, or one of its inputs has
/// a transport port default. The playing sweeps on port defaults run these
/// modules only.
pub fn follows_transport(descriptor: &ModuleDescriptor) -> bool {
    reads_transport_itself(descriptor) || descriptor.inputs.iter().any(|port| reads_transport(port.default))
}

/// True when `descriptor` still sees the transport with a cable in every
/// input: it is the Transport, or it is in [`READERS`]. The playing sweeps on
/// busy inputs run these modules only, as a cable replaces a port default
/// (`sweep_settings::a_cable_in_every_input_hides_the_transport`).
pub fn reads_transport_itself(descriptor: &ModuleDescriptor) -> bool {
    matches!(descriptor.role, ModuleRole::Transport { .. })
        || READERS
            .iter()
            .flat_map(|(_, modules)| modules.iter())
            .any(|(_, module)| module.id == descriptor.id)
}

/// True when a playing run of `descriptor` can differ from its stopped run,
/// with a cable in every input if `busy` and on port defaults if not.
pub fn plays_differently(descriptor: &ModuleDescriptor, busy: bool) -> bool {
    if busy {
        reads_transport_itself(descriptor)
    } else {
        follows_transport(descriptor)
    }
}
