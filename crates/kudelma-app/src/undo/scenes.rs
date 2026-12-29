//! The Scenes in an undo step (`docs/design/scene.md`, Undo, files, and
//! copies).

use super::{Pair, Snapshot, Step, sides};
use kudelma_core::{Controller, Graph, KudelmaError, ModuleId, ParamSpec, SCENE_NEAR, SceneControl, SceneList};
use std::collections::{BTreeMap, BTreeSet};

/// The own parameters of a Scene before and after a press on a letter, or a
/// hand on its bar: each index with its value.
#[derive(Debug, Clone, Copy)]
pub(super) struct Moved {
    scene: ModuleId,
    before: [(usize, f32); 4],
    after: [(usize, f32); 4],
    /// The scene that waits after it for a cable to bring the bar to an end.
    asks: Option<usize>,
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

/// `list` without the values of the ends that are "Now". The engine sets them,
/// so a change of them alone is no edit.
fn stored(list: &SceneList) -> SceneList {
    let mut list = list.clone();
    for control in &mut list.controls {
        control.now = None;
    }
    list
}

/// The lists that differ in what the player stored.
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
        .filter(|(_, (old, new))| old.as_ref().map(stored) != new.as_ref().map(stored))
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
            let mut want = want.clone().unwrap_or_default();
            if step.moved_scene.is_none_or(|moved| moved.scene != ModuleId(id)) {
                // The values of "Now" are not the step's to set.
                let have = controller.graph().scenes(ModuleId(id));
                for control in &mut want.controls {
                    let same = have.into_iter().flat_map(|list| &list.controls);
                    control.now = (same.into_iter())
                        .find(|have| (have.target, have.param) == (control.target, control.param))
                        .map_or(control.now.take(), |have| have.now.clone());
                }
            }
            controller.set_scenes(ModuleId(id), want)?;
        }
    }
    // Setting the letter ends the morph, also when it is the same letter: a
    // press on the scene that is there brings the changed controls back.
    if let Some(moved) = step.moved_scene
        && controller.graph().node(moved.scene).is_some()
    {
        for (param, value) in if forward { moved.after } else { moved.before } {
            controller.set_param(moved.scene, param, value)?;
        }
        if let Some(scene) = moved.asks.filter(|_| forward) {
            controller.ask_scene(moved.scene, scene)?;
        }
    }
    Ok(())
}

