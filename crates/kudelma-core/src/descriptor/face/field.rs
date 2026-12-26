//! What a stereo field face needs from its module (module-faces.md, The
//! stereo field face): where a sound sits between left and right, or how
//! wide it is.

use super::FaceSpec;
use crate::descriptor::ModuleDescriptor;

/// What a stereo field face draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldDraw {
    /// A track from left to right over a meter for each side (Pan).
    Place {
        /// The display value of the place in use now, the jack included, in
        /// the handle parameter's units.
        now: &'static str,
        /// The display values of the two sides' peaks, left then right.
        sides: [&'static str; 2],
    },
    /// A band round a centre line, as tall as the sound is wide, with the
    /// side part's level inside it (Width).
    Wide {
        /// The display value of the mid part's peak after the module, which
        /// tells a mono sound from silence.
        mid: &'static str,
        /// The display value of the side part's peak after the module.
        side: &'static str,
    },
}

impl FieldDraw {
    /// The display values it reads.
    pub fn reads(&self) -> Vec<&'static str> {
        match *self {
            Self::Place { now, sides } => vec![now, sides[0], sides[1]],
            Self::Wide { mid, side } => vec![mid, side],
        }
    }

    /// Checks the face against its module: every display value is one the
    /// module publishes and the face reads, and it has the one handle its
    /// form draws.
    pub(crate) fn check(&self, d: &ModuleDescriptor, face: &FaceSpec) -> Result<(), String> {
        for name in self.reads() {
            if !d.displays.iter().any(|display| display.name == name) {
                return Err(format!("stereo field face: no display value `{name}`"));
            }
            if !face.reads.contains(&name) {
                return Err(format!("stereo field face: `{name}` is not in its reads"));
            }
        }
        let level = matches!(self, Self::Wide { .. });
        match face.handles {
            [handle] if handle.level == level && handle.across.is_none() => Ok(()),
            _ => Err(format!(
                "a stereo field face has one handle, which moves {}",
                if level { "up and down" } else { "along" }
            )),
        }
    }
}
