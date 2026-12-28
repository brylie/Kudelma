//! Escape-Time Fractal's face: the set as an image, the point, and its orbit
//! (living-systems.md, Escape-Time Fractal, rule 8; ADR-0107).

use super::{EscapeTimeFractal as Fractal, chosen, middle, setting};
use kudelma_core::{
    FaceDraw, FaceKind, FaceSpec, Handle, ImageView, StateDraw, StateImage, StateLive, StateLook, StateNow, StatePath,
    StateRun, StateView,
};
use kudelma_dsp::systems::escape_time::{Set, escape_after, first_steps};

/// How many of the orbit's first steps the face joins: enough to see its
/// spiral, few enough to follow.
const JOINED: usize = 8;

/// The view at these settings: the set's choice, its own number, the place at
/// the middle, which Centre counts from the set's own,
/// half the view's width, and Limit.
pub(super) fn view(params: &[f32]) -> ImageView {
    let at = |k: usize| setting(k, params[k]);
    let set = chosen(at(Fractal::SET), (at(Fractal::JULIA_X), at(Fractal::JULIA_Y)));
    [
        at(Fractal::SET).round(),
        at(Fractal::JULIA_X),
        at(Fractal::JULIA_Y),
        middle(set) + at(Fractal::CENTRE_X),
        at(Fractal::CENTRE_Y),
        2.0 / at(Fractal::ZOOM),
        at(Fractal::LIMIT).round(),
    ]
}

/// Where `place` is in the view: -1 to 1 from edge to edge, past them for a
/// place that is not in it.
pub(super) fn seen(&[.., centre_x, centre_y, span, _]: &ImageView, place: (f64, f64)) -> [f32; 2] {
    [
        ((place.0 - centre_x) / span) as f32,
        ((place.1 - centre_y) / span) as f32,
    ]
}

/// The set and the place of a point of the view.
fn place(&[choice, julia_x, julia_y, centre_x, centre_y, span, _]: &ImageView, at: [f32; 2]) -> (Set, (f64, f64)) {
    let [x, y] = at.map(f64::from);
    (
        chosen(choice, (julia_x, julia_y)),
        (centre_x + x * span, centre_y + y * span),
    )
}

/// How many steps the orbit of a point of the view stays, `None` for one that
/// never escapes, and Limit.
fn stay(view: &ImageView, at: [f32; 2]) -> (Option<u32>, u32) {
    let (set, point) = place(view, at);
    let limit = view[6] as u32;
    (escape_after(set, point, limit), limit)
}

/// How bright the image is at a point of the view: 0 inside the set, and
/// outside brighter the longer the orbit stays. By the root of its share of
/// Limit, as most places escape within a few steps and would all look dark.
fn bright(view: &ImageView, at: [f32; 2]) -> u8 {
    let (stayed, limit) = stay(view, at);
    stayed.map_or(0, |steps| {
        let share = f64::from(steps + 1) / f64::from(limit + 1);
        1 + (254.0 * share.sqrt()) as u8
    })
}

/// The settings X and Y, where the reticle is.
fn set(params: &[f32]) -> [f32; 2] {
    [params[Fractal::X], params[Fractal::Y]]
}

/// True for a point the view shows.
fn shows(point: &[f32; 2]) -> bool {
    point.iter().all(|v| v.abs() <= 1.0)
}

/// The first steps of the orbit of a point of the view, from the point itself.
/// For the Mandelbrot set the first step lands on it, and a Julia orbit starts
/// there. They are worked out from the place, as the image is, so they stand
/// still while the orbit plays them.
fn steps(view: &ImageView, at: [f32; 2]) -> Vec<[f32; 2]> {
    let (set, point) = place(view, at);
    let after = first_steps(set, point).take(JOINED).map(|z| seen(view, z));
    std::iter::once(at).chain(after).collect()
}

/// The picture now, from the point and then where the orbit is. A place that
/// the view does not show is left out. While the jacks hold the point away from
/// the reticle, a dashed line runs to it.
fn now(params: &[f32], points: &[[f32; 2]]) -> StateNow {
    let Some((&point, orbit)) = points.split_first() else {
        return StateNow {
            runs: Vec::new(),
            path: Vec::new(),
            named: None,
            across: None,
        };
    };
    let mut runs = vec![StateRun {
        look: StateLook::Orbit,
        points: steps(&view(params), point),
    }];
    let reticle = set(params);
    let apart = (point[0] - reticle[0]).hypot(point[1] - reticle[1]);
    if apart > 1e-3 && shows(&point) {
        runs.push(StateRun {
            look: StateLook::Shift,
            points: vec![reticle, point],
        });
        runs.push(StateRun {
            look: StateLook::Held,
            points: vec![point],
        });
    }
    StateNow {
        runs,
        path: orbit.iter().copied().filter(shows).collect(),
        named: Some(point),
        across: None,
    }
}

/// How long the orbit of the point stays, for the face's words and the hover
/// text of its reticle: the share of Limit that Count gives.
fn side(params: &[f32], point: [f32; 2]) -> String {
    match stay(&view(params), point) {
        (Some(steps), limit) => format!("Stays {steps} of {limit} steps"),
        (None, _) => "Never leaves".to_string(),
    }
}

/// Escape-Time Fractal's face (module-faces.md, The shape form).
pub(super) static FACE: FaceSpec = FaceSpec {
    kind: FaceKind::StateSpace,
    handles: &[Handle::both("x", "y")],
    shows: &[],
    reads: &[],
    mode: Some("set"),
    draws: FaceDraw::StateSpace(StateDraw {
        views: &[StateView {
            x: "x",
            y: "y",
            frame: [-1.0, 1.0],
            path: StatePath::Point,
            arms: None,
            cycles: 1,
        }],
        view: |_| 0,
        shape: |_| Vec::new(),
        rule: None,
        live: Some(StateLive { points: 2, draw: now }),
        image: Some(StateImage { view, at: bright }),
        time: None,
        rate: "rate",
        place: side,
        handle: Some(|params, _| set(params)),
        held: None,
    }),
};

#[cfg(test)]
mod tests;
