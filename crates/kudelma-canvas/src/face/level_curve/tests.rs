use super::*;
use crate::face::{Archetype, FaceCurve, FaceView};
use kudelma_ui::paint::packed;

/// A straight curve to the 0 dB line's place, half way up.
fn half() -> Vec<[f32; 2]> {
    vec![[0.0, 0.0], [0.5, 0.25], [1.0, 0.5]]
}

/// A level curve's layout in a well 90 by 34.
fn layout() -> FaceLayout {
    let view = FaceView {
        archetype: Archetype::LevelCurve { port: 1 },
        width: 0,
        height: 0,
        handles: Vec::new(),
        readout_rows: 0,
        readout_widths: Vec::new(),
        legend: Vec::new(),
        measured: false,
        bars_below: 0,
        name: String::new(),
    };
    FaceLayout::new(Rect::new(Point::new(10.0, 40.0), Size::new(90.0, 34.0)), &view)
}

/// A value whose one curve is [`half`].
fn value() -> FaceValue {
    FaceValue {
        curves: vec![FaceCurve {
            name: String::new(),
            output: 0,
            points: half(),
            columns: Vec::new(),
        }],
        ..FaceValue::default()
    }
}

/// A dot stands on the curve that plays: the set one, or the dashed one
/// while it is drawn. Past level 1 it stays at the right edge and goes up by
/// its true factor.
#[test]
fn a_dot_stands_on_the_curve_that_plays() {
    let set = half();
    let mut picture = LevelCurvePicture {
        unity: 0.5,
        live: Vec::new(),
    };
    assert_eq!(picture.place(&set, 0.5), [0.5, 0.25]);
    assert_eq!(picture.place(&set, 0.25), [0.25, 0.125]);
    assert_eq!(picture.place(&set, 0.0), [0.0, 0.0]);
    assert_eq!(picture.place(&set, 1.5), [1.0, 0.75]);
    picture.live = vec![[0.0, 0.0], [1.0, 1.0]];
    assert_eq!(picture.place(&set, 0.5), [0.5, 0.5]);
}

/// Each voice with a level has one white dot that stays in the well, at
/// every level, and a silent voice has none.
#[test]
fn every_dot_stays_in_the_well() {
    let (layout, value) = (layout(), value());
    let picture = LevelCurvePicture::default();
    let mut live = LevelsLive::default();
    live.levels[0] = Some(0.01);
    live.levels[5] = Some(1.0);
    live.levels[15] = Some(9.0);
    let dots = marks(&layout, &value, &picture, &live, &DARK);
    assert_eq!(dots.len(), 3);
    for dot in dots {
        let [x, y, w, h] = dot.rect();
        assert!(x >= 10.0 && x + w <= 100.0 && y >= 40.0 && y + h <= 74.0, "{x} {y}");
        assert_eq!(dot.fill(), packed(DARK.faces.now));
    }
}

/// The still picture has the line at 0 dB and the set curve, and the dashed
/// curve only while a setting is modulated.
#[test]
fn the_dashes_show_only_while_a_setting_moves() {
    let build_lines = |live: Vec<[f32; 2]>| {
        let (mut shapes, mut lines, mut over) = (Vec::new(), Vec::new(), Vec::new());
        let picture = LevelCurvePicture { unity: 0.5, live };
        build(
            &layout(),
            &value(),
            &picture,
            &DARK,
            &mut Picture {
                shapes: &mut shapes,
                lines: &mut lines,
                over: &mut over,
            },
        );
        assert!(!shapes.is_empty(), "the area under the curve");
        lines.len()
    };
    assert_eq!(build_lines(Vec::new()), 1 + 2);
    assert!(build_lines(vec![[0.0, 0.0], [1.0, 1.0]]) > 3);
}
