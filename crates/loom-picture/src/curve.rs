//! The curves of the lines: calm ones, as a cable makes, that clear every
//! square they pass (patch-library.md, Squares, names, and lines).

use loom_ui_core::{Point, Rect};

/// How many points of a plain curve are looked at.
const POINTS: usize = 64;
/// The least space between a line and a square or name it passes.
pub(crate) const CLEAR: f32 = 5.0;
/// About how far apart the points of an eased line are.
const STEP: f32 = 4.0;
/// How often an eased line is evened out.
const PASSES: usize = 2000;
/// How far past even a point moves in one pass, to get there sooner.
const HASTE: f32 = 1.7;
/// How much an eased line is pulled straight, against how much it resists
/// bending.
const PULL: f32 = 0.01;
/// The furthest an eased line may be from the taut one.
const EASE: f32 = 20.0;

/// A part of a line's way where it must stay between two heights.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Gate {
    /// Where it starts and ends.
    pub(crate) across: (f32, f32),
    /// The highest and the lowest the line may be there.
    pub(crate) between: (f32, f32),
}

/// The two control points of the plain curve from `start` to `end`: it
/// leaves and arrives level, and stays between their heights. `None` when
/// each one tried comes too near a tile other than the two it joins.
pub(crate) fn plain(start: Point, end: Point, tiles: &[Rect], ends: (usize, usize)) -> Option<[Point; 2]> {
    let along = end.x - start.x;
    // How much of the way each end stays near its own height: even first,
    // then turning earlier or later.
    const REACHES: [(f32, f32); 7] = [
        (0.5, 0.5),
        (0.4, 0.6),
        (0.6, 0.4),
        (0.25, 0.75),
        (0.75, 0.25),
        (0.1, 0.9),
        (0.9, 0.1),
    ];
    REACHES
        .iter()
        .map(|(out, back)| {
            [
                Point::new(start.x + out * along, start.y),
                Point::new(end.x - back * along, end.y),
            ]
        })
        .find(|&[a, b]| clears([start, a, b, end], tiles, ends))
}

/// True when the curve stays off every tile.
pub(crate) fn clears([p, a, b, q]: [Point; 4], tiles: &[Rect], ends: (usize, usize)) -> bool {
    (1..POINTS).all(|at| {
        let t = at as f32 / POINTS as f32;
        let u = 1.0 - t;
        let mix =
            |p: f32, a: f32, b: f32, q: f32| u * u * u * p + 3.0 * u * u * t * a + 3.0 * u * t * t * b + t * t * t * q;
        let (x, y) = (mix(p.x, a.x, b.x, q.x), mix(p.y, a.y, b.y, q.y));
        tiles.iter().enumerate().all(|(tile, rect)| {
            // The line touches the two it joins.
            let room = if tile == ends.0 || tile == ends.1 { 0.0 } else { CLEAR };
            x <= rect.x - room
                || x >= rect.x + rect.width + room
                || y <= rect.y - room
                || y >= rect.y + rect.height + room
        })
    })
}

/// For each column a line passes, the free place it goes through, from
/// `places`, which lists each column's free places from the top. `heights`
/// is how high the straight way between its ends is in each.
///
/// The way that climbs and falls least is chosen, and of two such ways the
/// one nearer to straight. Going column by column, only the best way so far
/// to each place is kept, as no other way to it can end up better.
pub(crate) fn channels(start: f32, end: f32, places: &[&[(f32, f32)]], heights: &[f32]) -> Vec<usize> {
    let apart = |a: (f32, f32), b: (f32, f32)| (a.0 - b.1).max(b.0 - a.1).max(0.0);
    let mut before = vec![((start, start), 0.0)];
    let mut came: Vec<Vec<usize>> = Vec::new();
    let best = |before: &[((f32, f32), f32)], to: (f32, f32)| {
        let costs = before.iter().map(|&(from, cost)| cost + apart(from, to));
        let first = (0, f32::INFINITY);
        costs
            .enumerate()
            .fold(first, |best, (at, cost)| if cost < best.1 { (at, cost) } else { best })
    };
    for (column, &height) in places.iter().zip(heights) {
        let found: Vec<(usize, f32)> = column.iter().map(|&place| best(&before, place)).collect();
        came.push(found.iter().map(|&(from, _)| from).collect());
        let off = |&place: &(f32, f32)| apart(place, (height, height)) / 10.0;
        before = column
            .iter()
            .zip(&found)
            .map(|(place, &(_, cost))| (*place, cost + off(place)))
            .collect();
    }
    let mut at = best(&before, (end, end)).0;
    let mut way: Vec<usize> = came
        .iter()
        .rev()
        .map(|from| {
            let here = at;
            at = from[at];
            here
        })
        .collect();
    way.reverse();
    way
}

