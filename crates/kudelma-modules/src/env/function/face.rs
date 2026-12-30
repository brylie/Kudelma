//! The Function Generator's face: the rise and the fall between its input
//! and 1, and a dot where it is now
//! (module-faces.md, The contour form, A rise and a fall).

use super::{FUNCTION_GENERATOR, FunctionGenerator, Stage};
use crate::clock::{rate_index, rate_seconds};
use kudelma_core::{
    Contour, ContourDraw, ContourPart, ContourStage, DisplayFormat, DisplayKind, DisplayRange, DisplaySpec, FaceDraw,
    FaceKind, FaceSpec,
};
use kudelma_dsp::envelope::power;

/// The tempo and the bar the picture reads note lengths at. The axis is the
/// sum of the times, so the picture is the same at every tempo.
const DRAWN_AT: (f64, f64) = (120.0, 4.0);

/// The rise and the fall, in seconds: the knobs' times, or the note
/// lengths' at [`DRAWN_AT`].
fn times(params: &[f32]) -> (f32, f32) {
    let note = |index: usize| rate_seconds(rate_index(params[index]), DRAWN_AT.0, DRAWN_AT.1) as f32;
    if params[FunctionGenerator::TIME_MODE] >= 0.5 {
        (note(FunctionGenerator::RISE_NOTE), note(FunctionGenerator::FALL_NOTE))
    } else {
        (params[FunctionGenerator::RISE], params[FunctionGenerator::FALL])
    }
}

/// The shape: the rise to 1 and the fall back to the input, at 0 here since
/// the face lays it from the input's level. With Hold on, the top is a
/// plateau and there is no fall. With Loop on and Hold off, it starts again.
pub(super) fn contour(params: &[f32]) -> Contour {
    if params.len() != FUNCTION_GENERATOR.params.len() {
        return Contour::new(1.0);
    }
    let (rise, fall) = times(params);
    let mut contour = Contour::new(power(params[FunctionGenerator::CURVE]));
    contour.push(ContourStage::new(ContourPart::Rise, rise, 0.0, 1.0, true));
    if params[FunctionGenerator::HOLD] >= 0.5 {
        contour.push(ContourStage::plateau(ContourPart::Top, 1.0));
        return contour;
    }
    // The peak: a corner of no length, where the dot waits while a trigger
    // holds the level at 1.
    contour.push(ContourStage::new(ContourPart::Top, 0.0, 1.0, 1.0, false));
    contour.push(ContourStage::new(ContourPart::Fall, fall, 1.0, 0.0, true));
    contour.loops = params[FunctionGenerator::LOOP] >= 0.5;
    contour
}

/// The face: the shape between the input and 1, and the dot.
pub(super) static FACE: FaceSpec = FaceSpec {
    kind: FaceKind::Contour,
    handles: &[],
    shows: &[],
    reads: &["place", "in", "level"],
    mode: None,
    draws: FaceDraw::Contour(ContourDraw {
        contour,
        parts: &[],
        says: &["rise", "rise_note", "fall", "fall_note"],
        place: "place",
        band: 2,
        level: None,
        height: Some("level"),
        target: Some("in"),
    }),
};

/// The `place` display: where each voice is on the shape.
pub(super) const PLACE: DisplaySpec = DisplaySpec {
    name: "place",
    label: "Place",
    description: "Where the level is on the shape: 0 at rest, else its stage's number plus how far through it. The rise is 7, the top 8, and the fall 9.",
    kind: DisplayKind::Voices,
    range: DisplayRange {
        min: 0.0,
        max: 10.0,
        unit: "",
        format: DisplayFormat::Number { decimals: 2 },
    },
    text: None,
};

/// The `in` display: the input now, where the shape starts and ends.
pub(super) const TARGET: DisplaySpec = DisplaySpec {
    name: "in",
    label: "In",
    description: "The input now, where a fall goes.",
    kind: DisplayKind::Level,
    range: DisplayRange {
        min: -1.0,
        max: 1.0,
        unit: "",
        format: DisplayFormat::Number { decimals: 2 },
    },
    text: None,
};

/// The `level` display: the output of each voice, which is the height of its
/// dot.
pub(super) const LEVEL: DisplaySpec = DisplaySpec {
    name: "level",
    label: "Level",
    description: "The level that comes out now.",
    kind: DisplayKind::Voices,
    ..TARGET
};

impl FunctionGenerator {
    /// The `place` display's value now: the stage's number plus how far
    /// through it, always under the next number, and 0 at rest.
    pub(super) fn place(&self) -> f32 {
        let (part, progress) = match self.stage {
            Stage::Idle => return 0.0,
            Stage::Rise => (ContourPart::Rise, self.progress as f32),
            // The middle of a plateau, or the peak itself.
            Stage::Top => (ContourPart::Top, 0.5),
            Stage::Fall => (ContourPart::Fall, self.progress as f32),
        };
        part as u32 as f32 + progress.min(0.999)
    }
}

#[cfg(test)]
mod tests;
