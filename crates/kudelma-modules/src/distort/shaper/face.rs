//! The Shaper's face (module-faces.md, The signal form): the curve at its
//! drive and bias, a handle on its shoulder for Drive, a cross where the
//! signal rests on it with a handle under it for Bias, and the part the
//! sound uses.

use super::{SHAPER, Shaper, curve_name, drive_gain, shape_preview};
use crate::distort::reach::REACH;
use kudelma_core::{FaceDraw, FaceKind, FaceSpec, Handle, SignalForm, TransferDraw, TransferForm};

/// Where across the plot Drive's handle stands: on the shoulder of the
/// usual curves. Its place across stays, so it moves up and down with the
/// curve.
const SHOULDER: f32 = 0.3;

/// How high Bias's handle stands: near the plot's floor, clear of the
/// curve's middle.
const FLOOR: f32 = -0.85;

/// Where Bias's handle stands when the cross comes down near the floor:
/// near the plot's top.
const CEILING: f32 = 0.85;

/// How far the cross must stand from Bias's handle, up or down, in the
/// plot's units: the cross's half width, a handle's radius, and a handle's
/// radius between them, so the cross is never hidden (designer,
/// 2026-12-25).
const CLEAR: f32 = 0.6;

/// The face.
pub(super) static FACE: FaceSpec = FaceSpec {
    kind: FaceKind::Transfer,
    handles: &[Handle::level("drive"), Handle::along("bias")],
    reads: &[REACH],
    mode: Some("curve"),
    draws: FaceDraw::Transfer(TransferDraw {
        curve,
        places,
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

/// Where each handle stands: Drive's on the shoulder, and Bias's under the
/// centre on the floor, or over it near the top when the centre comes down
/// within [`CLEAR`] of the floor.
fn places(params: &[f32], handle: usize) -> [f32; 2] {
    if handle == 0 {
        return [SHOULDER, curve(params, SHOULDER)];
    }
    let [x, y] = centre(params);
    [x, if y - FLOOR >= CLEAR { FLOOR } else { CEILING }]
}

/// The words under the plot: "Drive +9 dB, bias 0, Saturate".
fn words(params: &[f32]) -> String {
    let text = |index: usize| SHAPER.params[index].value_text(params[index]);
    format!(
        "Drive {}, bias {}, {}",
        text(Shaper::DRIVE),
        text(Shaper::BIAS),
        curve_name(params)
    )
}

#[cfg(test)]
mod tests;
