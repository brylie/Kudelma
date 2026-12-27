//! The Scenes of a level on its flat modules (`docs/design/scene.md`, Undo,
//! files, and copies).

use super::{Inner, Lookup, Member};
use crate::{PatchError, PatchScene, PatchSceneControl};
use kudelma_core::{KudelmaError, ModuleId};

/// The parameters of one copy of a stack that the same ones of the other
/// copies follow: those with a MIDI mapping, those that a Scene sets, and the
/// letter of each Scene (scene.md, In the engine, rule 6).
pub(super) fn led_parameters(inner: &Inner) -> Vec<(ModuleId, String)> {
    let letter = |id: ModuleId| {
        let module = inner.modules.iter().find(|module| module.id == id)?;
        let descriptor = module.module.descriptor;
        Some(descriptor.params.get(descriptor.role.scene_param()?)?.name.to_string())
    };
    let mapped = inner.midi.iter().map(|m| (ModuleId(m.target.0), m.target.1.clone()));
    mapped.chain(crate::scene::parameters(&inner.scenes, letter)).collect()
}

impl Lookup<'_> {
    /// The Scenes of this level with their controls on flat modules. One with
    /// nothing behind it, such as a control of an empty slot, takes no part.
    pub(super) fn scenes_of(&self, scenes: &[PatchScene]) -> Result<Vec<PatchScene>, PatchError> {
        let on_flat = |scene: &PatchScene| {
            let Some(Member::Module(module, _)) = self.members.get(&scene.module) else {
                return Err(KudelmaError::UnknownModule(ModuleId(scene.module)).into());
            };
            let mut controls = Vec::with_capacity(scene.controls.len());
            for control in &scene.controls {
                if let Some((target, param)) = self.param_of(&control.target)? {
                    controls.push(PatchSceneControl {
                        target: (target.0, param),
                        values: control.values.clone(),
                    });
                }
            }
            Ok(PatchScene {
                module: module.0,
                names: scene.names.clone(),
                controls,
            })
        };
        scenes.iter().map(on_flat).collect()
    }
}
