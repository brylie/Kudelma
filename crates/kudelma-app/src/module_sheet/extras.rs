//! The small patches that a module sheet's case joins to its module: the
//! voices it reads, and the scale it follows.

use crate::module_view::{MODULE, sources};
use kudelma_core::ModuleDescriptor;
use kudelma_patch::{Patch, PatchCable};

/// A Scale and Tuning module playing C major, for a case played in it.
const C_MAJOR: &str = r#"Patch(version: 1, metadata: Metadata(name: "C major"), modules: [
    PatchModule(id: 1, kind: "core.pitch.scale@1", data: {
        "scales": Pattern(lanes: [Steps(on: [0, 2, 4, 5, 7, 9, 11])]),
    }),
])"#;

/// Sources of many voices for [`super::cases::Case::voices`]: one slow square
/// wave for each voice, spread over its cycle, so a voice may be held, let
/// go, or not started yet when the run ends. An input for a level takes
/// evenly more on each voice, from 0 on the first to 0.9 on the last. Its first
/// module sets the count, and the two after it make each voice the same.
const VOICES: &str = r#"Patch(version: 1, metadata: Metadata(name: "Voices"), modules: [
    PatchModule(id: 200, kind: "test.voices@1"),
    PatchModule(id: 206, kind: "core.level.depth-offset@1", params: {"depth": 0.0, "offset": -0.5}),
    PatchModule(id: 207, kind: "core.level.depth-offset@1", params: {"depth": 0.0}),
    PatchModule(id: 201, kind: "core.voice.spread@1", params: {"mode": "Series", "amount": 0.9}, ranges: {"amount": (-1.0, 1.0)}),
    PatchModule(id: 202, kind: "core.mod.lfo@1", params: {"rate": 0.245}),
    PatchModule(id: 203, kind: "core.phase.shift@1"),
    PatchModule(id: 204, kind: "core.mod.lfo@1"),
    PatchModule(id: 205, kind: "core.voice.spread@1", params: {"mode": "Series", "amount": 0.9}, ranges: {"amount": (-1.0, 1.0)}),
], cables: [
    PatchCable(from: (200, "out"), to: (206, "in")),
    PatchCable(from: (200, "out"), to: (207, "in")),
    PatchCable(from: (206, "out"), to: (201, "in")),
    PatchCable(from: (201, "out"), to: (203, "offset")),
    PatchCable(from: (202, "phase"), to: (203, "phase")),
    PatchCable(from: (203, "phase"), to: (204, "phase")),
    PatchCable(from: (204, "out"), to: (1, "gate")),
    PatchCable(from: (201, "out"), to: (1, "in")),
    PatchCable(from: (207, "out"), to: (205, "in")),
    PatchCable(from: (205, "out"), to: (1, "level")),
])"#;

/// Adds the sources of `count` voices to `patch`, and their cables to
/// `module`. A module that reads no gate takes the voices alone.
pub(super) fn voices(patch: &mut Patch, module: &ModuleDescriptor, count: f32) {
    let extra = Patch::from_ron(VOICES).expect("the voices' sources read");
    for (at, mut source) in extra.modules.into_iter().enumerate() {
        if at == 0 {
            source.params.insert("voices".to_owned(), count.into());
        }
        source.position = Some((sources::FAR, at as f32 * sources::APART));
        patch.modules.push(source);
    }
    let takes = |cable: &PatchCable| cable.to.0 != MODULE || module.inputs.iter().any(|port| port.name == cable.to.1);
    patch.cables.extend(extra.cables.into_iter().filter(takes));
}

/// A Chord of the shape named in place of `SHAPE`, its gate held high, into
/// the pictured module's pitch and gate: Chord Parts' chords.
const CHORD: &str = r#"Patch(version: 1, metadata: Metadata(name: "Chord"), modules: [
    PatchModule(id: 210, kind: "core.math.constant@1", params: {"value": 1.0}),
    PatchModule(id: 211, kind: "core.pitch.chord@1", params: {"shape": "SHAPE"}),
], cables: [
    PatchCable(from: (210, "out"), to: (211, "gate")),
    PatchCable(from: (211, "pitch"), to: (1, "pitch")),
    PatchCable(from: (211, "gate"), to: (1, "gate")),
])"#;

/// Adds a held Chord of `shape` to `patch`, cabled into the pitch of the
/// pictured `module`, and into its gate if it has one.
pub(super) fn chord(patch: &mut Patch, module: &ModuleDescriptor, shape: &str) {
    let extra = Patch::from_ron(&CHORD.replace("SHAPE", shape)).expect("the chord's sources read");
    for (at, mut source) in extra.modules.into_iter().enumerate() {
        source.position = Some((sources::FAR, at as f32 * sources::APART));
        patch.modules.push(source);
    }
    let takes = |cable: &PatchCable| cable.to.0 != MODULE || module.inputs.iter().any(|port| port.name == cable.to.1);
    patch.cables.extend(extra.cables.into_iter().filter(takes));
}

/// Voices that each get a new note after 1 second, into the pictured module's
/// pitch: Glide's chord. The voices stand evenly from 4 semitones under middle C
/// to 8 over it, and a square wave turns them over. The first module sets how
/// many there are, and the offset makes each the same.
const NEW_NOTES: &str = r#"Patch(version: 1, metadata: Metadata(name: "New notes"), modules: [
    PatchModule(id: 220, kind: "test.voices@1"),
    PatchModule(id: 221, kind: "core.voice.spread@1", params: {"mode": "Even", "amount": 0.05}, ranges: {"amount": (-0.1, 0.1)}),
    PatchModule(id: 222, kind: "core.mod.lfo@1", params: {"shape": "Square", "rate": 0.5}),
    PatchModule(id: 223, kind: "core.math.multiply@1"),
    PatchModule(id: 224, kind: "core.level.depth-offset@1", params: {"depth": 0.0, "offset": 0.02}),
], cables: [
    PatchCable(from: (220, "out"), to: (224, "in")),
    PatchCable(from: (224, "out"), to: (221, "in")),
    PatchCable(from: (221, "out"), to: (223, "a")),
    PatchCable(from: (222, "out"), to: (223, "b")),
    PatchCable(from: (223, "out"), to: (1, "pitch")),
])"#;

/// Adds the sources of `count` voices that get a new note to `patch`.
pub(super) fn new_notes(patch: &mut Patch, count: f32) {
    let extra = Patch::from_ron(NEW_NOTES).expect("the new notes' sources read");
    for (at, mut source) in extra.modules.into_iter().enumerate() {
        if at == 0 {
            source.params.insert("voices".to_owned(), count.into());
        }
        source.position = Some((sources::FAR, at as f32 * sources::APART));
        patch.modules.push(source);
    }
    patch.cables.extend(extra.cables);
}

/// Adds a Scale in C major to `patch`, with an id no other module takes.
pub(super) fn c_major(patch: &mut Patch) {
    let mut scale = Patch::from_ron(C_MAJOR).expect("the C major scale reads");
    let mut module = scale.modules.remove(0);
    module.id = patch.modules.iter().map(|m| m.id).max().unwrap_or(0) + 1;
    patch.modules.push(module);
}
