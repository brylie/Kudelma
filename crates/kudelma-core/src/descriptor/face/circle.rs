//! What a circle face needs from its module (module-faces.md, The circle
//! face): how loud the sound is, and how far it has turned.

use super::FaceSpec;
use crate::descriptor::ModuleDescriptor;

/// What a circle face draws: two outputs a quarter cycle apart are the two
/// coordinates of one point, which goes round a circle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CircleDraw {
    /// The display value of the circle's radius: the length of the two
    /// outputs together, from 0 to 1.
    pub level: &'static str,
    /// The display value of how far the point has gone round, slowed so the
    /// eye can follow it, from 0 to 1 for one turn.
    pub turn: &'static str,
    /// The names of the outputs on the two axes, across and up, then of the
    /// output the circle's size is.
    pub names: [&'static str; 3],
}

impl CircleDraw {
    /// The display values it reads.
    pub fn reads(&self) -> [&'static str; 2] {
        [self.level, self.turn]
    }

    /// Checks the face against its module: both display values are ones the
    /// module publishes and the face reads, its names are the labels of the
    /// module's outputs, and it has no handle, as nothing sets the circle.
    pub(crate) fn check(&self, d: &ModuleDescriptor, face: &FaceSpec) -> Result<(), String> {
        for name in self.reads() {
            if !d.displays.iter().any(|display| display.name == name) {
                return Err(format!("circle face: no display value `{name}`"));
            }
            if !face.reads.contains(&name) {
                return Err(format!("circle face: `{name}` is not in its reads"));
            }
        }
        for name in self.names {
            if !d.outputs.iter().any(|output| output.label == name) {
                return Err(format!("circle face: no output is labelled `{name}`"));
            }
        }
        if face.handles.is_empty() {
            Ok(())
        } else {
            Err("a circle face has no handle".to_string())
        }
    }
}
