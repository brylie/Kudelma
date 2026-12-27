//! Where the patch map places each module, and the one curve of each axis
//! that carries the icons, the view rectangle, and the pointer
//! (canvas-accessibility.md, rules 27 and 43).
//!
//! Tiles that share a left edge stand in one column, and tiles that share a
//! top edge in one row. Each column and row first gets only the room its
//! icons need, counted in whole cells. The rest of the map's room goes to
//! the gaps, by their size on the canvas. So the empty parts of a patch
//! close up, and the order of the modules never changes.

use super::*;
use std::collections::BTreeMap;

/// Two edges closer than this on the canvas are one edge, in world units.
const SAME_EDGE: f32 = 8.0;

/// A gap counts for at most this many times the usual one.
const WIDEST_GAP: f32 = 1.6;

/// The most room a gap takes between two icons, in icons.
const WIDEST_ROOM: f32 = 2.0;

/// One axis of the map: points of the canvas and their places on the map,
/// in order. Between two of them the map is a straight line, and past the
/// ends it goes on at the axis's mean slope.
#[derive(Debug, Clone, PartialEq)]
struct Axis(Vec<(f32, f32)>);

impl Axis {
    /// The axis that carries `from..to` of the canvas to `at..until`.
    fn line((from, to): (f32, f32), (at, until): (f32, f32)) -> Self {
        Self(vec![(from, at), (to.max(from + 1.0), until)])
    }

    /// The map's place for `value` on the canvas.
    fn map(&self, value: f32) -> f32 {
        Self::follow(&self.0, value, |knot| knot)
    }

    /// The canvas's place for `value` on the map: [`Self::map`] backwards.
    /// Where many places of the canvas have one place on the map, their
    /// middle.
    fn world(&self, value: f32) -> f32 {
        let flat = |(_, at): &(f32, f32)| *at == value;
        if let Some(first) = self.0.iter().find(|knot| flat(knot)) {
            let last = self.0.iter().rev().find(|knot| flat(knot)).unwrap_or(first);
            return first.0.midpoint(last.0);
        }
        Self::follow(&self.0, value, |(world, at)| (at, world))
    }

    /// `value` carried along `knots`, each turned by `turn` into where it
    /// comes from and where it goes.
    fn follow(knots: &[(f32, f32)], value: f32, turn: impl Fn((f32, f32)) -> (f32, f32)) -> f32 {
        let (first, last) = (turn(knots[0]), turn(knots[knots.len() - 1]));
        let after = knots.partition_point(|&knot| turn(knot).0 <= value);
        let (a, b, from) = if after == 0 {
            (first, last, first)
        } else if after == knots.len() {
            (first, last, last)
        } else {
            let a = turn(knots[after - 1]);
            (a, turn(knots[after]), a)
        };
        from.1 + (value - from.0) * (b.1 - a.1) / (b.0 - a.0)
    }
}

/// The columns or the rows of a level, in order.
#[derive(Debug, Default)]
struct Lines {
    /// The least and the greatest middle of the tiles in each.
    spans: Vec<(f32, f32)>,
    /// The line of each tile, by the tile's place in the list.
    of: Vec<usize>,
}

impl Lines {
    /// The lines of tiles that lie at `sides` along one axis: the near edge
    /// and the length of each.
    fn new(sides: &[(f32, f32)]) -> Self {
        let middle = |tile: usize| sides[tile].0 + sides[tile].1 / 2.0;
        let mut order: Vec<usize> = (0..sides.len()).collect();
        order.sort_by(|&a, &b| sides[a].0.total_cmp(&sides[b].0));
        let mut groups: Vec<Vec<usize>> = Vec::new();
        for tile in order {
            match groups.last_mut() {
                Some(group) if sides[tile].0 - sides[group[0]].0 < SAME_EDGE => group.push(tile),
                _ => groups.push(vec![tile]),
            }
        }
        let span = |group: &[usize]| {
            group
                .iter()
                .fold((f32::INFINITY, f32::NEG_INFINITY), |(low, high), &tile| {
                    (low.min(middle(tile)), high.max(middle(tile)))
                })
        };
        // The curve goes one way only, so the middles of two lines may not
        // mix. Where they do, each tile of the two is a line of its own.
        let mut lines: Vec<((f32, f32), Vec<usize>)> = Vec::new();
        for group in groups {
            lines.push((span(&group), group));
        }
        loop {
            lines.sort_by(|a, b| a.0.0.total_cmp(&b.0.0).then(a.0.1.total_cmp(&b.0.1)));
            let one = |line: &((f32, f32), Vec<usize>)| line.0.0 == line.0.1;
            let mixed = lines
                .windows(2)
                .position(|pair| pair[0].0.1 >= pair[1].0.0 && !(one(&pair[0]) && one(&pair[1])));
            let Some(at) = mixed else { break };
            let two: Vec<_> = lines.drain(at..at + 2).collect();
            for tile in two.into_iter().flat_map(|(_, tiles)| tiles) {
                lines.push(((middle(tile), middle(tile)), vec![tile]));
            }
        }
        lines.dedup_by(|next, line| {
            let same = next.0 == line.0;
            if same {
                line.1.append(&mut next.1);
            }
            same
        });
        let mut of = vec![0; sides.len()];
        for (index, (_, tiles)) in lines.iter().enumerate() {
            for &tile in tiles {
                of[tile] = index;
            }
        }
        Self {
            spans: lines.into_iter().map(|(span, _)| span).collect(),
            of,
        }
    }

