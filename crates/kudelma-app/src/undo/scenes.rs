//! The Scenes in an undo step (`docs/design/scene.md`, Undo, files, and
//! copies).

use super::{Pair, Snapshot, Step, sides};
use kudelma_core::{Controller, Graph, KudelmaError, ModuleId, SceneList};
use std::collections::{BTreeMap, BTreeSet};

/// The letter of a Scene before and after a press on it.
#[derive(Debug, Clone, Copy)]
pub(super) struct Letter {
    scene: ModuleId,
    param: usize,
    before: f32,
    after: f32,
}

/// What each Scene of `graph` stores, less those of `transient` modules. One
/// that is as it was when new is left out, so making its list and taking it
/// back is no change.
pub(super) fn of(graph: &Graph, transient: &BTreeSet<ModuleId>) -> BTreeMap<u32, SceneList> {
    graph
        .scene_lists()
        .filter(|(id, list)| !transient.contains(id) && **list != SceneList::default())
        .map(|(id, list)| (id.0, list.clone()))
        .collect()
}

/// The lists that differ.
pub(super) fn changes(
    before: &BTreeMap<u32, SceneList>,
    after: &BTreeMap<u32, SceneList>,
) -> BTreeMap<u32, Pair<SceneList>> {
    before
        .keys()
        .chain(after.keys())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .map(|id| (*id, (before.get(id).cloned(), after.get(id).cloned())))
        .filter(|(_, (old, new))| old != new)
        .collect()
}

/// The name of a step that changed only what a Scene stores. The command that
/// made it has a better one.
pub(super) fn name(step: &Step) -> Option<String> {
    let only = !step.scenes.is_empty()
        && step.modules.is_empty()
        && step.cables.is_empty()
        && step.assignments.is_empty()
        && step.midi.is_empty();
    only.then(|| "change Scene".to_string())
}

/// Gives each Scene the list of the step's side. Runs last, when every module
/// that a list names is there.
pub(super) fn apply(step: &Step, forward: bool, controller: &mut Controller) -> Result<(), KudelmaError> {
    for (&id, pair) in &step.scenes {
        let (_, want) = sides(pair, forward);
        // A Scene that the step takes away has no list to set.
        if controller.graph().node(ModuleId(id)).is_some() {
            controller.set_scenes(ModuleId(id), want.clone().unwrap_or_default())?;
        }
    }
    // Setting the letter ends the morph, also when it is the same letter: a
    // press on the scene that is there brings the changed controls back.
    if let Some(letter) = step.press
        && controller.graph().node(letter.scene).is_some()
    {
        let value = if forward { letter.after } else { letter.before };
        controller.set_param(letter.scene, letter.param, value)?;
    }
    Ok(())
}

impl Snapshot {
    /// True for a parameter that a Scene moves by itself: a control it holds,
    /// or its own letter.
    pub(super) fn scene_moves(&self, module: u32, index: usize) -> bool {
        let own = |module: u32| self.modules.get(&module)?.descriptor.role.scene_param();
        own(module) == Some(index)
            || self
                .scenes
                .values()
                .flat_map(|list| &list.controls)
                .any(|control| control.target == ModuleId(module) && control.param == index)
    }

    /// This patch as it will be once `scene` of the Scene `module` is there.
    /// A press on the letter records this, because the values themselves come
    /// later, one by one.
    pub fn with_scene(mut self, graph: &Graph, module: ModuleId, scene: usize) -> Self {
        let mut set = |id: ModuleId, index: usize, value: f32| {
            let state = self.modules.get_mut(&id.0);
            if let Some(param) = state.and_then(|state| state.params.get_mut(index)) {
                *param = value;
            }
        };
        let Some(letter) = graph.node(module).and_then(|node| node.descriptor.role.scene_param()) else {
            return self;
        };
        set(module, letter, scene as f32);
        for control in graph.scenes(module).into_iter().flat_map(|list| &list.controls) {
            let spec = graph.node(control.target).and_then(|node| node.spec(control.param));
            if let (Some(spec), Some(stored)) = (spec, control.values.get(scene))
                && let Ok(value) = spec.read_saved(stored)
            {
                set(control.target, control.param, spec.clamp(value));
            }
        }
        self
    }
}

impl Step {
    /// Makes this the step of a press on the letter of `to` in the Scene
    /// `scene`, which was as in `before`.
    pub fn mark_press(&mut self, before: &Snapshot, scene: ModuleId, to: usize) {
        let Some(module) = before.modules.get(&scene.0) else {
            return;
        };
        let param = module.descriptor.role.scene_param();
        self.press = param.and_then(|param| {
            Some(Letter {
                scene,
                param,
                before: *module.params.get(param)?,
                after: to as f32,
            })
        });
    }
}

#[cfg(test)]
mod tests;
