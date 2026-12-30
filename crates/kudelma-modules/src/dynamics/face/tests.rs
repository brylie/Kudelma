use super::*;
use crate::dynamics::DYNAMICS;

/// Every parameter at its default, then `changes` set.
fn params(changes: &[(usize, f32)]) -> Vec<f32> {
    let mut params: Vec<f32> = DYNAMICS.params.iter().map(|spec| spec.default).collect();
    for &(index, value) in changes {
        params[index] = value;
    }
    params
}

/// Below the threshold and its knee the curve is the diagonal; above, it
/// rises 1 dB for every `ratio` dB in.
#[test]
fn compress_follows_the_diagonal_then_the_ratio() {
    let p = params(&[
        (Dynamics::KNEE, 0.0),
        (Dynamics::THRESHOLD, -20.0),
        (Dynamics::RATIO, 4.0),
    ]);
    assert!((transfer_curve(&p, -40.0) + 40.0).abs() < 1e-4);
    assert!((transfer_curve(&p, 0.0) + 15.0).abs() < 1e-4);
}

/// Auto make-up lifts the curve so a 0 dB input comes out at 0 dB (rule 17).
#[test]
fn auto_make_up_lifts_the_curve() {
    let p = params(&[
        (Dynamics::MAKEUP, 1.0),
        (Dynamics::THRESHOLD, -20.0),
        (Dynamics::RATIO, 4.0),
    ]);
    assert!(transfer_curve(&p, 0.0).abs() < 1e-4);
}
