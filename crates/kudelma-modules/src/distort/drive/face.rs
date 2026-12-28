//! The Drive's face (module-faces.md, The signal form): the mode's curve at
//! its drive, one handle on its shoulder, and the part the sound uses.

use super::{Drive, mode_of, shape_preview};
use crate::distort::reach::REACH;
use kudelma_core::{FaceDraw, FaceKind, FaceSpec, SignalForm, TransferDraw, TransferForm};
use kudelma_dsp::shaper::match_table::DRIVE_MODES;

/// The face.
pub(super) static FACE: FaceSpec = FaceSpec {
    kind: FaceKind::Transfer,
    handles: &[],
    shows: &["drive"],
    reads: &[REACH],
    mode: Some("mode"),
    draws: FaceDraw::Transfer(TransferDraw {
        curve,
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

/// The words beside the plot, with Drive in its knob's words from `knob`:
/// "Drive +12 dB", then "Overdrive".
fn words(params: &[f32], knob: &dyn Fn(usize) -> String) -> Vec<String> {
    vec![
        format!("Drive {}", knob(Drive::DRIVE)),
        DRIVE_MODES[mode_of(params[Drive::MODE])].name.to_string(),
    ]
}

#[cfg(test)]
mod tests;
