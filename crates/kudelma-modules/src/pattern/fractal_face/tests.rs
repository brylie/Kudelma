use super::*;
use crate::pattern::ESCAPE_TIME;

/// The parameters at their defaults, with these set.
fn params(set: &[(usize, f32)]) -> Vec<f32> {
    let mut values: Vec<f32> = ESCAPE_TIME.params.iter().map(|p| p.default).collect();
    for &(index, value) in set {
        values[index] = value;
    }
    values
}

/// At the defaults the middle of the view, -0.5, is inside the set, its left
/// edge escapes at once, and a place by the set's edge is brighter.
#[test]
fn the_image_is_dark_inside_and_bright_at_the_edge() {
    let view = view(&params(&[]));
    assert_eq!(bright(&view, [0.0, 0.0]), 0);
    let far = bright(&view, [-1.0, 1.0]);
    let near = bright(&view, [0.4, 0.0]);
    assert!(far > 0 && near > far, "{far} and {near}");
    assert_eq!(side(&params(&[]), [0.0, 0.0]), "Never leaves");
    // The corner is outside the escape radius after one step: a count of 0.
    // c = 0.3 on the real line runs past the cusp at 1/4 and stays 11 steps
    // before the one that passes 2: 11 / 64.
    assert_eq!(side(&params(&[]), [-1.0, 1.0]), "Stays 0 of 64 steps");
    assert_eq!(side(&params(&[]), [0.4, 0.0]), "Stays 11 of 64 steps");
}

/// Two settings that change no picture leave the image's numbers alone, so it
/// is not worked out again; Zoom, Limit, and Set change them.
#[test]
fn only_the_view_makes_a_new_image() {
    let base = view(&params(&[]));
    assert_eq!(view(&params(&[(Fractal::RATE, 20.0), (Fractal::X, 0.5)])), base);
    for changed in [(Fractal::ZOOM, 3.0), (Fractal::LIMIT, 32.0), (Fractal::SET, 1.0)] {
        assert_ne!(view(&params(&[changed])), base);
    }
}

/// A place and its point in the view are each other's inverse, close up too.
#[test]
fn a_place_is_seen_where_the_view_has_it() {
    let view = view(&params(&[(Fractal::ZOOM, 5_000.0), (Fractal::CENTRE_X, -0.243_6)]));
    let (_, there) = place(&view, [0.25, -0.75]);
    let [x, y] = seen(&view, there);
    assert!((x - 0.25).abs() < 1e-4 && (y + 0.75).abs() < 1e-4, "{x} and {y}");
}

/// The picture joins the first steps of the point's orbit, worked out from the
/// place: they stand still while the orbit plays. A Mandelbrot orbit's first
/// step is the point itself. One that leaves ends with the step that left.
#[test]
fn the_picture_joins_the_first_steps() {
    let still = params(&[(Fractal::X, 0.0), (Fractal::Y, 0.0)]);
    let joined = |orbit: [f32; 2]| now(&still, &[[0.0, 0.0], orbit]).runs[0].clone();
    let steps = joined([0.25, 0.0]);
    assert_eq!((steps.look, steps.points.len()), (StateLook::Orbit, JOINED + 1));
    assert_eq!(steps.points[0], [0.0, 0.0]);
    // z = c² + c at c = -0.5 is -0.25, a quarter of half the view from its middle.
    let half = 2.0 / still[Fractal::ZOOM];
    assert!((steps.points[1][0] - 0.25 / half).abs() < 1e-6, "{:?}", steps.points);
    assert_eq!(
        steps.points,
        joined([0.5, 0.5]).points,
        "where the orbit is changes nothing"
    );
    let out = now(&still, &[[-1.0, 1.0], [0.0, 0.0]]);
    assert!(out.runs[0].points.len() < JOINED, "it leaves at once");
}

/// The white dot is where the orbit is, unless the view does not show that. Only
/// while a jack moves the point is it joined to the reticle.
#[test]
fn the_picture_shows_the_point_and_its_orbit() {
    let place = |x: f32, y: f32| params(&[(Fractal::X, x), (Fractal::Y, y)]);
    let still = now(&place(0.0, 0.0), &[[0.0, 0.0], [0.5, 0.5]]);
    assert_eq!(still.runs.len(), 1);
    assert_eq!(still.path, [[0.5, 0.5]]);
    assert_eq!(still.named, Some([0.0, 0.0]));
    let moved = now(&place(-0.5, 0.0), &[[0.25, 0.0], [1.5, 0.0]]);
    assert_eq!(moved.runs[1].points, [[-0.5, 0.0], [0.25, 0.0]]);
    assert_eq!(moved.runs[2].look, StateLook::Held);
    assert!(moved.path.is_empty());
}

/// A new fractal starts just outside the set's edge: its orbit stays long
/// enough to move, and leaves, so all four outputs do something
/// (living-systems.md, Escape-Time Fractal).
#[test]
fn a_new_one_starts_at_the_edge() {
    let new = params(&[]);
    assert_eq!([new[Fractal::X], new[Fractal::Y]], [0.44, 0.1]);
    assert_eq!(side(&new, [new[Fractal::X], new[Fractal::Y]]), "Stays 28 of 64 steps");
}
