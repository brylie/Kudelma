//! One smooth arc from a square to another that clears all the others
//! (patch-library.md, Squares, names, and lines).

use loom_ui_core::{Point, Rect, Size};

/// The bends tried at each end, in quarters of a row, up and down.
const MOST_BEND: i32 = 10;
/// How many points of an arc are looked at.
const POINTS: usize = 64;
/// The least space between an arc and a square or name it passes.
const CLEAR: f32 = 5.0;

/// What an arc must keep clear of, and where it may go.
pub(crate) struct Field<'a> {
    /// Each tile's square and the name above it, as wide as the square.
    pub(crate) tiles: &'a [Rect],
    /// The picture's size. An arc stays inside it.
    pub(crate) size: Size,
    /// From the top of one square to the top of the next below it.
    pub(crate) row: f32,
    /// The space between two columns.
    pub(crate) gap: f32,
}

/// The bends to try, as steps at the start and at the end: the flattest
/// first, and an even arc before one that leans. Ties keep their order, so
/// the same patch always gives the same arcs.
pub(crate) fn bends() -> Vec<(f32, f32)> {
    let all = -MOST_BEND..=MOST_BEND;
    let mut bends: Vec<(i32, i32)> = all.clone().flat_map(|a| all.clone().map(move |b| (a, b))).collect();
    bends.sort_by_key(|&(a, b)| (a.abs() + b.abs() + (a - b).abs(), a.abs(), -a, -b));
    bends.into_iter().map(|(a, b)| (a as f32, b as f32)).collect()
}

impl Field<'_> {
    /// The two control points of the flattest arc from `start`, on the right
    /// edge of tile `ends.0`, to `end`, on the left edge of tile `ends.1`.
    /// `None` when every arc tried comes too near a tile.
    pub(crate) fn arc(
        &self,
        start: Point,
        end: Point,
        ends: (usize, usize),
        bends: &[(f32, f32)],
    ) -> Option<[Point; 2]> {
        let along = end.x - start.x;
        // How far each control point is from its end. Forwards, an arc leans
        // on its length, or turns in the gap at one end and runs along the
        // row at the other. Back, it turns round in the gap at both.
        let turn = 1.5 * self.gap;
        let reach = if along > 0.0 {
            let (long, wide) = (0.6 * along, 0.85 * along);
            vec![
                (0.5 * along, 0.5 * along),
                (0.35 * along, 0.35 * along),
                (0.7 * along, 0.7 * along),
                (long, turn),
                (turn, long),
                (wide, turn),
                (turn, wide),
                (turn, turn),
            ]
        } else {
            [1.0, 1.7, 2.7].map(|far| (far * turn, far * turn)).to_vec()
        };
        bends.iter().find_map(|&(a, b)| {
            reach.iter().find_map(|&(out, back)| {
                let first = Point::new(start.x + out, start.y + a * self.row / 4.0);
                let second = Point::new(end.x - back, end.y + b * self.row / 4.0);
                self.clears([start, first, second, end], ends)
                    .then_some([first, second])
            })
        })
    }

    /// True when the curve stays in the picture and off every tile.
    fn clears(&self, [p, a, b, q]: [Point; 4], ends: (usize, usize)) -> bool {
        (1..POINTS).all(|at| {
            let t = at as f32 / POINTS as f32;
            let u = 1.0 - t;
            let mix = |p: f32, a: f32, b: f32, q: f32| {
                u * u * u * p + 3.0 * u * u * t * a + 3.0 * u * t * t * b + t * t * t * q
            };
            let (x, y) = (mix(p.x, a.x, b.x, q.x), mix(p.y, a.y, b.y, q.y));
            let inside = x >= CLEAR && y >= CLEAR && x <= self.size.width - CLEAR && y <= self.size.height - CLEAR;
            inside
                && self.tiles.iter().enumerate().all(|(tile, rect)| {
                    // The arc touches the two it joins.
                    let room = if tile == ends.0 || tile == ends.1 { 0.0 } else { CLEAR };
                    x <= rect.x - room
                        || x >= rect.x + rect.width + room
                        || y <= rect.y - room
                        || y >= rect.y + rect.height + room
                })
        })
    }
}
