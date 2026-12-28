//! Tests for the small shapes in a filter's port rows.

use super::*;
use crate::face::FaceCurve;
use kudelma_ui::paint::packed;

const ALL: [ResponseShape; 5] = [
    ResponseShape::LowPass,
    ResponseShape::BandPass,
    ResponseShape::HighPass,
    ResponseShape::Notch,
    ResponseShape::Between,
];

/// Each shape is one line from left to right inside its box, and no two are
/// alike: it is what tells the lines apart with no hue.
#[test]
fn each_shape_is_its_own_line_inside_its_box() {
    for (index, shape) in ALL.iter().enumerate() {
        let points = shape.points();
        assert!(
            points.windows(2).all(|ends| ends[0][0] < ends[1][0] + 1e-6),
            "{shape:?}"
        );
        assert!(points.iter().flatten().all(|v| (0.0..=1.0).contains(v)), "{shape:?}");
        assert!(ALL[index + 1..].iter().all(|other| other.points() != points));
    }
}

/// The shape stands between its output's name and jack, in the hue of its
/// curve while that is heard, and else thin and grey, as its curve is.
#[test]
fn a_shape_stands_by_its_jack_in_its_curves_hue() {
    let mut module = crate::input::tests::module(1, 0.0);
    module.outputs.truncate(1);
    module.outputs[0].response = Some(PortResponse {
        shape: ResponseShape::LowPass,
        hue: 1.0 / 3.0,
    });
    let value = |output| FaceValue {
        curves: vec![FaceCurve {
            output,
            ..FaceCurve::default()
        }],
        ..FaceValue::default()
    };
    let heard = shapes(&module, Some(&value(0)), &DARK);
    assert!(!heard.is_empty() && heard.iter().all(|s| s.fill() == packed(DARK.scale(1.0 / 3.0))));
    let grey = packed(DARK.faces.curve.unheard);
    for unheard in [Some(value(1)), None] {
        let drawn = shapes(&module, unheard.as_ref(), &DARK);
        assert!(drawn.iter().all(|s| s.fill() == grey));
        assert_eq!(drawn.len(), heard.len());
    }
    let jack = module.output_position(0).x;
    let name_ends = jack - module.label_start(true, 0);
    let shape_starts = jack - DARK.label_start(module.outputs[0].shape) - DARK.faces.small_shape.size[0];
    assert!((shape_starts - name_ends - DARK.faces.small_shape.gap).abs() < 1e-3);
    module.outputs[0].response = None;
    assert!(shapes(&module, Some(&value(0)), &DARK).is_empty());
}
