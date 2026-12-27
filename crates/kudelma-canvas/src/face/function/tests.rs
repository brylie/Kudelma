//! Tests for the function curve on the canvas: its axes, its curve, and its
//! dot.

use super::*;
use crate::face::{Archetype, FaceView};
use kudelma_ui::paint::packed;

/// A function face's layout at its tile's own size, 240 by 140 px.
fn layout() -> FaceLayout {
    let view = FaceView {
        archetype: Archetype::Function,
        width: 12,
        height: 7,
        handles: Vec::new(),
        readout_rows: 1,
        readout_widths: Vec::new(),
        legend: Vec::new(),
        measured: false,
        bars_below: 0,
        name: String::new(),
    };
    FaceLayout::new(Rect::new(Point::new(0.0, 0.0), Size::new(240.0, 140.0)), &view)
}

/// The axes from -1 to 1 both ways.
fn picture() -> FunctionPicture {
    FunctionPicture {
        signal: SignalRole::Modulation,
        across: ["\u{2212}1".to_string(), "A 1".to_string()],
        up: ["\u{2212}1".to_string(), "Out 1".to_string()],
        zero: [Some(0.5), Some(0.5)],
    }
}

/// A line from the low corner to the high one, with the dot half way.
fn live() -> FunctionLive {
    FunctionLive {
        curve: vec![vec![[0.0, 0.0], [1.0, 1.0]]],
        dot: Some([0.5, 0.5]),
        ..FunctionLive::default()
    }
}

/// How many of `shapes` are in the white of what is live.
fn white(shapes: &[Shape]) -> usize {
    let now = packed(DARK.faces.now);
    shapes.iter().filter(|shape| shape.fill() == now).count()
}

/// The thin lines stand at 0 on each axis that has 0 inside it, and none on
/// one that has not. The Reduced step has neither.
#[test]
fn a_zero_line_stands_on_each_axis_with_a_zero_inside() {
    let layout = layout();
    let lines = |picture: &FunctionPicture, full: bool| {
        let mut shapes = Vec::new();
        build(&layout, picture, full, &DARK, &mut shapes);
        shapes
    };
    let both = lines(&picture(), true);
    assert_eq!(both.len(), 2);
    let [x, _, width, height] = both[0].rect();
    assert!((x + width * 0.5 - layout.at(0.5, 0.0).x).abs() < 1e-3);
    assert_eq!(height, layout.plot.height);
    let upright = FunctionPicture {
        zero: [Some(0.5), None],
        ..picture()
    };
    assert_eq!(lines(&upright, true).len(), 1);
    assert!(lines(&picture(), false).is_empty());
}

/// The dot is white, as wide as its token, and at its place, with dashes
/// from it down to the axis across. The Reduced step has the curve alone.
#[test]
fn the_dot_stands_on_dashes_from_the_axis_across() {
    let layout = layout();
    let shapes = marks(&layout, &picture(), &live(), true, &DARK);
    let [x, y, width, height] = shapes.last().expect("the dot").rect();
    let at = layout.at(0.5, 0.5);
    assert_eq!(width, DARK.faces.contour.dot);
    assert!((x + width * 0.5 - at.x).abs() < 1e-3);
    assert!((y + height * 0.5 - at.y).abs() < 1e-3);
    assert!(white(&shapes) > 2, "dashes and the dot");
    let reduced = marks(&layout, &picture(), &live(), false, &DARK);
    assert_eq!((reduced.len(), white(&reduced)), (1, 0), "the curve alone");
}

/// A value past an end has an arrow head of two arms. Past an end of both
/// axes, the arrow is the input's alone.
#[test]
fn a_value_past_an_end_has_one_arrow() {
    let layout = layout();
    let count = |past: [f32; 2]| {
        let live = FunctionLive { past, ..live() };
        marks(&layout, &picture(), &live, true, &DARK).len()
    };
    let none = count([0.0, 0.0]);
    assert_eq!(count([1.0, 0.0]), none + 2);
    assert_eq!(count([0.0, -1.0]), none + 2);
    assert_eq!(count([1.0, 1.0]), none + 2);
}

/// A curve at the top or the foot of its axis is inside the well at its
/// whole width (module-faces.md, The function curve, The margin).
#[test]
fn a_flat_curve_at_an_end_keeps_its_width() {
    let layout = layout();
    let half = DARK.faces.curve.width * 0.5;
    let top = layout.at(0.0, 1.0).y;
    let foot = layout.at(0.0, 0.0).y;
    assert!(top - half >= crate::face::HANDLE_MARGIN);
    let words = labels(&layout, &picture())[0].1.y - TEXT * 0.5;
    assert!(foot + half < words, "the curve clears the axis's words");
}

/// The words of the axes stand clear of the plot, and those beside it are
/// inside the face.
#[test]
fn the_axes_words_clear_the_plot() {
    let layout = layout();
    let picture = picture();
    for (text, at, side) in labels(&layout, &picture) {
        let width = crate::scene::text_width(text, crate::tile_text::LABEL_SIZE);
        if at.y < layout.plot.y + layout.plot.height {
            assert_eq!(side, Side::End);
            assert!(at.x < layout.plot.x && at.x - width >= 0.0, "{text}");
        }
    }
}
