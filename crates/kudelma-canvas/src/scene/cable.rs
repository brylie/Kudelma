//! The curve of a cable, and the straight segments it is drawn and hit as.
//! The shader (`canvas.wgsl`) computes the same curve and the same segments.

use kudelma_ui_core::Point;

/// Segments per cable. Must match `SEGMENTS` in `canvas.wgsl`.
///
/// Fewer show as corners on a long cable seen close up.
pub(crate) const CABLE_SEGMENTS: u32 = 128;

/// Where on the curve segment `i` of a cable ends, from 0 to 1. The
/// segments are shorter toward both ends, because that is where a cable
/// bends. Must match `cable_place` in `canvas.wgsl`.
fn cable_place(i: u32) -> f32 {
    let s = i as f32 / CABLE_SEGMENTS as f32;
    s * s * (3.0 - 2.0 * s)
}

/// Control points of a cable's cubic Bezier curve.
///
/// Must match `vs_cable` in `canvas.wgsl`, so a cable is hit where it is
/// drawn. Horizontal tangents at both ends; cables that run backwards (right
/// to left, usually feedback) loop out and sag below the modules.
pub(crate) fn cable_curve(from: Point, to: Point) -> [Point; 4] {
    let span = (to.x - from.x).abs();
    let (reach, sag) = if to.x < from.x {
        (40.0 + span * 0.15, 30.0 + (span * 0.2).min(120.0))
    } else {
        ((span * 0.5).max(30.0), 0.0)
    };
    [
        from,
        Point::new(from.x + reach, from.y + sag),
        Point::new(to.x - reach, to.y + sag),
        to,
    ]
}

/// The point at `t`, from 0 to 1, on the curve `c`.
pub(super) fn bezier(c: &[Point; 4], t: f32) -> Point {
    let u = 1.0 - t;
    let (a, b, cc, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
    Point::new(
        a * c[0].x + b * c[1].x + cc * c[2].x + d * c[3].x,
        a * c[0].y + b * c[1].y + cc * c[2].y + d * c[3].y,
    )
}

/// Points along the cable from `from` to `to`, at the ends of the segments
/// it is drawn as.
pub(crate) fn cable_points(from: Point, to: Point) -> impl Iterator<Item = Point> {
    let curve = cable_curve(from, to);
    (0..=CABLE_SEGMENTS).map(move |i| bezier(&curve, cable_place(i)))
}

/// The square of the distance from `p` to the segment from `a` to `b`.
fn distance_squared_to_segment(p: Point, a: Point, b: Point) -> f32 {
    let ab = b - a;
    let ap = p - a;
    let length2 = ab.x * ab.x + ab.y * ab.y;
    let t = if length2 > 0.0 {
        ((ap.x * ab.x + ap.y * ab.y) / length2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let closest = Point::new(a.x + ab.x * t, a.y + ab.y * t);
    let d = p - closest;
    d.x * d.x + d.y * d.y
}

/// Whether `point` is within a distance, whose square is `reach2`, of a
/// segment of the cable along `curve`.
pub(super) fn touches(curve: &[Point; 4], point: Point, reach2: f32) -> bool {
    let mut previous = curve[0];
    (1..=CABLE_SEGMENTS).any(|i| {
        let next = bezier(curve, cable_place(i));
        let hit = distance_squared_to_segment(point, previous, next) <= reach2;
        previous = next;
        hit
    })
}

#[cfg(test)]
mod tests;
