//! The Scenes of a level on its flat modules (`docs/design/scene.md`, In the file).

use super::{Flat, Inner, Lookup, Member};
use crate::{PatchError, PatchMidiMapping, PatchScene, PatchSceneControl};
use kudelma_core::{Controller, KudelmaError, ModuleId, SceneControl, SceneList};

/// The parameters of one copy of a stack that the same ones of the other
/// copies follow: those with a MIDI mapping, those that a Scene sets, and the
/// parameters that each Scene moves by itself (scene.md, In the engine).
pub(super) fn led_parameters(inner: &Inner) -> Vec<(ModuleId, String)> {
    let own = |id: ModuleId| {
        let descriptor = (inner.modules.iter().find(|module| module.id == id)).map(|module| module.module.descriptor);
        let params = descriptor.and_then(|d| Some((d, d.role.scene_params()?.all())));
        params.map_or_else(Vec::new, |(d, own)| {
            own.map(|param| d.params[param].name.to_string()).to_vec()
        })
    };
    let mapped = inner.midi.iter().map(|m| (ModuleId(m.target.0), m.target.1.clone()));
    mapped.chain(crate::scene::parameters(&inner.scenes, own)).collect()
}

/// Makes the same parameters of every copy of a stack follow one with a MIDI
/// mapping, or one that a Scene of this level holds.
pub(super) fn follow_copies(inner: &mut Inner, midi: &[PatchMidiMapping], scenes: &[PatchScene]) {
    let mapped = midi
        .iter()
        .map(|mapping| (ModuleId(mapping.target.0), mapping.target.1.clone()));
    for target in mapped.chain(crate::scene::parameters(scenes, |_| Vec::new())) {
        if let Some(copies) = inner.copies.get(&target.0) {
            let list: Vec<(ModuleId, String)> = copies.iter().map(|(copy, _)| (*copy, target.1.clone())).collect();
            crate::scene::follow(&mut inner.followers, target, list);
        }
    }
}

impl Flat {
    /// Gives each Scene its list. Runs after the modules are added.
    pub(crate) fn add_scenes(
        &self,
        controller: &mut Controller,
        map: &dyn Fn(ModuleId) -> ModuleId,
    ) -> Result<(), PatchError> {
        for scene in &self.scenes {
            let mut controls = Vec::with_capacity(scene.controls.len());
            for control in &scene.controls {
                let target = map(ModuleId(control.target.0));
                controls.push(SceneControl {
                    target,
                    param: controller.param_index(target, &control.target.1)?,
                    values: control.values.clone(),
                    curve: control.own_curve()?,
                    now: control.now.clone(),
                });
            }
            let names = scene.names.clone();
            controller.set_scenes(map(ModuleId(scene.module)), SceneList { names, controls })?;
        }
        Ok(())
    }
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
                        curve: control.curve.clone(),
                        now: control.now.clone(),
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
