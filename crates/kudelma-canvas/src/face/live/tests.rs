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

/// On a filter that can sing the live curve is the one strong line, and the
/// setting is thin and faint behind it, not thicker again under focus
/// (module-faces.md, Where a filter starts to sing). Another filter keeps its
/// setting strong and its live curve thin.
#[test]
fn a_filter_that_can_sing_has_one_strong_line() {
    let strong = DARK.faces.curve.width;
    let thin = DARK.canvas.controls.live_shape_line;
    let (layout, ladder) = one_curve(FaceValue {
        singing: Some((1, "0.98, singing".to_string())),
        ..FaceValue::default()
    });
    let curve = &ladder.curves[0];
    let audio = DARK.signal(SignalRole::Audio);
    assert_eq!(ladder.set_look(curve, false, &DARK), (audio, strong), "at rest");
    let faint = DARK.trace_faint(SignalRole::Audio);
    assert_eq!(ladder.set_look(curve, true, &DARK), (faint, thin), "moved");
    let look = LiveLook::of(Some(&ladder), &DARK);
    assert_eq!(look.width, strong);
    let lines = live_curve_lines(&layout, std::slice::from_ref(&curve.points), look, &DARK);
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
    let (_, plain) = one_curve(FaceValue::default());
    assert_eq!(plain.set_look(&plain.curves[0], true, &DARK), (audio, strong));
    assert_eq!(LiveLook::of(Some(&plain), &DARK).width, thin);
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
    let lines = live_curve_lines(&layout, std::slice::from_ref(&curve.points), look, &DARK);
    assert!(lines.iter().all(|line| line.colour() == packed(DARK.faces.now)));
    let ends: Vec<_> = lines.iter().map(Segment::ends).collect();
    assert!(ends.windows(2).all(|pair| pair[0].1 == pair[1].0), "solid");
}
