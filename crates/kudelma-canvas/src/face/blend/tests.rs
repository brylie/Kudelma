//! Tests for the blend face on the canvas: its names and its marks.

use super::*;
use crate::face::{Archetype, FaceCurve, FacePicture, FaceView};

/// A blend face of 11 by 5 units.
fn layout() -> FaceLayout {
    let view = FaceView {
        bars_below: 0,
        archetype: Archetype::Blend,
        width: 11,
        height: 5,
        handles: Vec::new(),
        readout_rows: 0,
        readout_widths: Vec::new(),
        legend: Vec::new(),
        measured: false,
        name: String::new(),
    };
    let grid = DARK.canvas.tile.grid;
    let size = Size::new(11.0 * grid, 5.0 * grid);
    FaceLayout::new(Rect::new(Point::new(0.0, 0.0), size), &view)
}

/// A linear blend with its control at `mix`.
fn linear(mix: f32) -> BlendPicture {
    BlendPicture {
        second: vec![[0.0, 0.0], [1.0, 1.0]],
        crossings: [[mix, 1.0 - mix], [mix, mix]],
        names: ["A".to_string(), "B".to_string()],
        live: Vec::new(),
    }
}

/// Each name stands under its own curve's loud end, clear of both lines of a
/// linear blend, the one that falls away fastest there, and of the upright
/// line at either end.
#[test]
fn each_name_is_clear_of_the_lines() {
    let layout = layout();
    let picture = linear(0.5);
    let labels = labels(&layout, &picture);
    assert_eq!(labels.len(), 2);
    let half = crate::tile_text::LABEL_SIZE * 0.5;
    for (text, at, side) in labels {
        let width = crate::scene::text_width(text, crate::tile_text::LABEL_SIZE);
        // The falling line at the name's far edge, and the rising one there.
        let share = (DARK.faces.blend.ring + width) / layout.plot.width;
        let over = layout.at(share, 1.0 - share).y + DARK.faces.curve.width * 0.5;
        let under = layout.at(share, share).y;
        assert!(at.y - half * 0.8 >= over, "{text}: {} under {over}", at.y);
        assert!(at.y + half < under, "{text}");
        assert_eq!(side, if text == "A" { Side::Start } else { Side::End });
    }
}

/// The Full step draws the two rings; the Reduced step keeps the curves and
/// the control's line, and a modulated control adds its dashed line to both.
#[test]
fn the_reduced_step_keeps_the_curves_and_the_line() {
    let layout = layout();
    let drawn = |picture: BlendPicture, full: bool| {
        let value = FaceValue {
            curves: vec![FaceCurve {
                name: String::new(),
                output: 0,
                points: vec![[0.0, 1.0], [1.0, 0.0]],
                columns: Vec::new(),
            }],
            picture: FacePicture::Blend(picture.clone()),
            ..FaceValue::default()
        };
        let (mut shapes, mut lines, mut over) = (Vec::new(), Vec::new(), Vec::new());
        let mut out = Picture {
            shapes: &mut shapes,
            lines: &mut lines,
            over: &mut over,
        };
        build(&layout, &value, &picture, full, &DARK, &mut out);
        (lines.len(), over.len())
    };
    assert_eq!(drawn(linear(0.5), true), (3, 2));
    assert_eq!(drawn(linear(0.5), false), (3, 0));
    let moved = BlendPicture {
        live: vec![[0.8, 0.0], [0.8, 1.0]],
        ..linear(0.5)
    };
    assert!(drawn(moved, true).0 > 3, "the dashed line");
}