impl Snapshot {
    /// True for a parameter that a Scene moves by itself: a control it holds,
    /// or its letter, its bar, or an end of it.
    pub(super) fn scene_moves(&self, module: u32, index: usize) -> bool {
        let own = |module: u32| self.modules.get(&module)?.descriptor.role.scene_params();
        own(module).is_some_and(|own| own.all().contains(&index))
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
        let own = graph.node(module).and_then(|node| node.descriptor.role.scene_params());
        let pressed = crate::scene_lists::bar::pressed(graph, module, scene);
        let (Some(own), Some(pressed)) = (own, pressed) else {
            return self;
        };
        for (param, value) in own.all().into_iter().zip(pressed.own) {
            set(module, param, value);
        }
        if let Some(list) = self.scenes.get_mut(&module.0).filter(|_| pressed.holds) {
            for control in &mut list.controls {
                let target = graph.node(control.target);
                control.now = target.and_then(|node| Some(node.spec(control.param)?.saved(node.params[control.param])));
            }
        }
        if !pressed.arrives {
            return self;
        }
        let mut set = |id: ModuleId, index: usize, value: f32| {
            let state = self.modules.get_mut(&id.0);
            if let Some(param) = state.and_then(|state| state.params.get_mut(index)) {
                *param = value;
            }
        };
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

    /// This patch, after a hand moved the bar of the Scene `scene`, with the
    /// values that the engine will give its controls. For a move that the
    /// engine has not heard of yet, such as a typed number: the step would
    /// otherwise lack them, and undo could not put them back.
    pub fn with_move(mut self, before: &Self, scene: ModuleId) -> Self {
        let (Some(was), Some(is), Some(list)) = (
            before.modules.get(&scene.0),
            self.modules.get(&scene.0),
            self.scenes.get(&scene.0),
        ) else {
            return self;
        };
        let Some(params) = was.descriptor.role.scene_params() else {
            return self;
        };
        // The parts that the engine has said so far, and the place before.
        let (from, place) = (was.params[params.position], is.params[params.position]);
        let mut own = params.all().map(|index| is.params[index]);
        own[2] = from;
        let shared = crate::scene_lists::curve_in(&is.params);
        let value = |patch: &Self, control: &SceneControl| {
            let module = patch.modules.get(&control.target.0)?;
            module.params.get(control.param).copied()
        };
        // Its value at an end, before the move holds other values as "Now".
        let at = |control: &SceneControl, end| crate::scene_lists::bar::value_at(control, &self.spec(control)?, end);
        let changed = |end| {
            let differs = |control| at(control, end).is_some_and(|stored| Some(stored) != value(before, control));
            list.controls.iter().any(differs)
        };
        let (own, step) = crate::scene_lists::bar::moved(own, list.count(), place, changed);
        let mut set: Vec<(ModuleId, usize, f32)> =
            params.all().into_iter().zip(own).map(|(p, v)| (scene, p, v)).collect();
        let mut held = Vec::with_capacity(list.controls.len());
        for control in &list.controls {
            let (Some(spec), Some(old), Some(now)) =
                (self.spec(control), value(before, control), value(&self, control))
            else {
                held.push(control.now.clone());
                continue;
            };
            let end = |side: usize| match step.hold {
                Some(hold) if hold == side => old,
                _ => at(control, step.ends[side]).unwrap_or(old),
            };
            let ends = [end(0), end(1)];
            held.push(step.hold.map_or_else(|| control.now.clone(), |_| Some(spec.saved(old))));
            let goes = if spec.options.integer {
                step.arrived.map(|side| ends[side])
            } else {
                let [a, b] = ends.map(|value| spec.normalize(value));
                let curve = control.curve.unwrap_or(shared);
                let mix = |place: f32| a + (b - a) * curve.at(place);
                // A turned control joins when the bar passes its value.
                let (low, high) = (mix(from).min(mix(place)), mix(from).max(mix(place)));
                let passed = (low - SCENE_NEAR..=high + SCENE_NEAR).contains(&spec.normalize(old));
                (step.left || now.to_bits() != old.to_bits() || passed).then(|| match place {
                    0.0 => ends[0],
                    1.0 => ends[1],
                    _ => spec.denormalize(mix(place)),
                })
            };
            set.extend(goes.map(|value| (control.target, control.param, value)));
        }
        for (module, index, value) in set {
            let state = self.modules.get_mut(&module.0);
            if let Some(param) = state.and_then(|state| state.params.get_mut(index)) {
                *param = value;
            }
        }
        if let Some(list) = self.scenes.get_mut(&scene.0) {
            for (control, now) in list.controls.iter_mut().zip(held) {
                control.now = now;
            }
        }
        self
    }

    /// What the parameter of `control` can be, in its selected range.
    fn spec(&self, control: &SceneControl) -> Option<ParamSpec> {
        let state = self.modules.get(&control.target.0)?;
        let spec = state.descriptor.spec_at(control.param, &state.params)?;
        Some(match state.ranges.get(control.param).copied().flatten() {
            Some(range) => spec.in_range(range),
            None => spec,
        })
    }
}

impl Step {
    /// Makes this the step of a press on a letter of the Scene `scene`, or of a
    /// hand on its bar, which was as in `before` and is as in `after`. `asks` is
    /// a scene that waits after it for a cable.
    pub fn mark_scene(&mut self, before: &Snapshot, after: &Snapshot, scene: ModuleId, asks: Option<usize>) {
        let own = |snapshot: &Snapshot| {
            let module = snapshot.modules.get(&scene.0)?;
            let own = module.descriptor.role.scene_params()?.all();
            Some(own.map(|param| (param, module.params[param])))
        };
        if let (Some(was), Some(is)) = (own(before), own(after)) {
            self.moved_scene = Some(Moved {
                scene,
                before: was,
                after: is,
                asks,
            });
            // Also when both are the same: a trigger can give "Now" other
            // values before the step is undone.
            let list = |snapshot: &Snapshot| snapshot.scenes.get(&scene.0).cloned();
            self.scenes.insert(scene.0, (list(before), list(after)));
        }
    }
}

#[cfg(test)]
mod tests;
