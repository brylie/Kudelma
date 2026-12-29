//! What a Scene costs in a large patch (scene.md, In the engine, rule 7).
//!
//! Each case plays the same patch with every voice held, and only the engine's
//! part is timed. The cases take turns, a short run each, so other work on the
//! machine disturbs them all alike. The median run and the fastest are printed.
//!
//! - `alone`: the patch as it is.
//! - `rest`: with a Scene of 64 controls that does nothing.
//! - `select`: `rest`, with a cable into Select, so the engine splits its
//!   blocks at the 32-frame grid.
//! - `morph`: `rest`, during a morph of all 64 controls.
//! - `split`: the patch as it is, called with 32 frames at a time. What
//!   `select` costs above this is the Scene's own work.
//!
//! Then it times each block around a short morph, because one slow block makes
//! a dropout, and an average hides it.
//!
//! Run with: `cargo bench -p kudelma-modules --bench scene`.

use kudelma_core::{
    EngineConfig, EngineParts, MidiEvent, ModuleId, SceneControl, SceneList, create_engine, input, output, param,
};
use kudelma_modules::{math, ui};
use kudelma_patch::Patch;
use std::hint::black_box;
use std::time::{Duration, Instant};

/// Frames in one call of the engine.
const BLOCK: usize = 128;
/// The grid that the engine splits a block at.
const GRID: usize = 32;
/// Blocks in one timed run.
const RUN: usize = 150;
/// Blocks that the short morph lasts.
const SHORT_MORPH: usize = 4;
/// Blocks timed one by one, from the one in which the morph starts.
const AROUND: usize = 12;
/// Short morphs timed.
const MORPHS: usize = 400;
/// Runs of each case.
const RUNS: usize = 60;
/// Controls that move.
const CONTROLS: usize = 64;
/// Two four-note chords, so all 8 voices play.
const NOTES: [u8; 8] = [48, 52, 55, 59, 60, 64, 67, 71];

/// What a case adds to the patch.
#[derive(Clone, Copy, PartialEq)]
enum Added {
    Nothing,
    Rest,
    Select,
    Morph,
}

/// One case: a playing patch.
struct Case {
    name: &'static str,
    /// Frames in one call.
    block: usize,
    parts: EngineParts,
    runs: Vec<Duration>,
}

/// A library patch in a new engine, with its notes held.
fn patch(file: &str, added: Added) -> EngineParts {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../patch-library/patches")
        .join(file);
    let patch = Patch::from_ron(&std::fs::read_to_string(path).unwrap()).unwrap();
    let mut parts = create_engine(kudelma_modules::registry(), EngineConfig::default());
    patch.load_into(&mut parts.controller).unwrap();
    if added != Added::Nothing {
        add_scene(&mut parts, added);
    }
    for note in NOTES {
        assert!(parts.midi.send(MidiEvent::note_on(0, 0, note, 100)));
    }
    parts
}

/// Adds a Scene that moves each control from its value in the patch to one 5 %
/// of the travel away, so the sound, and what it costs, stays nearly the same.
/// A morph takes 64 seconds, longer than all the runs together. Returns the
/// Scene.
fn add_scene(parts: &mut EngineParts, added: Added) -> ModuleId {
    let controls = controls(parts);
    assert_eq!(controls.len(), CONTROLS, "the patch has fewer controls");
    let c = &mut parts.controller;
    let scene = c.add_module(&ui::SCENE).unwrap();
    c.set(scene, param!(ui::SCENE, "morph"), ui::LONGEST_MORPH).unwrap();
    c.set(scene, param!(ui::SCENE, "unit"), 2.0).unwrap();
    c.set(scene, param!(ui::SCENE, "start_at"), 0.0).unwrap();
    let list = SceneList {
        names: vec![String::new(); 2],
        controls: controls
            .into_iter()
            .map(|(target, param)| {
                let node = c.graph().node(target).unwrap();
                let spec = node.spec(param).unwrap();
                let present = spec.normalize(node.params[param]);
                let near = if present > 0.5 { present - 0.05 } else { present + 0.05 };
                SceneControl {
                    target,
                    param,
                    values: vec![spec.saved(node.params[param]), spec.saved(spec.denormalize(near))],
                    curve: None,
                    now: None,
                }
            })
            .collect(),
    };
    c.set_scenes(scene, list).unwrap();
    if added == Added::Select {
        let still = c.add_module(&math::CONSTANT).unwrap();
        c.connect_ports(
            still,
            output!(math::CONSTANT, "out"),
            scene,
            input!(ui::SCENE, "select"),
        )
        .unwrap();
    }
    c.commit().unwrap();
    if added == Added::Morph {
        parts.engine.process(&mut [0.0; BLOCK], &mut [0.0; BLOCK]);
        parts.controller.ask_scene(scene, 1).unwrap();
    }
    scene
}

