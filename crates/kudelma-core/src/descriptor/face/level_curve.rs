//! What a level curve draws: how the level at an input sets the loudness,
//! in the empty half of that input's port row (module-faces.md, The level
//! curve in a port row).

use super::{FaceDraw, FaceSpec};
use crate::{DisplayKind, ModuleDescriptor};

/// The curve of a level curve, and the values its dots and words read.
#[derive(Debug, Clone, Copy)]
pub struct LevelCurveDraw {
    /// The input the level comes in at: the curve stands in its row.
    pub port: &'static str,
    /// What the signal is multiplied by at a level, from the parameters: the
    /// function the module itself uses. From level 1 on it is a straight
    /// line through 0, so the picture can tell a level past its right edge.
    pub curve: fn(&[f32], f32) -> f32,
    /// The factor at the top of the plot. Its floor is 0.
    pub top: f32,
    /// The parameter that multiplies the whole curve, which the spoken line
    /// says after the response.
    pub gain: &'static str,
    /// The display value with each voice's level.
    pub level: &'static str,
}

impl LevelCurveDraw {
    /// What tells two level curves apart: all but the function, since
    /// function addresses are not stable identities.
    pub(super) fn form(&self) -> (&'static str, f32, &'static str, &'static str) {
        (self.port, self.top, self.gain, self.level)
    }

    /// Checks a level curve against its module: its input and its parameter
    /// exist, it reads a level from each voice, its top is above 0, and it
    /// has no handles.
    pub(crate) fn check(&self, d: &ModuleDescriptor, face: &FaceSpec) -> Result<(), String> {
        debug_assert!(matches!(face.draws, FaceDraw::LevelCurve(_)));
        if !d.inputs.iter().any(|port| port.name == self.port) {
            return Err(format!("a level curve stands beside `{}`: no such input", self.port));
        }
        if d.param_index(self.gain).is_none() {
            return Err(format!("a level curve's gain is `{}`: no such parameter", self.gain));
        }
        if !face.reads.contains(&self.level) {
            return Err(format!("a level curve draws `{}`, so it must read it", self.level));
        }
        if d.display_index(self.level)
            .is_none_or(|i| d.displays[i].kind != DisplayKind::Voices)
        {
            return Err(format!(
                "a level curve reads `{}`, a display value for each voice",
                self.level
            ));
        }
        if !(self.top.is_finite() && self.top > 0.0) {
            return Err(format!("a level curve's top is a factor above 0, not {}", self.top));
        }
        if !face.handles.is_empty() {
            return Err("a level curve has no handles: its gain's knob stands under it".to_string());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
