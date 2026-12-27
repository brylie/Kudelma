//! Tests of the patch map's places and its curve.

use super::*;

/// A canvas large enough for both sizes of the map.
const CANVAS: Size = Size::new(1280.0, 960.0);

/// Tiles of `width` by `height` at `places`, with IDs from 1.
fn tiles(places: &[(f32, f32)], width: f32, height: f32) -> Vec<(u32, Rect)> {
    let rect = |&(x, y): &(f32, f32)| Rect::new(Point::new(x, y), Size::new(width, height));
    (1..).zip(places.iter().map(rect)).collect()
}

/// Tiles placed freely, in no rows, that do not overlap. The same each time.
fn free(count: usize) -> Vec<(u32, Rect)> {
    let mut seed = 7_u32;
    let mut next = |most: f32| {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 16) as f32 / 65_536.0 * most
    };
    let mut placed: Vec<(u32, Rect)> = Vec::new();
    while placed.len() < count {
        let at = Point::new(next(4000.0), next(3000.0));
        let tile = Rect::new(at, Size::new(120.0 + next(200.0), 80.0 + next(240.0)));
        if placed.iter().all(|(_, other)| !other.intersects(tile)) {
            placed.push((placed.len() as u32 + 1, tile));
        }
    }
    placed
}

/// Checks that the icons stay apart and inside the map, and that no two
/// modules that stand clear of each other change their order.
fn check(tiles: &[(u32, Rect)], bend: &Bend) {
    let side = bend.side.expect("icons");
    let half = side / 2.0 - 1e-2;
    for (at, (id, tile)) in tiles.iter().enumerate() {
        let place = bend.place(*id).unwrap();
        assert!(
            place.x >= half && place.x <= bend.size.width - half,
            "{id} at {place:?}"
        );
        assert!(
            place.y >= half && place.y <= bend.size.height - half,
            "{id} at {place:?}"
        );
        for (other, next) in &tiles[at + 1..] {
            let far = bend.place(*other).unwrap() - place;
            assert!(far.x.abs().max(far.y.abs()) >= side, "{id} and {other} touch: {far:?}");
            let turned = |a: f32, a_long: f32, b: f32, b_long: f32, far: f32| {
                (a + a_long <= b && far < 0.0) || (b + b_long <= a && far > 0.0)
            };
            assert!(!turned(tile.x, tile.width, next.x, next.width, far.x), "{id}, {other}");
            assert!(
                !turned(tile.y, tile.height, next.y, next.height, far.y),
                "{id}, {other}"
            );
        }
    }
}

/// Modules in rows and modules placed freely keep their order, and their
/// icons stay apart (rules 27 and 28).
#[test]
fn the_order_stays_and_no_icons_touch() {
    for count in [2, 9, 30, 60] {
        let tiles = free(count);
        check(&tiles, &Bend::new(&tiles, CANVAS));
    }
    let places: Vec<(f32, f32)> = (0..97)
        .map(|i| ((i % 14) as f32 * 260.0, (i / 14) as f32 * 420.0))
        .collect();
    let tiles = tiles(&places, 160.0, 300.0);
    check(&tiles, &Bend::new(&tiles, CANVAS));
}

/// Tiles with one left edge stand in one column, though their widths
/// differ, and tiles with one top edge in one row (rule 27).
#[test]
fn columns_and_rows_are_straight() {
    let mut tiles = tiles(&[(0.0, 0.0), (0.0, 400.0), (700.0, 0.0)], 160.0, 200.0);
    tiles[1].1.width = 240.0;
    tiles[2].1.height = 320.0;
    let bend = Bend::new(&tiles, CANVAS);
    let place = |id| bend.place(id).unwrap();
    assert_eq!(place(1).x, place(2).x);
    assert_eq!(place(1).y, place(3).y);
}

/// Empty space closes up: a module far from the rest leaves the icons at
/// their full size (rule 27).
#[test]
fn a_far_module_does_not_shrink_the_icons() {
    let tiles = tiles(
        &[(0.0, 0.0), (200.0, 0.0), (400.0, 0.0), (9000.0, 6000.0)],
        160.0,
        200.0,
    );
    let bend = Bend::new(&tiles, CANVAS);
    assert_eq!(bend.side, Some(DARK.canvas.map.icon));
    assert_eq!(bend.size.width, DARK.canvas.map.width);
}

/// The curve carries a module's middle to its icon, goes one way only, and
/// comes back to the same place (rule 43).
#[test]
fn the_curve_goes_both_ways() {
    let tiles = free(30);
    let bend = Bend::new(&tiles, CANVAS);
    for (id, tile) in &tiles {
        let (place, curve) = (bend.place(*id).unwrap(), bend.map(tile.center()));
        assert!(place.distance(curve) < 1e-2, "{id}: {place:?} and {curve:?}");
    }
    let mut last = Point::new(f32::NEG_INFINITY, f32::NEG_INFINITY);
    for step in -20..120 {
        let at = Point::new(step as f32 * 45.0, step as f32 * 35.0);
        let on_map = bend.map(at);
        assert!(on_map.x >= last.x && on_map.y >= last.y, "{at:?}");
        last = on_map;
        let again = bend.map(bend.world(on_map));
        assert!(again.distance(on_map) < 1e-2, "{at:?}: {on_map:?} and {again:?}");
    }
}

/// A patch with far more modules than the map has room for shows its tiles
/// with no icons, in their own proportions (rule 28).
#[test]
fn a_patch_too_large_for_icons_shows_its_tiles() {
    let places: Vec<(f32, f32)> = (0..1600)
        .map(|i| ((i % 40) as f32 * 200.0, (i / 40) as f32 * 200.0))
        .collect();
    let bend = Bend::new(&tiles(&places, 160.0, 160.0), CANVAS);
    assert_eq!(bend.side, None);
    let (a, b) = (bend.map(Point::ORIGIN), bend.map(Point::new(1000.0, 1000.0)));
    assert!((b.x - a.x - (b.y - a.y)).abs() < 1e-2, "one scale: {a:?} {b:?}");
}

/// Tiles with one edge stay in one line also where another line's tiles
/// stand between their middles, and the order still holds (rule 27).
#[test]
fn a_wide_tile_does_not_break_its_column() {
    let at = |x, y, width, height| Rect::new(Point::new(x, y), Size::new(width, height));
    let tiles = [
        (1, at(0.0, 0.0, 160.0, 200.0)),
        (2, at(0.0, 400.0, 1000.0, 200.0)),
        (3, at(200.0, 0.0, 160.0, 200.0)),
    ];
    // The same patch on its side checks the rows.
    let turned = tiles.map(|(id, tile)| (id, at(tile.y, tile.x, tile.height, tile.width)));
    let (across, down) = (Bend::new(&tiles, CANVAS), Bend::new(&turned, CANVAS));
    check(&tiles, &across);
    check(&turned, &down);
    let place = |bend: &Bend, id| bend.place(id).unwrap();
    assert_eq!(place(&across, 1).x, place(&across, 2).x);
    assert!(place(&across, 3).x > place(&across, 1).x);
    assert_eq!(place(&down, 1).y, place(&down, 2).y);
    assert!(place(&down, 3).y > place(&down, 1).y);
    let mut last = f32::NEG_INFINITY;
    for step in 0..100 {
        let next = across.map(Point::new(step as f32 * 10.0, 0.0)).x;
        assert!(next >= last, "the curve goes one way");
        last = next;
    }
}
