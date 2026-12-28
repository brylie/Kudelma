//! The Wave Shaper's face (module-faces.md, The signal form): the curve at its
//! drive and bias, a handle on its shoulder for Drive, a cross where the
//! signal rests on it with a handle under it for Bias, and the part the
//! sound uses.

use super::{Shaper, curve_name, drive_gain, shape_preview};
use crate::distort::reach::REACH;
use kudelma_core::{FaceDraw, FaceKind, FaceSpec, SignalForm, TransferDraw, TransferForm};

/// The face.
pub(super) static FACE: FaceSpec = FaceSpec {
    kind: FaceKind::Transfer,
    handles: &[],
    shows: &["drive", "bias"],
    reads: &[REACH],
    mode: Some("curve"),
    draws: FaceDraw::Transfer(TransferDraw {
        curve,
        range: [-1.0, 1.0],
        band: 0,
        form: TransferForm::Signal(SignalForm {
            reach: REACH,
            centre: Some(centre),
            words,
        }),
    }),
};

/// The curve for an input from -1 to 1, held to the plot, as the audio
/// bends it.
fn curve(params: &[f32], input: f32) -> f32 {
    2.0 * shape_preview(params, (input + 1.0) * 0.5) - 1.0
}

/// The curve's own centre, where the drive and the bias cancel: the input
/// `-bias / g`. More bias moves it left, and more drive pulls it to the
/// middle.
fn centre(params: &[f32]) -> [f32; 2] {
    // From a sum with 0, so that no bias gives 0 and not minus 0.
    let input = 0.0 - params[Shaper::BIAS] / drive_gain(params[Shaper::DRIVE]);
    [input, curve(params, input)]
}

/// The words beside the plot, each value in its knob's words from `knob`:
/// "Drive +9 dB", "bias +0.00", then "Saturate".
fn words(params: &[f32], knob: &dyn Fn(usize) -> String) -> Vec<String> {
    vec![
        format!("Drive {}", knob(Shaper::DRIVE)),
        format!("bias {}", knob(Shaper::BIAS)),
        curve_name(params),
    ]
}

#[cfg(test)]
mod tests;
