//! The Envelope Follower's face: the sound pale, the level it makes bright,
//! and the threshold that opens the gate (modulation-sources.md, Envelope
//! follower, Panel).

use super::EnvelopeFollower;
use kudelma_core::{FaceDraw, FaceKind, FaceSpec, TraceDraw, TraceFrom, TraceLine, TraceMark, TraceScale};

/// The threshold's level.
fn marks(params: &[f32]) -> Vec<TraceMark> {
    vec![TraceMark::at(params[EnvelopeFollower::THRESHOLD])]
}

/// The last 2 s of the sound and its level, in dB as Threshold is, with
/// Threshold as a line, and the gate in the lane.
pub(super) static FACE: FaceSpec = FaceSpec {
    kind: FaceKind::TimeTrace,
    handles: &[],
    shows: &[],
    reads: &[],
    mode: None,
    draws: FaceDraw::TimeTrace(TraceDraw {
        lines: &[
            TraceLine::sound("in"),
            TraceLine::output("out"),
            TraceLine::lane(TraceFrom::Output("gate")),
        ],
        range: None,
        marks,
        levels: &["threshold"],
        scale: TraceScale::Decibels,
        step: None,
        gap: None,
    }),
};
