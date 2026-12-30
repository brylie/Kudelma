//! Tests of the Drive's face.

use super::*;
use crate::distort::drive::DRIVE;

/// In every mode more drive never lowers the curve's shoulder, so the picture
/// follows the knob, and the face has no handle.
#[test]
fn the_curve_rises_with_drive() {
    assert!(FACE.handles.is_empty());
    let mut params: Vec<f32> = DRIVE.params.iter().map(|spec| spec.default).collect();
    for mode in 0..DRIVE_MODES.len() {
        params[Drive::MODE] = mode as f32;
        let mut last = -1.0;
        for step in 0..=20 {
            params[Drive::DRIVE] = step as f32 / 20.0;
            let y = curve(&params, 0.3);
            assert!(y >= last - 1e-6, "mode {mode}, step {step}: {y} under {last}");
            last = y;
        }
    }
}

/// The words name the drive in the mode's own dB, and the mode.
#[test]
fn the_words_name_the_drive_and_the_mode() {
    let params: Vec<f32> = DRIVE.params.iter().map(|spec| spec.default).collect();
    let knob = |index: usize| {
        DRIVE
            .spec_at(index, &params)
            .map(|spec| spec.value_text(params[index]))
            .unwrap_or_default()
    };
    assert_eq!(words(&params, &knob), ["Drive +12 dB", "Overdrive"]);
}
