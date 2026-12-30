//! Wandering Particle's face: the particle between its two walls, with the
//! way it came behind it (living-systems.md, Wandering Particle, rule 5).

use crate::history::{History, ages};
use kudelma_core::{
    FaceDraw, FaceKind, FaceSpec, StateDraw, StateLive, StateLook, StateNow, StatePath, StateRun, StateTime, StateView,
};

/// How much of its past the picture shows, in seconds: long enough to see it
/// wander at the default Speed, where it crosses the box in about 10.
const SECONDS: f32 = 20.0;

/// How many places of it are kept: about one each px of the picture.
const PLACES: usize = 200;

/// The places the particle was in.
pub(super) type Past = History<PLACES>;

/// An empty past.
pub(super) fn past(sample_rate: f32) -> Past {
    Past::new(SECONDS, sample_rate)
}

/// The two walls and the middle between them, from edge to edge of the well.
fn walls(_: &[f32]) -> Vec<StateRun> {
    let level = |look, y| StateRun {
        look,
        points: vec![[-2.0 * SECONDS, y], [SECONDS, y]],
    };
    vec![
        level(StateLook::Guide, 0.0),
        level(StateLook::Wall, 1.0),
        level(StateLook::Wall, -1.0),
    ]
}

/// The picture now: the walls, and the places the particle was in, up to
/// where it is.
fn now(params: &[f32], points: &[[f32; 2]]) -> StateNow {
    let mut path = Vec::new();
    if let [[since, _], past @ .., [here, _]] = points {
        let step = SECONDS / PLACES as f32;
        path.extend(ages(past.len(), *since).zip(past).map(|(age, &[y, _])| [age * step, y]));
        path.push([0.0, *here]);
    }
    StateNow {
        runs: walls(params),
        path,
        named: None,
        across: None,
    }
}

/// Wandering Particle's face (module-faces.md, The shape form, Time across).
pub(super) static FACE: FaceSpec = FaceSpec {
    kind: FaceKind::StateSpace,
    handles: &[],
    shows: &[],
    reads: &[],
    mode: None,
    draws: FaceDraw::StateSpace(StateDraw {
        views: &[StateView {
            x: "position",
            y: "position",
            frame: [-1.0, 1.0],
            path: StatePath::Line,
            arms: None,
            cycles: 1,
        }],
        view: |_| 0,
        shape: walls,
        rule: None,
        live: Some(StateLive {
            points: Past::POINTS + 1,
            draw: now,
        }),
        image: None,
        time: Some(StateTime {
            across: |_| [-SECONDS, 0.0],
            from_now: true,
        }),
        rate: "speed",
        place: |_, _| String::new(),
        handle: None,
        held: None,
    }),
};

#[cfg(test)]
mod tests;
