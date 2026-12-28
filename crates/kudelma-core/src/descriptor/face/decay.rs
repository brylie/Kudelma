//! What a decay face needs from its module (module-faces.md, The decay face):
//! how a sound fades in time, at each pitch.

use super::FaceSpec;
use crate::descriptor::{ModuleDescriptor, PanelText};

/// What a decay face draws. The module works its picture out, so it comes
/// from the numbers its sound uses.
#[derive(Debug, Clone, Copy)]
pub struct DecayDraw {
    /// The picture at these parameters and this sample rate.
    pub picture: fn(&[f32], f64) -> DecayPicture,
    /// The line where the picture has faded, at these parameters and this
    /// sample rate, as [`DecayPicture::outline`]: what is drawn dashed at the
    /// values that play.
    pub outline: fn(&[f32], f64) -> Vec<[f32; 2]>,
    /// Where across the picture the light stands at these values of
    /// [`DecayDraw::times`], when it has run this share of the decay.
    pub light: fn([f32; 2], f32) -> f32,
    /// Its words, through the panel's spoken path.
    pub line: PanelText,
    /// The parameters whose values stand under the picture's start and its
    /// end, in seconds. They also say where the light stands.
    pub times: [&'static str; 2],
    /// The parameters that change neither the picture nor its words, so a turn
    /// of one works nothing out again.
    pub leaves_out: &'static [&'static str],
    /// The display value of the light, from 0 at rest to 1 at the end.
    pub edge: &'static str,
}

impl PartialEq for DecayDraw {
    /// The functions are part of the description, compared by address as
    /// every face's are.
    fn eq(&self, other: &Self) -> bool {
        std::ptr::fn_addr_eq(self.picture, other.picture)
            && std::ptr::fn_addr_eq(self.outline, other.outline)
            && std::ptr::fn_addr_eq(self.light, other.light)
            && std::ptr::fn_addr_eq(self.line, other.line)
            && (self.times, self.leaves_out, self.edge) == (other.times, other.leaves_out, other.edge)
    }
}

/// A picture of a decay, as a grid of points over the face's whole well. Places
/// are shares of the well: across from its left, and up from its foot.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DecayPicture {
    /// Points across.
    pub columns: usize,
    /// Every point, row by row from the top left: how bright it is, and its
    /// place on the scale of hues, each from 0 to 1.
    pub points: Vec<[f32; 2]>,
    /// The line round the picture where it has faded, once round.
    pub outline: Vec<[f32; 2]>,
    /// Where the sound starts and where it is gone, across.
    pub ends: [f32; 2],
}

impl DecayDraw {
    /// Checks the face against its module: its light is a display value the
    /// face reads, its two times are parameters in seconds, and it has no
    /// handle, since the knobs under it set the values.
    pub(crate) fn check(&self, d: &ModuleDescriptor, face: &FaceSpec) -> Result<(), String> {
        if !d.displays.iter().any(|display| display.name == self.edge) {
            return Err(format!("decay face: no display value `{}`", self.edge));
        }
        if !face.reads.contains(&self.edge) {
            return Err(format!("decay face: `{}` is not in its reads", self.edge));
        }
        for time in self.times {
            if !d.params.iter().any(|param| param.name == time && param.unit == "s") {
                return Err(format!("decay face: no parameter `{time}` in seconds"));
            }
        }
        if face.handles.is_empty() {
            Ok(())
        } else {
            Err("a decay face has no handle".to_string())
        }
    }
}
