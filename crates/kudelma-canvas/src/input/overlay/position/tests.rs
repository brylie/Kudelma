//! Tests for a curve's live position: where its line and ring fall, and
//! where the line meets the curve at a jump.

use super::*;
use kudelma_style::DARK;

/// A rise to the middle, a jump down, and a flat end.
fn data() -> CurveData {
    CurveData {
        points: vec![[0.0, 0.0], [0.5, 1.0], [0.5, 0.2], [1.0, 0.2]],
        bends: vec![0.0; 4],
        line: vec![[0.0, 0.0], [0.5, 1.0], [0.5, 0.2], [1.0, 0.2]],
        ..CurveData::default()
    }
}

/// At `x`, on a curve that plays as drawn.
fn at_x(x: f32) -> CurveNow {
    CurveNow { x, played: None }
}

/// At `x`, with `amount` of the curve mixed into the straight line, and
/// turned half round below 0.
fn part(x: f32, amount: f32) -> CurveNow {
    let plays: PlaysCurve = |drawn, x, amount| {
        let curve = if amount < 0.0 { 1.0 - drawn(1.0 - x) } else { drawn(x) };
        x + (curve - x) * amount.abs()
    };
    let played = Some(PlayedNow { amount, plays });
    CurveNow { x, played }
}

/// Away from an amount of 1 the curve that plays is dashed in the curve's
/// colour, with the ring on it, and the upright line stays. At 1 there is
/// one line, as drawn.
#[test]
fn the_curve_that_plays_is_dashed_with_the_ring_on_it() {
    let rect = Rect::new(Point::new(0.0, 0.0), Size::new(200.0, 120.0));
    let layout = CurveLayout::new(rect, &DARK);
    let colour = DARK.surfaces.text;
    let on = shapes(&data(), &layout, at_x(0.25), colour, &DARK);
    assert_eq!(shapes(&data(), &layout, part(0.25, 1.0), colour, &DARK).len(), on.len());
    for amount in [-1.0, 0.0, 0.5] {
        let now = part(0.25, amount);
        let off = shapes(&data(), &layout, now, colour, &DARK);
        assert!(off.len() > on.len() + 5, "{amount}: the dashes");
        let [.., line, ring] = off.as_slice() else {
            panic!("the line and the ring");
        };
        assert_eq!(on[0].rect(), line.rect(), "the line stays");
        let y = now.played.unwrap().height(&data(), 0.25);
        let (ring, at) = (rect_of(ring).center(), layout.to_world([0.25, y]));
        assert!((ring.x - at.x).abs() < 1e-3 && (ring.y - at.y).abs() < 1e-3);
    }
}

/// The line that plays bends where the drawn one does, or half round from
/// there below 0, keeps a jump upright, and at 0 is straight.
#[test]
fn the_line_that_plays_follows_the_drawn_one() {
    let data = CurveData {
        line: vec![[0.0, 0.0], [0.3, 0.8], [0.3, 0.2], [1.0, 1.0]],
        ..CurveData::default()
    };
    let line = |amount| part(0.0, amount).played.unwrap().line(&data);
    let near = |line: &[[f32; 2]], at: [f32; 2]| {
        line.iter()
            .any(|p| (p[0] - at[0]).abs() < 1e-3 && (p[1] - at[1]).abs() < 1e-2)
    };
    let half = line(0.5);
    assert!(near(&half, [0.3, 0.55]) && near(&half, [0.3, 0.25]), "{half:?}");
    let turned = line(-1.0);
    assert!(near(&turned, [0.7, 0.2]) && near(&turned, [0.7, 0.8]), "{turned:?}");
    assert!(line(0.0).iter().all(|[x, y]| (x - y).abs() < 1e-5));
    assert!(half.windows(2).all(|pair| pair[0][0] < pair[1][0]));
}

/// A shape's box, as uploaded.
fn rect_of(shape: &Shape) -> Rect {
    let [x, y, width, height] = shape.rect();
    Rect::new(Point::new(x, y), Size::new(width, height))
}

/// The line meets the curve along each piece, and after a jump at the
/// jump's own x, as the module reads it.
#[test]
fn the_height_follows_the_line() {
    let data = data();
    assert_eq!(data.height_at(0.25), Some(0.5));
    assert_eq!(data.height_at(0.5), Some(0.2), "after the jump");
    assert_eq!(data.height_at(0.75), Some(0.2));
    assert_eq!(data.height_at(2.0), Some(0.2), "kept inside the curve");
}

/// The live position draws an upright line through the whole area at its
/// x, and a ring centred where it meets the curve, both in `faces.now`.
#[test]
fn a_position_draws_a_line_and_a_ring() {
    let rect = Rect::new(Point::new(0.0, 0.0), Size::new(200.0, 120.0));
    let layout = CurveLayout::new(rect, &DARK);
    let shapes = shapes(&data(), &layout, at_x(0.25), DARK.surfaces.text, &DARK);
    assert_eq!(shapes.len(), 2, "the line and the ring");
    let (line, ring) = (rect_of(&shapes[0]), rect_of(&shapes[1]));
    let area = layout.area();
    let at = layout.to_world([0.25, 0.5]);
    assert!((line.center().x - at.x).abs() < 1e-3);
    assert!((line.y - area.y).abs() < 1e-3 && (line.height - area.height).abs() < 1e-3);
    assert!((ring.center().x - at.x).abs() < 1e-3 && (ring.center().y - at.y).abs() < 1e-3);
    assert_eq!(ring.width, DARK.canvas.controls.curve_now_dot);
    let now = Shape::new(rect, 0.0, DARK.faces.now, Color::TRANSPARENT, 0.0);
    assert_eq!(shapes[0].fill(), now.fill(), "the line is in the colour of now");
}

/// A new position moves the playing generation, which wakes the window at
/// every motion setting, and the same position again moves nothing.
#[test]
fn a_new_position_wakes_the_window_once() {
    let mut values = crate::PanelValues::new();
    let before = values.playing_generation();
    values.set_curve_position(1, 0, Some(at_x(0.25)));
    let moved = values.playing_generation();
    assert_ne!(moved, before);
    values.set_curve_position(1, 0, Some(at_x(0.25)));
    assert_eq!(values.playing_generation(), moved);
    values.set_curve_position(1, 0, None);
    assert_ne!(values.playing_generation(), moved);
    assert_eq!(values.curve_positions().count(), 0);
}

/// A snap grid of 4 steps draws 3 upright lines and 3 level ones, inside
/// the curve's area, at its quarters; a bar's grid of 3 beats across and 4
/// steps up draws 11 upright lines and 3 level ones.
#[test]
fn a_snap_grid_draws_its_inner_lines() {
    let rect = Rect::new(Point::new(0.0, 0.0), Size::new(200.0, 120.0));
    let layout = CurveLayout::new(rect, &DARK);
    let area = layout.area();
    assert_eq!(snap_lines(&layout, [12, 4], &DARK).len(), 11 + 3);
    let lines = snap_lines(&layout, [4, 4], &DARK);
    assert_eq!(lines.len(), 6);
    let first = rect_of(&lines[0]);
    let quarter = layout.to_world([0.25, 0.0]).x;
    assert!((first.center_x() - quarter).abs() < 1e-3, "{first:?}");
    assert_eq!(first.height, area.height);
    let level = rect_of(&lines[3]);
    assert_eq!(level.width, area.width);
    assert!(lines.iter().map(rect_of).all(|line| area.contains(line.center())));
}
