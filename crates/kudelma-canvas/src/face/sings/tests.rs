//! Tests for the mark of a filter that sings, and for the responses with no
//! cable, on the canvas.

use super::*;
use crate::face::{Archetype, FaceCurve, FaceView};
use kudelma_style::DARK;
use kudelma_ui::paint::packed;
use kudelma_ui_core::{Rect, Size};

/// A response face of 11 by 7 units.
fn face() -> (FaceLayout, FaceView, FaceValue) {
    let view = FaceView {
        bars_below: 0,
        archetype: Archetype::ResponseCurve,
        width: 11,
        height: 7,
        handles: Vec::new(),
        readout_rows: 3,
        readout_widths: Vec::new(),
        measured: false,
        name: String::new(),
    };
    let grid = DARK.canvas.tile.grid;
    let layout = FaceLayout::new(
        Rect::new(Point::new(0.0, 0.0), Size::new(11.0 * grid, 7.0 * grid)),
        &view,
    );
    (layout, view, FaceValue::default())
}

/// The mark is white and points at the curve's peak from over it: the live
/// curve's while something moves it, since that is what sings.
#[test]
fn the_mark_points_at_the_peak_that_sings() {
    let (layout, _, mut value) = face();
    value.singing = Some((1, "0.98, singing".to_string()));
    value.curves = vec![FaceCurve {
        points: vec![[0.0, 0.5], [0.5, 0.9], [1.0, 0.0]],
        ..FaceCurve::default()
    }];
    let live = [[0.0, 0.5], [0.7, 0.8], [1.0, 0.0]];
    for (over, [x, y]) in [(None, [0.5, 0.9]), (Some(&live[..]), [0.7, 0.8])] {
        let drawn = mark(&layout, &value, over, &DARK);
        assert!(!drawn.is_empty());
        let peak = layout.at(x, y);
        for shape in &drawn {
            assert_eq!(shape.fill(), packed(DARK.faces.now));
            let [left, top, width, height] = shape.rect();
            assert!((left + width * 0.5 - peak.x).abs() <= DARK.faces.sings.mark[0] * 0.5);
            assert!(top + height * 0.5 < peak.y - DARK.faces.sings.gap, "over the peak");
        }
    }
}

/// A response with no cable is thinner than a heard one, and grey.
#[test]
fn an_unheard_response_is_thin_and_grey() {
    let (layout, view, mut value) = face();
    let curve = |output| FaceCurve {
        output,
        points: vec![[0.0, 0.5], [1.0, 0.5]],
        ..FaceCurve::default()
    };
    value.curves = vec![curve(0)];
    value.resting = vec![curve(1)];
    let (mut shapes, mut lines, mut over) = (Vec::new(), Vec::new(), Vec::new());
    let mut out = crate::face::Picture {
        shapes: &mut shapes,
        lines: &mut lines,
        over: &mut over,
    };
    crate::face::response::build(&layout, &view, &value, (&[], false), true, &DARK, &mut out);
    let grey = packed(DARK.faces.curve.unheard);
    let (unheard, heard): (Vec<&crate::trace::Segment>, Vec<_>) = lines.iter().partition(|line| line.colour() == grey);
    assert!(!unheard.is_empty() && !heard.is_empty());
    assert!(unheard[0].width() < heard[0].width());
}