    /// How many cells each line stands from the first, where every pair in
    /// `apart` (the later line, then the earlier) stands a cell apart.
    fn cells(&self, apart: &BTreeSet<(usize, usize)>) -> Vec<usize> {
        let mut cells = vec![0; self.spans.len()];
        for line in 1..cells.len() {
            cells[line] = apart
                .range((line, 0)..(line + 1, 0))
                .map(|&(_, before)| cells[before] + 1)
                .fold(cells[line - 1], usize::max);
        }
        cells
    }

    /// The middle of each line on a map with `room` along this axis, for
    /// cells of `cell` that stand `step` apart: the room left over goes to
    /// the gaps by their size on the canvas, and what no gap takes to both
    /// ends.
    fn spread(&self, cells: &[usize], cell: f32, step: f32, room: f32) -> Vec<f32> {
        let gaps: Vec<f32> = self.spans.windows(2).map(|pair| pair[1].0 - pair[0].1).collect();
        let mut sorted = gaps.clone();
        sorted.sort_by(f32::total_cmp);
        let widest = sorted.get(sorted.len() / 2).map_or(0.0, |usual| usual * WIDEST_GAP);
        let whole: f32 = gaps.iter().map(|gap| gap.min(widest)).sum();
        let used = cells.last().map_or(0.0, |&last| last as f32 * step) + cell;
        let spare = (room - used).max(0.0);
        let mut places = vec![0.0];
        for (at, gap) in gaps.iter().enumerate() {
            let own = if whole > 0.0 {
                spare * gap.min(widest) / whole
            } else {
                0.0
            };
            let cells = (cells[at + 1] - cells[at]) as f32;
            places.push(places[at] + cells * step + own.min(WIDEST_ROOM * cell));
        }
        let free = room - places[places.len() - 1];
        places.iter().map(|place| place + free / 2.0).collect()
    }

    /// The curve through the lines at `places`, `half` past the outer ones
    /// at the ends of the patch, `from..to`.
    fn axis(&self, places: &[f32], half: f32, (from, to): (f32, f32)) -> Axis {
        let mut knots = vec![(from, places[0] - half)];
        for (&(low, high), &place) in self.spans.iter().zip(places) {
            knots.push((low, place));
            if high > low {
                knots.push((high, place));
            }
        }
        knots.push((to, places[places.len() - 1] + half));
        Axis(knots)
    }
}

/// How the map shows one level: its size, the size of its icons, and the
/// place of each module. Its places count from the map's own corner.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Bend {
    /// The size of the map.
    pub(super) size: Size,
    /// The side of every icon, or `None` where they would be too small to
    /// tell apart, so the map draws each tile's own shape.
    pub(super) side: Option<f32>,
    /// The left and right of the canvas on the map.
    x: Axis,
    /// The up and down of the canvas on the map.
    y: Axis,
    /// The middle of each module's icon.
    places: BTreeMap<u32, Point>,
}

impl Bend {
    /// The map of `tiles`, at the first of its three sizes at which
    /// its icons are easy to tell apart, or else at the widest. None is over
    /// a quarter of `canvas` (rule 28).
    pub(super) fn new(tiles: &[(u32, Rect)], canvas: Size) -> Self {
        let tokens = &DARK.canvas.map;
        let size =
            |width: f32, height: f32| Size::new(width.min(canvas.width * 0.25), height.min(canvas.height * 0.25));
        let usual = size(tokens.width, tokens.height);
        let wide = size(tokens.wide_width, tokens.wide_height);
        let widest = size(tokens.widest_width, tokens.wide_height);
        let Some(cells) = Cells::new(tiles, usual) else {
            return Self::plain(tiles, usual);
        };
        let bend = cells.bend(tiles, usual);
        if bend.side.is_some_and(|side| side >= tokens.icon_clear) {
            return bend;
        }
        let mut bend = bend;
        for size in [wide, widest] {
            if let Some(cells) = Cells::new(tiles, size) {
                bend = cells.bend(tiles, size);
            }
            if bend.side.is_some_and(|side| side >= tokens.icon_clear) {
                break;
            }
        }
        if bend.side.is_some() {
            bend
        } else {
            Self::plain(tiles, widest)
        }
    }

