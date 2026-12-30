//! What the feedback loop of a song that plays itself costs (arrangement.md,
//! Performance note, #55).
//!
//! `patch-library/patches/marimba-relay.ron` runs two ways:
//!
//! - `loop`: as it is. End, counter, select, and Play make a loop, so the
//!   engine runs those modules one sample at a time.
//! - `open`: the same modules, without the four cables that close the loop, so
//!   each runs a block at a time.
//!
//! Each run starts with a reset and plays the first two bars, less a few
//! blocks. In them both play loop A1 and the sound is the same, sample for sample,
//! which the benchmark checks. So the difference is the loop's cost and
//! nothing else. The cases take turns, so other work on the machine disturbs them
//! alike.
//!
//! Run with: `cargo bench -p kudelma-modules --bench arrangement`.

use kudelma_core::{EngineConfig, EngineParts, create_engine};
use kudelma_patch::Patch;
use std::hint::black_box;
use std::time::{Duration, Instant};

/// Frames in one call of the engine.
const BLOCK: usize = 128;
/// Blocks in one run: two bars at 108 BPM are 1,666.
const RUN: usize = 1_660;
/// Runs of each case.
const RUNS: usize = 60;

/// The parts of the patch, by the names of their definitions.
const PARTS: [&str; 2] = ["part a", "part b"];
/// The Song tile in the patch.
const SONG: u32 = 2;
/// The 1-Sample Delay after a part's ends, in the part.
const END_DELAY: u32 = 6;

/// One case: a playing patch.
struct Case {
    name: &'static str,
    parts: EngineParts,
    runs: Vec<Duration>,
    /// The left side of the last run.
    left: Vec<f32>,
}

/// The patch in a new engine, with its loop or `open`.
fn patch(open: bool) -> EngineParts {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../patch-library/patches/marimba-relay.ron");
    let mut patch = Patch::from_ron(&std::fs::read_to_string(path).unwrap()).unwrap();
    for name in PARTS {
        let part = patch.subpatches.get_mut(name).expect("a part");
        if open {
            let before = part.cables.len();
            part.cables.retain(|cable| cable.to.0 != END_DELAY);
            assert_eq!(part.cables.len(), before - 1);
        }
    }
    if open {
        // A part that is done tells the song, and that is a loop too.
        patch
            .cables
            .retain(|cable| !(cable.to.0 == SONG && cable.from.1 == "done"));
    }
    let mut parts = create_engine(kudelma_modules::registry(), EngineConfig::default());
    patch.load_into(&mut parts.controller).unwrap();
    assert_eq!(parts.controller.last_report().loops.is_empty(), open);
    parts
}

impl Case {
    /// Plays the first two bars after a reset, and gives the time of the
    /// engine's part.
    fn run(&mut self) -> Duration {
        self.parts.controller.reset_transport().unwrap();
        self.left.clear();
        let (mut left, mut right) = ([0.0; BLOCK], [0.0; BLOCK]);
        let mut time = Duration::ZERO;
        for _ in 0..RUN {
            let start = Instant::now();
            self.parts.engine.process(&mut left, &mut right);
            time += start.elapsed();
            black_box(&right);
            self.left.extend_from_slice(&left);
        }
        time
    }
}

fn main() {
    let mut cases = [("loop", false), ("open", true)].map(|(name, open)| Case {
        name,
        parts: patch(open),
        runs: Vec::with_capacity(RUNS),
        left: Vec::with_capacity(RUN * BLOCK),
    });
    for case in &mut cases {
        case.run();
    }
    for _ in 0..RUNS {
        for case in &mut cases {
            let time = case.run();
            case.runs.push(time);
        }
        let [with, open] = &cases;
        assert!(with.left == open.left, "both play the same two bars");
        assert!(with.left.iter().any(|&x| x != 0.0), "the patch sounds");
    }
    for case in &mut cases {
        case.runs.sort();
        let block = |at: usize| case.runs[at].as_secs_f64() * 1e6 / RUN as f64;
        let (median, fastest) = (block(RUNS / 2), block(0));
        let budget = BLOCK as f64 / 48_000.0 * 1e6;
        let report = case.parts.controller.last_report();
        println!(
            "{}: median {median:.2} µs a block, fastest {fastest:.2}, {:.2} % of real time at 48 kHz, {} modules, {} in the loop",
            case.name,
            median / budget * 100.0,
            report.modules,
            report.loops.iter().map(|l| l.modules.len()).sum::<usize>(),
        );
    }
}
