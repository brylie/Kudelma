//! Chaos Steps' face: the map itself, a hump, with the staircase of its
//! last steps against it (living-systems.md, Chaos Steps, rules 5 and 6).

use super::IteratedMap;
use kudelma_core::{FaceDraw, FaceKind, FaceSpec, StateDraw, StateLook, StatePath, StateRun, StateView};
use kudelma_dsp::systems::iterated_map::r;

/// How many steps the staircase shows: enough for a cycle of 8 to come
/// round four times, and for chaos to trace the hump.
const STEPS: u16 = 32;

/// The lines the hump is drawn with, enough for a smooth top.
const HUMP_LINES: u16 = 64;

/// The map's next value from `x`, at these parameters' Chaos: `r x (1 - x)`
/// (May 1976).
fn next(params: &[f32], x: f64) -> f64 {
    r(f64::from(params[IteratedMap::CHAOS])) * x * (1.0 - x)
}

/// The hump: each value's next one.
fn hump(params: &[f32]) -> Vec<[f32; 2]> {
    let point = |i| {
        let x = f64::from(i) / f64::from(HUMP_LINES);
        [x as f32, next(params, x) as f32]
    };
    (0..=HUMP_LINES).map(point).collect()
}

/// The diagonal, where a value would be its own next, and the hump over it.
fn shape(params: &[f32]) -> Vec<StateRun> {
    vec![
        StateRun {
            look: StateLook::Guide,
            points: vec![[0.0, 0.0], [1.0, 1.0]],
        },
        StateRun {
            look: StateLook::Bright,
            points: hump(params),
        },
    ]
}

/// Chaos Steps' face (module-faces.md, The shape form).
pub(super) static FACE: FaceSpec = FaceSpec {
    kind: FaceKind::StateSpace,
    handles: &[],
    shows: &["chaos"],
    reads: &[],
    mode: None,
    draws: FaceDraw::StateSpace(StateDraw {
        views: &[StateView {
            x: "previous",
            y: "out",
            frame: [0.0, 1.0],
            path: StatePath::Stairs,
            arms: None,
            cycles: STEPS,
        }],
        view: |_| 0,
        shape,
        rule: Some(hump),
        time: None,
        rate: "rate",
        place: |_, _| String::new(),
        handle: None,
        held: None,
        live: None,
        image: None,
    }),
};

#[cfg(test)]
mod tests;