    /// The map that only makes the patch smaller, with no icons.
    pub(super) fn plain(tiles: &[(u32, Rect)], size: Size) -> Self {
        let world = tiles
            .iter()
            .map(|(_, tile)| *tile)
            .reduce(|a, b| a.union(b))
            .unwrap_or_else(|| Rect::new(Point::ORIGIN, size));
        let pad = DARK.canvas.map.pad;
        let scale = ((size.width - 2.0 * pad) / world.width.max(1.0))
            .min((size.height - 2.0 * pad) / world.height.max(1.0))
            .max(f32::EPSILON);
        let axis = |from: f32, length: f32, room: f32| {
            let length = length.max(1.0);
            let half = length * scale / 2.0;
            Axis::line((from, from + length), (room / 2.0 - half, room / 2.0 + half))
        };
        let mut bend = Self {
            size,
            side: None,
            x: axis(world.x, world.width, size.width),
            y: axis(world.y, world.height, size.height),
            places: BTreeMap::new(),
        };
        bend.places = tiles.iter().map(|(id, tile)| (*id, bend.map(tile.center()))).collect();
        bend
    }

    /// The map's place for `point` of the canvas.
    pub(super) fn map(&self, point: Point) -> Point {
        Point::new(self.x.map(point.x), self.y.map(point.y))
    }

    /// The canvas's place for `point` of the map.
    pub(super) fn world(&self, point: Point) -> Point {
        Point::new(self.x.world(point.x), self.y.world(point.y))
    }

    /// The middle of `module`'s icon. A module that the map does not know
    /// yet, such as one that was added a moment ago, has none.
    pub(super) fn place(&self, module: u32) -> Option<Point> {
        self.places.get(&module).copied()
    }
}

/// The cell of each tile on a map: whole numbers, so they are the same for
/// icons of every size.
struct Cells {
    /// The columns, and the cells before each.
    across: (Lines, Vec<usize>),
    /// The rows, and the cells above each.
    down: (Lines, Vec<usize>),
}

impl Cells {
    /// The cells of `tiles` on a map of `size`: two tiles beside each other
    /// stand apart across it, and two over each other down it. Two tiles in
    /// neither relation that would share a cell move apart on the axis where
    /// they are farther apart, as the map measures it. `None` for no tiles.
    fn new(tiles: &[(u32, Rect)], size: Size) -> Option<Self> {
        if tiles.is_empty() {
            return None;
        }
        let columns = Lines::new(&tiles.iter().map(|(_, t)| (t.x, t.width)).collect::<Vec<_>>());
        let rows = Lines::new(&tiles.iter().map(|(_, t)| (t.y, t.height)).collect::<Vec<_>>());
        let pair = |lines: &Lines, a: usize, b: usize| {
            let (a, b) = (lines.of[a], lines.of[b]);
            (a.max(b), a.min(b))
        };
        let (mut across, mut down) = (BTreeSet::new(), BTreeSet::new());
        for (a, (_, one)) in tiles.iter().enumerate() {
            for (b, (_, two)) in tiles.iter().enumerate().skip(a + 1) {
                let (column, row) = (pair(&columns, a, b), pair(&rows, a, b));
                let over = one.x < two.x + two.width && two.x < one.x + one.width;
                let beside = one.y < two.y + two.height && two.y < one.y + one.height;
                if column.0 != column.1 && (row.0 == row.1 || (beside && !over)) {
                    across.insert(column);
                } else if row.0 != row.1 && (column.0 == column.1 || over) {
                    down.insert(row);
                }
            }
        }
        loop {
            let (x, y) = (columns.cells(&across), rows.cells(&down));
            let mut taken: BTreeMap<(usize, usize), Vec<usize>> = BTreeMap::new();
            for tile in 0..tiles.len() {
                taken
                    .entry((x[columns.of[tile]], y[rows.of[tile]]))
                    .or_default()
                    .push(tile);
            }
            let before = (across.len(), down.len());
            for shared in taken.values().filter(|shared| shared.len() > 1) {
                for (at, &a) in shared.iter().enumerate() {
                    for &b in &shared[at + 1..] {
                        let (column, row) = (pair(&columns, a, b), pair(&rows, a, b));
                        let far = tiles[a].1.position() - tiles[b].1.position();
                        let wide = far.x.abs() / size.width >= far.y.abs() / size.height;
                        // Two tiles at one place stay there.
                        if column.0 != column.1 && (wide || row.0 == row.1) {
                            across.insert(column);
                        } else if row.0 != row.1 {
                            down.insert(row);
                        }
                    }
                }
            }
            if before == (across.len(), down.len()) {
                return Some(Self {
                    across: (columns, x),
                    down: (rows, y),
                });
            }
        }
    }