/// The first controls of the patch that a scene could hold, those with the
/// most voices first, because each voice takes the value.
fn controls(parts: &EngineParts) -> Vec<(ModuleId, usize)> {
    let mut all: Vec<(usize, ModuleId, usize)> = parts
        .controller
        .graph()
        .nodes()
        .filter(|(_, node)| !node.is_intrinsic() && !node.descriptor.role.is_transport())
        .flat_map(|(id, node)| {
            let slots = parts.controller.slots_of(id);
            node.descriptor
                .params
                .iter()
                .enumerate()
                .filter(|(_, spec)| !spec.options.shapes_graph && !spec.is_transient() && !spec.options.integer)
                .map(move |(index, _)| (slots, id, index))
        })
        .collect();
    all.sort_by_key(|&(slots, id, index)| (std::cmp::Reverse(slots), id, index));
    all.truncate(CONTROLS);
    all.into_iter().map(|(_, id, index)| (id, index)).collect()
}

impl Case {
    /// Plays one run and returns the time the engine took.
    fn run(&mut self) -> Duration {
        let mut left = [0.0f32; BLOCK];
        let mut right = [0.0f32; BLOCK];
        let start = Instant::now();
        for _ in 0..RUN * BLOCK / self.block {
            self.parts
                .engine
                .process(&mut left[..self.block], &mut right[..self.block]);
            black_box(&left);
        }
        start.elapsed()
    }
}

/// Times each block around a short morph, many times, and prints the median of
/// each place. Block 0 starts the morph and block [`SHORT_MORPH`] ends it. The
/// later ones are at rest.
fn around_a_morph(file: &str) {
    let mut parts = patch(file, Added::Nothing);
    let scene = add_scene(&mut parts, Added::Rest);
    let seconds = (SHORT_MORPH * BLOCK) as f32 / 48_000.0;
    parts
        .controller
        .set(scene, param!(ui::SCENE, "morph"), seconds)
        .unwrap();
    parts.controller.commit().unwrap();
    let (mut left, mut right) = ([0.0f32; BLOCK], [0.0f32; BLOCK]);
    for _ in 0..RUN {
        parts.engine.process(&mut left, &mut right);
    }
    let mut times: [Vec<Duration>; AROUND] = std::array::from_fn(|_| Vec::with_capacity(MORPHS));
    let mut moved = 0;
    for morph in 0..MORPHS {
        parts.controller.ask_scene(scene, 1 - morph % 2).unwrap();
        for place in &mut times {
            let start = Instant::now();
            parts.engine.process(&mut left, &mut right);
            place.push(start.elapsed());
            black_box(&left);
        }
        moved += parts.controller.sync_midi().len();
    }
    for place in &mut times {
        place.sort();
    }
    // The slowest block too, because a median cannot show a dropout.
    let nth = |at: usize| {
        let each = times
            .iter()
            .map(|place| format!("{:.0}", place[at].as_secs_f64() * 1e6));
        each.collect::<Vec<_>>().join(" ")
    };
    println!(
        "{file} blocks around a morph, median µs: {}; slowest µs: {}; {:.1} moved a morph",
        nth(MORPHS / 2),
        nth(MORPHS - 1),
        moved as f64 / MORPHS as f64,
    );
}

fn main() {
    for file in ["polysynth-large.ron", "broken-beat.ron"] {
        let mut cases = [
            ("alone", Added::Nothing),
            ("rest", Added::Rest),
            ("select", Added::Select),
            ("morph", Added::Morph),
            ("split", Added::Nothing),
        ]
        .map(|(name, added)| Case {
            name,
            block: if name == "split" { GRID } else { BLOCK },
            parts: patch(file, added),
            runs: Vec::with_capacity(RUNS),
        });
        for case in &mut cases {
            case.run();
        }
        for _ in 0..RUNS {
            for case in &mut cases {
                let time = case.run();
                case.runs.push(time);
            }
        }
        for case in &mut cases {
            let slots: usize = case
                .parts
                .controller
                .graph()
                .nodes()
                .map(|(id, _)| case.parts.controller.slots_of(id))
                .sum();
            // How many controls the Scene moved, to show that a morph ran.
            let moved = case.parts.controller.sync_midi().len();
            case.runs.sort();
            let ns = |at: usize| case.runs[at].as_secs_f64() * 1e9 / (RUN * BLOCK) as f64;
            let (median, fastest) = (ns(RUNS / 2), ns(0));
            println!(
                "{file} {}: median {median:.1} ns a frame, fastest {fastest:.1}, {:.2} % of real time at 48 kHz, {slots} instances, {moved} moved",
                case.name,
                median * 48_000.0 / 1e7,
            );
        }
        around_a_morph(file);
    }
}