/// The gentlest line from `start` to `end` through every one of `gates`, as
/// curves from point to point: two control points and the end of each. It
/// leaves and arrives level and has no corner.
///
/// First comes the taut line, a string pulled tight through the gates. It
/// goes round each thing by as little as it can, with corners. The line is
/// then the one near it that bends least, as a thin strip of wood held
/// between pegs. It is found by moving one point at a time to where the line
/// bends least there, many times over.
pub(crate) fn eased(start: Point, end: Point, gates: &[Gate]) -> Vec<[Point; 3]> {
    let along = end.x - start.x;
    let count = ((along / STEP).round() as usize).max(4);
    let step = along / count as f32;
    let x = |at: usize| start.x + at as f32 * step;
    let between: Vec<(f32, f32)> = (0..=count)
        .map(|at| {
            let here = gates.iter().filter(|gate| {
                // A little more, as the line is bound only at its points.
                x(at) > gate.across.0 - 0.75 * step && x(at) < gate.across.1 + 0.75 * step
            });
            here.fold((f32::NEG_INFINITY, f32::INFINITY), |(top, bottom), gate| {
                (top.max(gate.between.0), bottom.min(gate.between.1))
            })
        })
        .collect();
    let mut y: Vec<f32> = (0..=count)
        .map(|at| start.y + (end.y - start.y) * at as f32 / count as f32)
        .collect();
    let mut settle = |between: &[(f32, f32)], even: &dyn Fn(&[f32], usize) -> f32| {
        for _ in 0..PASSES {
            for (at, &(top, bottom)) in between.iter().enumerate().take(count).skip(1) {
                let next = y[at] + HASTE * (even(&y, at) - y[at]);
                y[at] = next.max(top).min(bottom);
            }
        }
        y.clone()
    };
    let taut = settle(&between, &|y, at| (y[at - 1] + y[at + 1]) / 2.0);
    // Nor does it swing past the highest and lowest place of the string.
    let highest = taut.iter().copied().fold(f32::INFINITY, f32::min);
    let lowest = taut.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let near: Vec<(f32, f32)> = between
        .iter()
        .zip(&taut)
        .map(|((top, bottom), y)| (top.max(y - EASE).max(highest), bottom.min(y + EASE).min(lowest)))
        .collect();
    let y = settle(&near, &|y, at| {
        // Past an end the line would go on level.
        let far = y[at.saturating_sub(2)] + y[(at + 2).min(count)];
        ((4.0 + PULL) * (y[at - 1] + y[at + 1]) - far) / (6.0 + 2.0 * PULL)
    });
    let slope = |at: usize| match at {
        0 => 0.0,
        at if at == count => 0.0,
        at => (y[at + 1] - y[at - 1]) / 2.0,
    };
    (0..count)
        .map(|at| {
            let to = if at + 1 == count {
                end
            } else {
                Point::new(x(at + 1), y[at + 1])
            };
            [
                Point::new(x(at) + step / 3.0, y[at] + slope(at) / 3.0),
                Point::new(to.x - step / 3.0, to.y - slope(at + 1) / 3.0),
                to,
            ]
        })
        .collect()
}
