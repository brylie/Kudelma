//! The copies strip's axis and marks.

use super::*;

/// A strip as wide and as high as the Oscillator's.
fn layout() -> FaceLayout {
    let area = Rect::new(Point::new(0.0, 0.0), Size::new(212.0, 40.0));
    let mut layout = FaceLayout::curve(area, 0);
    layout.plot = plot(area);
    layout
}

/// The axis is the same to both sides, ends at 120 cents, and gives a small
/// detune room.
#[test]
fn the_axis_is_bent_and_even_sided() {
    assert_eq!(place(0.0), 0.5);
    assert_eq!(place(120.0), 1.0);
    assert_eq!(place(-120.0), 0.0);
    assert_eq!(place(500.0), 1.0, "past the end stays at the end");
    for cents in [1.0, 14.0, 80.0] {
        assert!((place(cents) + place(-cents) - 1.0).abs() < 1e-6, "{cents}");
    }
    // 14 cents stands a third of the way out: 32 px of 90.
    assert!((0.3..0.36).contains(&(2.0 * place(14.0) - 1.0)));
}

/// A mark is as high as its copy's level, never too low to see, and a copy
/// that is not heard has none.
#[test]
fn a_mark_is_as_high_as_its_level() {
    let mut live = CopiesLive::default();
    for (mark, level) in live.marks.iter_mut().zip([1.0, 0.5, 0.01, 0.0]) {
        mark.level = level;
    }
    let look = &DARK.faces.copies;
    let heights: Vec<f32> = marks(&layout(), &live, &DARK)
        .iter()
        .map(|shape| shape.rect()[3])
        .collect();
    assert_eq!(heights, [look.mark, look.mark * 0.5, look.least]);
}

/// The numbers stand under the line at the pitch, inside the strip, apart.
#[test]
fn the_numbers_stand_under_the_axis() {
    let layout = layout();
    let (numbers, left) = numbers(&layout);
    assert_eq!(numbers.clone().map(|(words, _)| words), ["0", "10", "100"]);
    let foot = layout.plot.y + layout.plot.height;
    for (_, at) in &numbers {
        assert!(at.y > foot && at.y < 40.0);
    }
    assert!(numbers[0].1.x + 12.0 < numbers[1].1.x);
    assert!(left.x < numbers[0].1.x);
}