    /// The map of `tiles` in these cells on a map of `size`, with the
    /// largest icons that fit.
    fn bend(&self, tiles: &[(u32, Rect)], size: Size) -> Bend {
        let tokens = &DARK.canvas.map;
        let room = |length: f32| (length - 2.0 * tokens.pad).max(0.0);
        let largest = |cells: &[usize], length: f32| {
            let last = cells.last().copied().unwrap_or_default() as f32;
            (room(length) - last * tokens.icon_gap) / (last + 1.0)
        };
        let around = 2.0 * tokens.icon_pad;
        let cell = (tokens.icon + around)
            .min(largest(&self.across.1, size.width))
            .min(largest(&self.down.1, size.height));
        let step = cell + tokens.icon_gap;
        let ends = |near: fn(&Rect) -> f32, length: fn(&Rect) -> f32| {
            tiles
                .iter()
                .fold((f32::INFINITY, f32::NEG_INFINITY), |(low, high), (_, tile)| {
                    (low.min(near(tile)), high.max(near(tile) + length(tile)))
                })
        };
        let line = |(lines, cells): &(Lines, Vec<usize>), length: f32, ends: (f32, f32)| {
            let places: Vec<f32> = lines
                .spread(cells, cell, step, room(length))
                .iter()
                .map(|place| place + tokens.pad)
                .collect();
            let axis = lines.axis(&places, cell / 2.0 + tokens.icon_gap, ends);
            (places, axis)
        };
        let (columns, x) = line(&self.across, size.width, ends(|t| t.x, |t| t.width));
        let (rows, y) = line(&self.down, size.height, ends(|t| t.y, |t| t.height));
        let places = tiles.iter().enumerate().map(|(at, (id, _))| {
            let place = Point::new(columns[self.across.0.of[at]], rows[self.down.0.of[at]]);
            (*id, place)
        });
        Bend {
            size,
            side: (cell - around >= tokens.icon_least).then_some(cell - around),
            places: places.collect(),
            x,
            y,
        }
    }
}

/// The map's places as they were last worked out, kept until a module is
/// added, deleted, moved, or changes its size, or the canvas changes its
/// size (rule 32).
#[derive(Debug, Default)]
pub struct MapPlaces(std::cell::RefCell<Kept>);

/// What [`MapPlaces`] keeps.
#[derive(Debug, Default)]
struct Kept {
    /// The scene the places were last compared with.
    generation: u64,
    /// The canvas they were worked out for.
    canvas: Size,
    /// The tiles they were worked out from.
    tiles: Vec<(u32, Rect)>,
    /// The places.
    bend: Option<Arc<Bend>>,
    /// True while a drag moves or resizes tiles: the places wait for its
    /// end, so the map does not move under the player's eyes.
    held: bool,
}

impl MapPlaces {
    /// Holds the places while `held`: a drag of tiles is on its way.
    pub(super) fn hold(&self, held: bool) {
        self.0.borrow_mut().held = held;
    }

    /// The places of `scene`'s modules, for a canvas of `canvas`.
    pub(super) fn get(&self, scene: &Scene, canvas: Size) -> Arc<Bend> {
        let mut kept = self.0.borrow_mut();
        let kept = &mut *kept;
        if let Some(bend) = &kept.bend
            && kept.canvas == canvas
            && (kept.held || kept.generation == scene.generation())
        {
            return Arc::clone(bend);
        }
        let tiles: Vec<(u32, Rect)> = scene.modules().iter().map(|tile| (tile.id, tile.bounds())).collect();
        kept.generation = scene.generation();
        if let Some(bend) = &kept.bend
            && kept.canvas == canvas
            && kept.tiles == tiles
        {
            return Arc::clone(bend);
        }
        let bend = Arc::new(Bend::new(&tiles, canvas));
        kept.canvas = canvas;
        kept.tiles = tiles;
        kept.bend = Some(Arc::clone(&bend));
        bend
    }
}

#[cfg(test)]
mod tests;
