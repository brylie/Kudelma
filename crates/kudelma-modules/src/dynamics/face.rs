//! The Dynamics' transfer face (module-faces.md, The level form;
//! dynamics-eq-crossover.md, Showing the effect): the static curve, input
//! level across and output level up, with handles on the knee for
//! Threshold and on the slope for Ratio, and a dot where the input lands.

use super::{Dynamics, Makeup, makeup_of, mode_of};
use kudelma_core::{FaceDraw, FaceKind, FaceSpec, LevelForm, TransferDraw, TransferForm};
use kudelma_dsp::dynamics::{Curve, Mode};

/// Both axes, in dB: what the curve shows (rule 9).
pub(super) const RANGE_DB: [f32; 2] = [-60.0, 0.0];

/// The display value of the level the input reads now.
pub(super) const LEVEL: &str = "level";

/// The display value of the gain taken off now.
pub(super) const REDUCTION: &str = "reduction";

/// The static curve the parameters set, as the audio uses it.
fn curve_of(params: &[f32]) -> Curve {
    Curve {
        mode: mode_of(params[Dynamics::MODE]),
        threshold_db: params[Dynamics::THRESHOLD],
        ratio: params[Dynamics::RATIO],
        knee_db: params[Dynamics::KNEE],
        range_db: params[Dynamics::RANGE],
    }
}

/// The make-up the curve includes, in dB: Auto's, in Compress (rule 20).
pub(super) fn makeup_db(params: &[f32]) -> f32 {
    if makeup_of(params[Dynamics::MAKEUP]) == Makeup::Auto {
        curve_of(params).makeup_db()
    } else {
        0.0
    }
}

/// True in Duck, whose curve is the gain against the level it reads, most
/// often from the sidechain: the level that leaves depends on the input,
/// so a curve of it against the key would be no curve (module designer,
/// 2026-12-21).
pub(super) fn draws_gain(params: &[f32]) -> bool {
    mode_of(params[Dynamics::MODE]) == Mode::Duck
}

/// The output level in dB for an input level in dB: the static curve, with
/// the make-up it includes, or in Duck the gain it applies at that level.
/// The same functions as the audio.
pub(super) fn transfer_curve(params: &[f32], level_db: f32) -> f32 {
    let gain = curve_of(params).gain_db(level_db) + makeup_db(params);
    if draws_gain(params) { gain } else { level_db + gain }
}

/// The Dynamics' face: the curve that Threshold and Ratio set. It says
/// both.
pub(super) static DYNAMICS_FACE: FaceSpec = FaceSpec {
    kind: FaceKind::Transfer,
    handles: &[],
    shows: &["threshold", "ratio"],
    reads: &[LEVEL, REDUCTION],
    mode: Some("mode"),
    draws: FaceDraw::Transfer(TransferDraw {
        curve: transfer_curve,
        range: RANGE_DB,
        band: 0,
        form: TransferForm::Level(LevelForm {
            level: LEVEL,
            reduction: REDUCTION,
            makeup: makeup_db,
            gain: draws_gain,
        }),
    }),
};

#[cfg(test)]
mod tests;
