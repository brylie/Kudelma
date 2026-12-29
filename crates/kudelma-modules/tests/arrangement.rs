//! The worked example of the arrangement specification plays itself
//! (arrangement.md, FR-LIB-22, #55): `patch-library/patches/marimba-relay.ron`
//! as it ships, with its Note Cycles, at a faster tempo.

use crate::{clock_logic, common, note_cycle};

use clock_logic::{add, rises};
use common::{SAMPLE_RATE, patch_path, render_with};
use kudelma_core::testing::output_high;
use kudelma_core::{EngineConfig, EngineParts, ModuleId, ProbeId, ProbeKind, create_engine, input, output, param};
use kudelma_modules::seq::NOTE_CYCLE;
use kudelma_modules::{transport, voice};
use kudelma_patch::{FlatIds, ModulePath, Patch, PatchModule};

/// Frames in a bar at the tempo of these tests, 300 BPM.
const BAR: usize = 38_400;

/// The block sizes every test here runs at.
const BLOCKS: [usize; 3] = [1, 77, 512];

/// The tiles of the patch: the Transport, part A, and part B.
const TRANSPORT: u32 = 1;
const PART_A: u32 = 3;
const PART_B: u32 = 4;

/// The Note Cycles, by their names in the patch and their paths.
const CYCLES: [(&str, [u32; 2]); 6] = [
    ("A1", [PART_A, 20]),
    ("A2", [PART_A, 21]),
    ("A3", [PART_A, 22]),
    ("A4", [PART_A, 23]),
    ("B1", [PART_B, 20]),
    ("B2", [PART_B, 21]),
];

/// The order the specification gives, one cycle for each bar: every loop of a
/// part twice, twice round, then the other part. The song starts again after
/// these 24 bars.
const ORDER: [&str; 24] = [
    "A1",
    "A1",
    "A2",
    "A2",
    "A3",
    "A3",
    "A4",
    "A4", // Part A, first round.
    "A1",
    "A1",
    "A2",
    "A2",
    "A3",
    "A3",
    "A4",
    "A4", // Part A, second round.
    "B1",
    "B1",
    "B2",
    "B2", // Part B, first round.
    "B1",
    "B1",
    "B2",
    "B2", // Part B, second round.
];

/// The patch in an engine, with a probe on the notes of each cycle.
struct Song {
    parts: EngineParts,
    cycles: Vec<ModuleId>,
    probes: Vec<ProbeId>,
}

/// The patch without its instruments and effects, which hear the song and never
/// answer it, so the tests render only what decides what plays. How the patch
/// sounds is checked by its reference in `tests/patches.rs`.
fn without_sound() -> Patch {
    let mut patch = common::load_patch(&patch_path("marimba-relay.ron"));
    for part in ["part a", "part b"] {
        let part = patch.subpatches.get_mut(part).expect("a part");
        // From the output back to the cycles.
        let out = part.modules.iter().find(|m| m.label.as_deref() == Some("out"));
        let mut sound = vec![out.expect("the part's sound").id];
        while let Some(&from) = part
            .cables
            .iter()
            .filter(|cable| sound.contains(&cable.to.0))
            .map(|cable| &cable.from.0)
            .find(|&&from| !sound.contains(&from) && !is_cycle(&part.modules, from))
        {
            sound.push(from);
        }
        assert!(sound.len() > 3, "a mixer, a merge, and the instruments");
        // The output itself stays, since the patch has a cable from it.
        sound.remove(0);
        part.modules.retain(|m| !sound.contains(&m.id));
        part.cables
            .retain(|c| !sound.contains(&c.from.0) && !sound.contains(&c.to.0));
        part.exposed.clear();
        part.panel = None;
    }
    patch
}

/// Whether module `id` is a Note Cycle.
fn is_cycle(modules: &[PatchModule], id: u32) -> bool {
    modules.iter().any(|m| m.id == id && m.kind == NOTE_CYCLE.kind())
}

/// Loads `patch` at 300 BPM. A Voice Merge on each cycle says when any of
/// its voices plays.
fn song(patch: &Patch) -> Song {
    let mut parts = create_engine(kudelma_modules::registry(), EngineConfig::with_sample_rate(SAMPLE_RATE));
    let mut ids = FlatIds::new();
    patch
        .load_with_ids(&mut parts.controller, &mut ids)
        .expect("the patch loads");
    let id = |path: &[u32]| ids.get(&ModulePath(path.to_vec())).expect("a module of the patch");
    let c = &mut parts.controller;
    c.set(id(&[TRANSPORT]), param!(transport::TRANSPORT, "tempo"), 300.0)
        .unwrap();
    let cycles: Vec<_> = CYCLES.iter().map(|(_, path)| id(path)).collect();
    let probes = cycles
        .iter()
        .map(|&cycle| {
            let any = add(c, &voice::MERGE, &[]);
            for to in [input!(voice::MERGE, "in"), input!(voice::MERGE, "gate")] {
                c.connect_ports(cycle, output!(NOTE_CYCLE, "gate"), any, to).unwrap();
            }
            let port = c.output(any, output!(voice::MERGE, "gate")).unwrap();
            c.add_probe(port, ProbeKind::Scope).unwrap()
        })
        .collect();
    c.commit().unwrap();
    Song { parts, cycles, probes }
}

