//! A cable is hit where it is drawn, and shows no corners.

use super::*;

/// The canvas's own half of the shader.
const SHADER: &str = include_str!("../../canvas.wgsl");

/// The shader draws as many segments as the hit test walks, and ends each
/// at the same place on the curve.
#[test]
fn the_shader_and_the_hit_test_use_the_same_segments() {
    let count = format!("const SEGMENTS: u32 = {CABLE_SEGMENTS}u;");
    assert!(SHADER.contains(&count), "the shader's count is not {CABLE_SEGMENTS}");
    // The body of `cable_place` in each language, on its own lines.
    let shader = "fn cable_place(i: u32) -> f32 {
    let s = f32(i) / f32(SEGMENTS);
    return s * s * (3.0 - 2.0 * s);
}";
    let hit_test = "fn cable_place(i: u32) -> f32 {
    let s = i as f32 / CABLE_SEGMENTS as f32;
    s * s * (3.0 - 2.0 * s)
}";
    assert!(SHADER.contains(shader), "change both `cable_place` together");
    assert!(
        include_str!("../cable.rs").contains(hit_test),
        "change both `cable_place` together"
    );
    assert!(SHADER.contains("let t = cable_place(i);"), "the strip uses it");
}

/// The segments run from one end to the other without going back, and are
/// shorter at both ends than in the middle.
#[test]
fn the_segments_are_shorter_toward_both_ends() {
    let places: Vec<f32> = (0..=CABLE_SEGMENTS).map(cable_place).collect();
    assert_eq!((places[0], places[places.len() - 1]), (0.0, 1.0));
    let steps: Vec<f32> = places.windows(2).map(|pair| pair[1] - pair[0]).collect();
    assert!(steps.iter().all(|step| *step > 0.0));
    let middle = steps[steps.len() / 2];
    assert!(steps[0] * 10.0 < middle && steps[steps.len() - 1] * 10.0 < middle);
}

/// The farthest a cable's segments lie from its curve, in world units.
fn farthest(curve: &[Point; 4]) -> f32 {
    let ends = |i| (cable_place(i), cable_place(i + 1));
    (0..CABLE_SEGMENTS)
        .flat_map(|i| [0.25, 0.5, 0.75].map(|part| (i, part)))
        .map(|(i, part)| {
            let (from, to) = ends(i);
            let on_curve = bezier(curve, from + (to - from) * part);
            distance_squared_to_segment(on_curve, bezier(curve, from), bezier(curve, to)).sqrt()
        })
        .fold(0.0, f32::max)
}

/// At the closest zoom on a screen with two pixels to a point, a cable
/// longer than any in the patch library stays within 2 px of its curve, in
/// both directions.
#[test]
fn a_long_cable_shows_no_corners_close_up() {
    let pixels = crate::MAX_ZOOM * 2.0;
    for to in [Point::new(6000.0, 4000.0), Point::new(-6000.0, 4000.0)] {
        let off = farthest(&cable_curve(Point::ORIGIN, to)) * pixels;
        assert!(off < 2.0, "{off} px off the curve to {to:?}");
    }
}

/// A point on the curve touches the cable between two segment ends too, and
/// a point well beside it does not.
#[test]
fn a_cable_is_touched_along_its_whole_curve() {
    let curve = cable_curve(Point::ORIGIN, Point::new(900.0, 500.0));
    for i in 0..=50 {
        let on = bezier(&curve, i as f32 / 50.0);
        assert!(touches(&curve, on, 0.25), "at {on:?}");
    }
    let middle = bezier(&curve, 0.5);
    assert!(!touches(&curve, Point::new(middle.x + 60.0, middle.y - 60.0), 25.0));
}
