//! Tests for what a response curve draws at the values in use now.

use super::*;
use crate::face::moving::MovingPicture;
use crate::face::{FaceCurve, emphasis};
use kudelma_style::{DARK, SignalRole};
use kudelma_ui::paint::packed;
use kudelma_ui_core::{Rect, Size};

/// A picture with one curve, and the layout it is drawn in.
fn one_curve(value: FaceValue) -> (FaceLayout, FaceValue) {
    let layout = FaceLayout::curve(Rect::new(Point::ORIGIN, Size::new(200.0, 150.0)), 0);
    let curve = FaceCurve {
        points: FaceCurve::even(&[0.5; 9]),
        ..FaceCurve::default()
    };
    let value = FaceValue {
        curves: vec![curve],
        ..value
    };
    (layout, value)
}

/// `curve` as a live one.
fn line_of(curve: &FaceCurve) -> LiveLine {
    LiveLine {
        points: curve.points.clone(),
        columns: curve.columns.clone(),
    }
}

/// On a filter with one response the live curve is the one strong line, and
/// the setting is thin and faint behind it, not thicker again under focus
/// (module-faces.md, One strong line). One of several responses keeps its hue
/// and its width, and its live curve is thin.
#[test]
fn a_filter_with_one_response_has_one_strong_line() {
    let strong = DARK.faces.curve.width;
    let thin = DARK.canvas.controls.live_shape_line;
    let (layout, ladder) = one_curve(FaceValue::default());
    let curve = &ladder.curves[0];
    let audio = DARK.signal(SignalRole::Audio);
    assert_eq!(ladder.set_look(curve, false, &DARK), (audio, strong), "at rest");
    let faint = DARK.trace_faint(SignalRole::Audio);
    assert_eq!(ladder.set_look(curve, true, &DARK), (faint, thin), "moved");
    let look = LiveLook::of(Some(&ladder), &DARK);
    assert_eq!(look.width, strong);
    let lines = live_curve_lines(&layout, &[line_of(curve)], look, &DARK);
    let [_, gap] = DARK.faces.curve.dash;
    let gaps: Vec<f32> = lines
        .windows(2)
        .map(|two| two[1].ends().0.x - two[0].ends().1.x - strong)
        .filter(|between| *between > 0.0)
        .collect();
    assert!(
        !gaps.is_empty() && gaps.iter().all(|seen| (seen - gap).abs() < 1e-2),
        "{gaps:?}"
    );
    assert!(emphasis(&layout, &ladder, curve, true, &DARK).is_empty());
    assert!(!emphasis(&layout, &ladder, curve, false, &DARK).is_empty());
    let (_, mut sibling) = one_curve(FaceValue::default());
    sibling.curves[0].hue = Some(0.0);
    let hue = DARK.scale(0.0);
    assert_eq!(sibling.set_look(&sibling.curves[0], true, &DARK), (hue, strong));
    assert_eq!(LiveLook::of(Some(&sibling), &DARK).width, thin);
}

/// A gate is white and solid where it is now. What it is set to takes the hue
/// of its place while the gate is elsewhere, and is itself white at rest
/// (visual-system.md, A scale of hues).
#[test]
fn a_gate_is_white_where_it_is_now() {
    let (layout, mut gate) = one_curve(FaceValue {
        picture: FacePicture::Moving(MovingPicture::default()),
        ..FaceValue::default()
    });
    gate.curves[0].hue = Some(0.4);
    let curve = &gate.curves[0];
    assert_eq!(gate.set_look(curve, false, &DARK).0, DARK.faces.now);
    assert_eq!(gate.set_look(curve, true, &DARK).0, DARK.scale(0.4));
    let look = LiveLook::of(Some(&gate), &DARK);
    let lines = live_curve_lines(&layout, &[line_of(curve)], look, &DARK);
    assert!(lines.iter().all(|line| line.colour() == packed(DARK.faces.now)));
    let ends: Vec<_> = lines.iter().map(Segment::ends).collect();
    assert!(ends.windows(2).all(|pair| pair[0].1 == pair[1].0), "solid");
}

/// Behind the live curve of a comb the set band of crowded teeth has only its
/// top and its foot, and the live band is filled in the modulation colour
/// (module-faces.md, One strong line).
#[test]
fn a_live_band_is_the_filled_one() {
    let (layout, mut comb) = one_curve(FaceValue::default());
    comb.curves[0].columns = vec![[0.5, 0.75, 0.2, 0.5], [0.75, 1.0, 0.2, 0.5]];
    let face = FaceView {
        archetype: crate::face::Archetype::ResponseCurve,
        width: 13,
        height: 6,
        handles: Vec::new(),
        readout_rows: 0,
        readout_widths: Vec::new(),
        measured: false,
        bars_below: 0,
        name: "Response curve".into(),
    };
    let drawn = |moved: bool| {
        let (mut shapes, mut lines, mut over) = (Vec::new(), Vec::new(), Vec::new());
        let mut lists = Picture {
            shapes: &mut shapes,
            lines: &mut lines,
            over: &mut over,
        };
        build_moved(&layout, &face, Some(&comb), (&[], moved), false, &DARK, &mut lists);
        let teal = packed(DARK.face_teeth());
        let boxes = shapes.iter().filter(|shape| shape.fill() == teal).count();
        (boxes, lines.len())
    };
    let (still, moved) = (drawn(false), drawn(true));
    assert_eq!((still.0, moved.0), (2, 0), "the fill at rest alone");
    assert!(moved.1 > still.1, "a line along the foot");
    let live = line_of(&comb.curves[0]);
    let look = LiveLook::of(Some(&comb), &DARK);
    let low = layout.at(0.0, 0.2).y;
    let lines = live_curve_lines(&layout, &[live], look, &DARK);
    assert!(
        lines.iter().any(|line| (line.ends().0.y - low).abs() < 1e-3),
        "its foot"
    );
}
