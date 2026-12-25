//! The Drive's face (module-faces.md, The signal form): the mode's curve at
//! its drive, one handle on its shoulder, and the part the sound uses.

use super::{DRIVE, Drive, mode_of, shape_preview};
use crate::distort::reach::REACH;
use kudelma_core::{FaceDraw, FaceKind, FaceSpec, Handle, SignalForm, TransferDraw, TransferForm};
use kudelma_dsp::shaper::match_table::DRIVE_MODES;

/// Where across the plot Drive's handle stands: on the shoulder of the
/// usual curves. Its place across stays, so it moves up and down with the
/// curve.
const SHOULDER: f32 = 0.3;

/// The face.
pub(super) static FACE: FaceSpec = FaceSpec {
    kind: FaceKind::Transfer,
    handles: &[Handle::level("drive")],
    reads: &[REACH],
    mode: Some("mode"),
    draws: FaceDraw::Transfer(TransferDraw {
        curve,
        places: |params, _| [SHOULDER, curve(params, SHOULDER)],
        range: [-1.0, 1.0],
        band: 0,
        form: TransferForm::Signal(SignalForm {
            reach: REACH,
            centre: None,
            words,
        }),
    }),
};

/// The curve for an input from -1 to 1, held to the plot, as the audio
/// bends it.
fn curve(params: &[f32], input: f32) -> f32 {
    2.0 * shape_preview(params, (input + 1.0) * 0.5) - 1.0
}

/// The words under the plot: "Drive +12 dB, Overdrive".
fn words(params: &[f32]) -> String {
    let drive = DRIVE
        .spec_at(Drive::DRIVE, params)
        .map(|spec| spec.value_text(params[Drive::DRIVE]))
        .unwrap_or_default();
    format!("Drive {drive}, {}", DRIVE_MODES[mode_of(params[Drive::MODE])].name)
}

#[cfg(test)]
mod tests;