impl Song {
    /// Plays `frames` in blocks of `block`, and adds the gate of each cycle
    /// to `gates`.
    fn play(&mut self, frames: usize, block: usize, gates: &mut [Vec<f32>]) {
        let probes = &self.probes;
        let mut read = |parts: &mut EngineParts| {
            for chunk in parts.telemetry.scope() {
                let index = probes.iter().position(|&id| id == chunk.probe).unwrap();
                gates[index].extend_from_slice(chunk.samples());
            }
        };
        render_with(&mut self.parts, frames, block, &[], |_, parts| read(parts));
        read(&mut self.parts);
    }
}

/// Checks that in each bar only the cycle that [`ORDER`] gives is heard, and
/// that it strikes its first note on the bar line. A cycle waits 0.2 ms at a
/// new loop, and a rise of its Play comes one frame after the line, so 20 frames
/// is on the line.
fn assert_order(gates: &[Vec<f32>], case: &str) {
    for bar in 0..gates[0].len() / BAR {
        let span = bar * BAR..(bar + 1) * BAR;
        let heard: Vec<&str> = CYCLES
            .iter()
            .zip(gates)
            // A note that ends on the line may last a frame of the next bar.
            .filter(|(_, gate)| gate[span.start + 2..span.end].iter().any(|&x| output_high(x)))
            .map(|((name, _), _)| *name)
            .collect();
        let expected = ORDER[bar % ORDER.len()];
        assert_eq!(heard, [expected], "{case}, bar {}", bar + 1);
        let playing = CYCLES.iter().position(|(name, _)| *name == expected).unwrap();
        let first = rises(&gates[playing][span])[0];
        assert!(
            first <= 20,
            "{case}, bar {}: {expected} starts {first} frames late",
            bar + 1
        );
    }
}

/// The song plays part A, part B, and part A again, each loop twice and each
/// part two rounds, in the order of the specification and on the bar lines. A
/// Reset in the middle of part B sends it to the top, and it plays the same
/// order from there. Every block size plays the same frames.
#[test]
fn the_song_plays_its_parts_in_order_and_again_after_a_reset() {
    // Into part A's second loop the second time.
    const FIRST: usize = 27;
    // To the end of part A, and into part B.
    const AFTER_RESET: usize = 18;
    // Half way through a bar of B2, in the second time the song goes round.
    const RESET: usize = 42 * BAR + BAR / 2;
    const { assert!(RESET > FIRST * BAR) };
    let mut first: Option<[Vec<Vec<f32>>; 2]> = None;
    for block in BLOCKS {
        let mut song = song(&without_sound());
        let mut before = vec![Vec::new(); CYCLES.len()];
        song.play(RESET, block, &mut before);
        assert_order(&before, &format!("from the start, block {block}"));
        let b2 = &before[CYCLES.len() - 1];
        assert!(!rises(&b2[42 * BAR..]).is_empty(), "the reset comes while B2 plays");

        song.parts.controller.reset_transport().expect("the reset is sent");
        let mut after = vec![Vec::new(); CYCLES.len()];
        song.play(AFTER_RESET * BAR, block, &mut after);
        assert_order(&after, &format!("after the reset, block {block}"));

        let played = [before, after];
        match &first {
            Some(first) => assert!(played == *first, "block {block} plays the same frames as block 1"),
            None => first = Some(played),
        }
    }
}

/// All the delays the loops need are in the patch: the compiler adds none, and
/// there is one on the way from each cycle's End to its Play (arrangement.md,
/// Worked example).
#[test]
fn the_patch_places_its_own_delays() {
    let song = song(&common::load_patch(&patch_path("marimba-relay.ron")));
    let c = &song.parts.controller;
    assert_eq!(c.last_report().inserted_delays().count(), 0);
    for (&cycle, (name, _)) in song.cycles.iter().zip(CYCLES) {
        assert_eq!(note_cycle::delays_to_play(c, cycle), 1, "{name}");
    }
}
