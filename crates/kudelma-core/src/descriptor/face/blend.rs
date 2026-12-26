//! What a blend face needs from its module (module-faces.md, The blend
//! face): the law that shares one control between two inputs.

use super::FaceSpec;
use crate::descriptor::ModuleDescriptor;

/// What a blend face draws: how loud each of two inputs is, at every place of
/// the control that blends them.
#[derive(Debug, Clone, Copy)]
pub struct BlendDraw {
    /// The gains of the two inputs, by the module's parameters, with the
    /// control at a place from 0 to 1: from the code its `process` runs. The
    /// first falls and the second rises.
    pub gains: fn(&[f32], f32) -> [f32; 2],
    /// The two inputs, first the one heard with the control at 0.
    pub inputs: [&'static str; 2],
    /// The control, from 0 to 1: the face's one handle.
    pub mix: &'static str,
    /// The parameter whose list picks the law.
    pub law: &'static str,
}

/// Equal by what a face names; the module's own function does not compare.
impl PartialEq for BlendDraw {
    fn eq(&self, other: &Self) -> bool {
        self.inputs == other.inputs && self.mix == other.mix && self.law == other.law
    }
}

impl BlendDraw {
    /// Checks the face against its module: two inputs, a control from 0 to 1
    /// with the one handle along it, and a list of laws.
    pub(crate) fn check(&self, d: &ModuleDescriptor, face: &FaceSpec) -> Result<(), String> {
        for name in self.inputs {
            if d.input_index(name).is_none() {
                return Err(format!("a blend of `{name}`: no such input"));
            }
        }
        let find = |name: &str| d.params.iter().find(|p| p.name == name);
        if !find(self.mix).is_some_and(|p| [p.min, p.max] == [0.0, 1.0]) {
            return Err(format!("a blend by `{}`: no such parameter from 0 to 1", self.mix));
        }
        if !find(self.law).is_some_and(|p| !p.options.choices.is_empty()) {
            return Err(format!("a blend's law `{}`: no such parameter with choices", self.law));
        }
        match face.handles {
            [mix] if mix.along == self.mix && !mix.level && mix.across.is_none() => Ok(()),
            _ => Err("a blend face has one handle, along its control".to_string()),
        }
    }
}
