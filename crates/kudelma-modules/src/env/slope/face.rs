//! The Slope Detector's face: how fast the input moves, between the two
//! levels where it counts as rising and as falling (control-modules.md,
//! Slope Detector).

use super::{SLOPE, Slope};
use kudelma_core::{FaceDraw, FaceKind, FaceSpec, Handle, TraceDraw, TraceFrom, TraceLine, TraceMark, TraceScale};

/// The threshold upward and its mirror downward, and the band between them,
/// where the input counts as still.
fn marks(params: &[f32]) -> Vec<TraceMark> {
    let threshold = params[Slope::THRESHOLD];
    vec![
        TraceMark::span(-threshold, threshold),
        TraceMark::at(threshold),
        TraceMark::at(-threshold),
    ]
}

/// The last 2 s of the slope, with the input in a row above, a lane for
/// each gate, and Threshold to drag on its upper line.
pub(super) static FACE: FaceSpec = FaceSpec {
    kind: FaceKind::TimeTrace,
    handles: &[Handle::level("threshold")],
    reads: &[],
    mode: None,
    draws: FaceDraw::TimeTrace(TraceDraw {
        lines: &[
            TraceLine::above("in"),
            TraceLine::output("slope"),
            TraceLine::lane(TraceFrom::Output("rising")),
            TraceLine::lane(TraceFrom::Output("falling")),
            TraceLine::lane(TraceFrom::Output("still")),
        ],
        marks,
        // The Threshold knob's own range, so its least is the middle line.
        scale: TraceScale::BothWays {
            least: SLOPE.params[Slope::THRESHOLD].min,
        },
    }),
};
