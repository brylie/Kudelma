//! Tests for the transfer face on the canvas: its still picture and its
//! live dot.

use super::*;
use crate::face::{Archetype, FaceView, Picture};
use loom_style::DARK;

/// A transfer face's layout in a 280 by 160 px area, with a title band.
fn layout() -> FaceLayout {
    let view = FaceView {
        archetype: Archetype::Transfer { band: 2 },
        width: 14,
        height: 8,
        handles: Vec::new(),
        readout_rows: 0,
        readout_widths: Vec::new(),
        legend: Vec::new(),
        measured: false,
        name: String::new(),
    };
    FaceLayout::new(Rect::new(Point::new(0.0, 0.0), Size::new(280.0, 160.0)), &view)
}

/// With no input there is no dot; with input there is one, white, as big
/// as its token, centred on its place.
#[test]
fn the_dot_is_white_and_only_while_input_comes() {
    let layout = layout();
    assert!(marks(&layout, &TransferLive::default(), &DARK).is_empty());
    let live = TransferLive { dot: Some([0.5, 0.4]) };
    let shapes = marks(&layout, &live, &DARK);
    assert_eq!(shapes.len(), 1);
    let [x, y, width, height] = shapes[0].rect();
    assert_eq!(width, DARK.faces.contour.dot);
    let centre = layout.at(0.5, 0.4);
    assert!((x + width * 0.5 - centre.x).abs() < 1e-3);
    assert!((y + height * 0.5 - centre.y).abs() < 1e-3);
    assert_eq!(shapes[0].fill(), loom_ui::paint::packed(DARK.faces.now));
}

/// The still picture draws the 1:1 diagonal first, in the grid colour,
/// then the curve's pieces in the audio colour.
#[test]
fn the_picture_draws_the_diagonal_then_the_curve() {
    let layout = layout();
    let value = FaceValue {
        curves: vec![crate::face::FaceCurve {
            points: vec![[0.0, 0.0], [0.5, 0.5], [1.0, 0.7]],
            ..Default::default()
        }],
        ..FaceValue::default()
    };
    let (mut shapes, mut lines, mut over) = (Vec::new(), Vec::new(), Vec::new());
    let mut out = Picture {
        shapes: &mut shapes,
        lines: &mut lines,
        over: &mut over,
    };
    build(&layout, &value, &TransferPicture::default(), true, &DARK, &mut out);
    assert_eq!(lines.len(), 3, "the diagonal and two pieces of curve");
    assert_eq!(lines[0].colour(), loom_ui::paint::packed(DARK.faces.grid));
    assert_eq!(
        lines[1].colour(),
        loom_ui::paint::packed(DARK.signal(loom_style::SignalRole::Audio))
    );
}

/// The plot is square, so one dB is as many px across as up and a 1:1
/// slope stands at 45 degrees; the width left over is shared as margins.
#[test]
fn the_plot_is_square_and_centred() {
    let layout = layout();
    assert!(
        (layout.plot.width - layout.plot.height).abs() < 1e-3,
        "{:?}",
        layout.plot
    );
    let left = layout.plot.x - layout.area.x;
    let right = layout.area.x + layout.area.width - (layout.plot.x + layout.plot.width);
    assert!((left - right).abs() < 1e-3, "{left} {right}");
}
