//! The mid and side meter: its bars, its letters, and its place in a port
//! row (module-faces.md, The mid and side meter).

use super::*;
use crate::scene::ROW;
use kudelma_style::DARK;

/// The row the meter stands in, at the origin.
fn row() -> Rect {
    Rect::new(Point::ORIGIN, Size::new(DARK.faces.parts_meter.well[0], ROW))
}

/// The bars drawn for these readings, by their colour, mid first.
fn bars(mid: f32, side: Option<f32>) -> Vec<Rect> {
    let value = WidgetValue {
        position: mid,
        peak: mid,
        right: side.map(|side| (side, side)),
        ..WidgetValue::default()
    };
    let colour = kudelma_ui::paint::packed(DARK.slot_meter());
    shapes(row(), Some(&value), &DARK)
        .iter()
        .filter(|shape| shape.fill() == colour)
        .map(|shape| {
            let [x, y, width, height] = shape.rect();
            Rect::new(Point::new(x, y), Size::new(width, height))
        })
        .collect()
}

/// The mid bar stands over the side bar, each as long as its own level.
#[test]
fn each_part_moves_its_own_bar() {
    let bars = bars(0.8, Some(0.4));
    assert_eq!(bars.len(), 2);
    assert!(bars[0].y < bars[1].y, "mid over side");
    assert!((bars[0].width - 2.0 * bars[1].width).abs() < 0.01, "{bars:?}");
}

/// A sound with no side part leaves the side bar empty, and so does a
/// reading that has no second value: it never repeats the mid part.
#[test]
fn a_mono_sound_has_no_side_bar() {
    assert_eq!(bars(0.8, Some(0.0)).len(), 1);
    assert_eq!(bars(0.8, None).len(), 1);
    assert!(bars(0.0, None).is_empty());
}

/// Both letters stand inside the well, level with their bars and clear of
/// them, and clear of each other.
#[test]
fn the_letters_stand_before_their_bars() {
    let style = &DARK;
    let well = well(row(), style);
    let size = style.faces.parts_meter.letter;
    assert!(size >= 12.0, "the least size for text");
    for (index, name) in LETTERS.into_iter().enumerate() {
        let ((at, room), bar) = (letter(row(), index, style), bar(row(), index, style));
        let width = crate::scene::text_width(name, size);
        assert!(width <= room, "{name} is {width} wide in {room}");
        assert!(at.x - width * 0.5 >= well.x && at.x + width * 0.5 <= bar.x, "{name}");
        assert_eq!(at.y, bar.center_y(), "{name} is level with its bar");
        assert!(bar.x + bar.width <= well.x + well.width && bar.y > well.y);
        assert!(bar.y + bar.height < well.y + well.height);
    }
    assert!(well.height <= ROW);
}
