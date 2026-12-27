//! Tests for the circle face on the canvas: where its dot stands, and how its
//! circle follows the level.

use super::*;
use crate::face::{Archetype, FaceView};

/// A circle face of 11 by 7 units.
fn layout() -> FaceLayout {
    let view = FaceView {
        bars_below: 0,
        archetype: Archetype::Circle,
        width: 11,
        height: 7,
        handles: Vec::new(),
        readout_rows: 0,
        readout_widths: Vec::new(),
        legend: Vec::new(),
        measured: false,
        name: String::new(),
    };
    let grid = DARK.canvas.tile.grid;
    let size = Size::new(11.0 * grid, 7.0 * grid);
    FaceLayout::new(Rect::new(Point::new(0.0, 0.0), size), &view)
}

/// A circle at `level` whose dot is `turn` of the way round.
fn at(level: f32, turn: f32) -> CircleLive {
    CircleLive { level, turn }
}

/// The dot goes from the right to the top, as the first output gives way to
/// the second one, and its distance from the middle is the level.
#[test]
fn the_dot_goes_round_from_the_right_to_the_top() {
    let layout = layout();
    let (centre, radius) = largest(&layout);
    let near = |point: Point, x: f32, y: f32| (point.x - x).abs() < 1e-3 && (point.y - y).abs() < 1e-3;
    assert!(near(dot(&layout, &at(1.0, 0.0)), centre.x + radius, centre.y));
    assert!(near(dot(&layout, &at(1.0, 0.25)), centre.x, centre.y - radius));
    assert!(near(dot(&layout, &at(0.5, 0.5)), centre.x - 0.5 * radius, centre.y));
    assert!(near(dot(&layout, &at(9.0, 0.75)), centre.x, centre.y + radius));
}

/// The circle is as wide as the level, silence has nothing, and a level over
/// 1 stays on the largest circle.
#[test]
fn the_circle_is_as_wide_as_the_level() {
    let layout = layout();
    let (_, radius) = largest(&layout);
    let width = |level| marks(&layout, &at(level, 0.1), &DARK)[0].rect()[2];
    assert!((width(0.5) - radius).abs() < 1e-3);
    assert_eq!(width(3.0), 2.0 * radius);
    assert!(marks(&layout, &at(0.0, 0.1), &DARK).is_empty());
}

/// The dashes end on the axes, on every side of the circle, and never pass
/// the number the frame's budget counts.
#[test]
fn the_dashes_reach_the_axes_and_stop() {
    let layout = layout();
    let (centre, radius) = largest(&layout);
    for turn in [0.0, 0.1, 0.35, 0.6, 0.85] {
        let live = at(1.0, turn);
        let shapes = marks(&layout, &live, &DARK);
        assert!(shapes.len() <= 2 + 2 * MOST_DASHES as usize, "{}", shapes.len());
        for dash in &shapes[1..shapes.len() - 1] {
            let [x, y, width, height] = dash.rect();
            let (dx, dy) = (x + width * 0.5 - centre.x, y + height * 0.5 - centre.y);
            assert!(dx.hypot(dy) <= radius + 1.0, "a dash outside the circle at {turn}");
        }
    }
}

/// The names stand outside the largest circle and inside the face.
#[test]
fn the_names_stand_clear_of_the_circle() {
    let layout = layout();
    let (centre, radius) = largest(&layout);
    let labels = labels(&layout, ["0°", "90°", "Envelope"]);
    assert!(labels[0].1.x > centre.x + radius);
    assert!(labels[1].1.y < centre.y - radius);
    let (size, corner) = size_words(&layout, ["0°", "90°", "Envelope"], None);
    let words = labels.into_iter().map(|(name, at, _)| (name.to_string(), at));
    for (name, at) in words.chain([(size, corner)]) {
        assert!(
            at.x >= layout.area.x && at.x <= layout.area.x + layout.area.width,
            "{name}"
        );
        let half = crate::tile_text::LABEL_SIZE * 0.5;
        assert!(at.y - half >= layout.area.y, "{name}");
        assert!(at.y + half <= layout.area.y + layout.area.height, "{name}");
    }
}

/// The corner says the circle's size as a number, which moves with it, and
/// the widest one stays clear of the largest circle.
#[test]
fn the_corner_says_the_circles_size() {
    let layout = layout();
    let names = ["0°", "90°", "Envelope"];
    let words = |live: Option<&CircleLive>| size_words(&layout, names, live).0;
    assert_eq!(words(Some(&at(0.884, 0.3))), "Envelope 0.88");
    assert_eq!(words(None), "Envelope 0.00");
    let (widest, place) = size_words(&layout, names, Some(&at(1.0, 0.0)));
    let size = crate::tile_text::LABEL_SIZE;
    let (centre, radius) = largest(&layout);
    // The words' top right corner is the point nearest the circle.
    let right = place.x + crate::scene::text_width(&widest, size);
    let top = place.y - size * 0.5;
    let away = (right - centre.x).hypot(top - centre.y);
    assert!(
        right < centre.x && away > radius,
        "{away} from the middle, {radius} wide"
    );
}
