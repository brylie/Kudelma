//! Fractal Noise's face: the curve as a mountain outline, what it played at
//! the left of now and what comes at the right, with its first layer behind
//! it (living-systems.md, Fractal Noise, rule 6).

use super::{FRACTAL_NOISE_STREAMS, FractalNoise};
use crate::history::{History, ages};
use crate::rand::seed_from;
use kudelma_core::{
    FaceDraw, FaceKind, FaceSpec, StateDraw, StateLive, StateLook, StateNow, StatePath, StateRun, StateSink, StateTime,
    StateView,
};
use kudelma_dsp::gradient_noise::Fbm;

/// How far the picture reaches to each side of now, in seconds: four new
/// slopes of the first layer at the default Rate.
const SECONDS: f32 = 8.0;

/// How many points of the curve each side has: more than one each px.
const POINTS: usize = 160;

/// Seconds from one point to the next.
const STEP: f32 = SECONDS / POINTS as f32;

/// What the curve played.
pub(super) type Past = History<POINTS>;

/// An empty past.
pub(super) fn past(sample_rate: f32) -> Past {
    Past::new(SECONDS, sample_rate)
}

/// The first layer's part of the sum at `noise`, as tall as it is in the
/// curve: each layer is half as tall as the last, so the heights add up to
/// `2 - 2^(1 - layers)`.
pub(super) fn first_layer(noise: &Fbm, layers: u32) -> f32 {
    let halves = 1u32 << layers.clamp(1, 31).saturating_sub(1);
    let heights = 2.0 - 1.0 / f64::from(halves);
    (noise.value(1) / heights) as f32
}

/// Gives the points of now and of what comes: the module's own arithmetic
/// run on from `noise`, a copy, at `rate` first-layer points a frame. The
/// first comes `ahead` frames from now and the others `every` frames apart,
/// where the past will keep them, so the curve does not shimmer as it moves.
pub(super) fn give_rest(
    mut noise: Fbm,
    out: f32,
    (rate, layers): (f64, u32),
    [ahead, every]: [u32; 2],
    sink: &mut StateSink<'_>,
) {
    sink.point([out, first_layer(&noise, layers)]);
    // The noise has moved past the frame now already.
    noise.tick(rate * f64::from(ahead.saturating_sub(1)), 1);
    for _ in 0..POINTS {
        let first = first_layer(&noise, layers);
        sink.point([noise.tick(rate * f64::from(every), layers) as f32, first]);
    }
}

/// A run of one look.
fn run(look: StateLook, points: Vec<[f32; 2]>) -> StateRun {
    StateRun { look, points }
}

/// The level the curve moves about, from edge to edge of the well.
fn middle() -> StateRun {
    run(StateLook::Guide, vec![[-2.0 * SECONDS, 0.0], [2.0 * SECONDS, 0.0]])
}

/// The first layer and the curve, as `curve` gives both at each time. One
/// layer is the curve itself, so it is not drawn twice.
fn first_of(params: &[f32], curve: &[([f32; 2], f32)]) -> Option<StateRun> {
    let alone = params[FractalNoise::LAYERS].round() <= 1.0;
    let same = curve.iter().all(|([_, y], first)| (y - first).abs() < 2e-3);
    let points = curve.iter().map(|&([x, _], first)| [x, first]).collect();
    (!alone && !same).then(|| run(StateLook::Thin, points))
}

/// The curve from its start, by the settings: the still shape.
fn shape(params: &[f32]) -> Vec<StateRun> {
    let seed = seed_from(params[FractalNoise::SEED]);
    let mut noise = Fbm::new(FRACTAL_NOISE_STREAMS.word(seed, 0, 0));
    let step = f64::from(params[FractalNoise::RATE] * STEP);
    let layers = params[FractalNoise::LAYERS].round() as u32;
    let curve: Vec<_> = (0..=2 * POINTS)
        .map(|i| {
            let first = first_layer(&noise, layers);
            ([i as f32 * STEP - SECONDS, noise.tick(step, layers) as f32], first)
        })
        .collect();
    let line = curve.iter().map(|&(point, _)| point).collect();
    let mut runs = vec![middle()];
    runs.extend(first_of(params, &curve));
    runs.push(run(StateLook::Bright, line));
    runs
}

/// The picture now: what the curve played, bright, up to the line at now,
/// and what comes at these settings, dim.
fn now(params: &[f32], points: &[[f32; 2]]) -> StateNow {
    let Some((&[since, _], rest)) = points.split_first().filter(|(_, rest)| rest.len() > POINTS) else {
        return StateNow {
            runs: Vec::new(),
            path: Vec::new(),
            named: None,
            across: None,
        };
    };
    let played = rest.len() - POINTS - 1;
    let times = ages(played, since)
        .chain([0.0])
        .chain((1..=POINTS).map(|i| i as f32 - since));
    let curve: Vec<_> = (times.zip(rest))
        .map(|(steps, &[y, first])| ([steps * STEP, y], first))
        .collect();
    let line: Vec<[f32; 2]> = curve.iter().map(|&(point, _)| point).collect();
    let mut runs = vec![middle(), run(StateLook::Thin, vec![[0.0, -1.0], [0.0, 1.0]])];
    runs.extend(first_of(params, &curve));
    runs.push(run(StateLook::Edge, line[played..].to_vec()));
    runs.push(run(StateLook::Bright, line[..=played].to_vec()));
    StateNow {
        runs,
        path: vec![line[played]],
        named: None,
        across: None,
    }
}

/// Fractal Noise's face (module-faces.md, The shape form, Time across).
pub(super) static FACE: FaceSpec = FaceSpec {
    kind: FaceKind::StateSpace,
    handles: &[],
    shows: &[],
    reads: &[],
    mode: None,
    draws: FaceDraw::StateSpace(StateDraw {
        views: &[StateView {
            x: "out",
            y: "out",
            frame: [-1.0, 1.0],
            path: StatePath::Point,
            arms: None,
            cycles: 1,
        }],
        view: |_| 0,
        shape,
        rule: None,
        live: Some(StateLive {
            points: Past::POINTS + 1 + POINTS,
            draw: now,
        }),
        image: None,
        time: Some(StateTime {
            across: |_| [-SECONDS, SECONDS],
            from_now: true,
        }),
        rate: "rate",
        place: |_, _| String::new(),
        handle: None,
        held: None,
    }),
};

#[cfg(test)]
mod tests;
