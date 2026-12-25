//! Tests of the Shaper's face.

use super::*;
use crate::distort::shaper::SHAPER;

/// The default parameters with `values` set.
fn params(values: &[(usize, f32)]) -> Vec<f32> {
    let mut params: Vec<f32> = SHAPER.params.iter().map(|spec| spec.default).collect();
    for &(index, value) in values {
        params[index] = value;
    }
    params
}

/// At the centre the bias and the drive cancel, so the curve is read at 0:
/// there it gives `-f(bias)`. At rest that is the plot's middle.
#[test]
fn the_cross_stands_on_the_curves_centre() {
    assert_eq!(centre(&params(&[])), [0.0, 0.0]);
    let [x, y] = centre(&params(&[(Shaper::BIAS, 0.5), (Shaper::DRIVE, 0.25)]));
    let g = 10.0_f32.powf(9.0 / 20.0);
    assert!((x + 0.5 / g).abs() < 1e-5, "{x}");
    assert!((y + 0.5_f32.tanh()).abs() < 1e-5, "{y}");
}

/// The centre stays in the plot at every bias and drive.
#[test]
fn the_centre_stays_in_the_plot() {
    for bias in [-1.0, 1.0] {
        for drive in [0.0, 0.5, 1.0] {
            let [x, y] = centre(&params(&[(Shaper::BIAS, bias), (Shaper::DRIVE, drive)]));
            assert!(x.abs() <= 1.0 && y.abs() <= 1.0, "{bias} {drive}: {x} {y}");
        }
    }
}

/// The words name both handles, with each value in the words the app gives
/// for its knob, and the curve.
#[test]
fn the_words_name_the_settings() {
    let read = |values: &[f32]| {
        let knob = |index: usize| format!("<{}>", SHAPER.params[index].name);
        words(values, &knob)
    };
    assert_eq!(read(&params(&[])), "Drive <drive>, bias <bias>, Saturate");
    assert!(read(&params(&[(Shaper::CURVE, 6.0)])).ends_with("Harmonic 3"));
}

/// Bias's handle never stands on the cross: it keeps [`CLEAR`] from it up
/// or down at every bias and drive, on the floor while it can and near the
/// top when the cross comes down to the floor, and it always stands under
/// or over the cross, where a sideways drag moves it.
#[test]
fn the_bias_handle_stands_clear_of_the_cross() {
    for step in 0..=20 {
        let bias = step as f32 / 10.0 - 1.0;
        for drive in [0.0, 0.25, 0.5, 1.0] {
            let at = params(&[(Shaper::BIAS, bias), (Shaper::DRIVE, drive)]);
            let ([x, y], [handle_x, handle_y]) = (centre(&at), places(&at, 1));
            assert_eq!(handle_x, x, "{bias} {drive}");
            assert!((handle_y - y).abs() >= CLEAR, "{bias} {drive}: {handle_y} {y}");
        }
    }
    assert_eq!(places(&params(&[]), 1)[1], FLOOR, "at rest it is on the floor");
}
