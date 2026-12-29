//! What a Scene module stores, in a patch file (`docs/design/scene.md`, In the file).
//!
//! The list stands beside the MIDI mappings on each level, because it names
//! other modules of the level, as a mapping does.

use crate::hierarchy::Hierarchy;
use crate::{ModulePath, PatchError};
use kudelma_core::{Controller, Graph, KudelmaError, ModuleId, SavedValue, SceneControl, SceneCurve, SceneList};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// The scenes and the picked controls of one Scene module.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PatchScene {
    /// The Scene module's ID.
    pub module: u32,
    /// The name of each scene, in order. An empty one is called by its letter.
    pub names: Vec<String>,
    /// The controls, in the order they were picked.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub controls: Vec<PatchSceneControl>,
}

/// One control of a Scene in a patch file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PatchSceneControl {
    /// The control, as `(module id, parameter name)`.
    pub target: (u32, String),
    /// Its value in each scene. A choice is saved by its name (ADR-0092).
    #[serde(with = "crate::saved_values::list")]
    pub values: Vec<SavedValue>,
    /// The name of its own curve, one of [`SceneCurve::NAMES`]. Left out when it
    /// follows the module's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub curve: Option<String>,
    /// Its value at an end of the bar that is "Now". Left out when neither is.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::saved_values::optional"
    )]
    pub now: Option<SavedValue>,
}

impl PatchSceneControl {
    /// Its own curve, or an error for a name that is none.
    pub fn own_curve(&self) -> Result<Option<SceneCurve>, PatchError> {
        let Some(name) = &self.curve else { return Ok(None) };
        SceneCurve::from_name(name)
            .map(Some)
            .ok_or_else(|| PatchError::UnknownCurve(name.clone()))
    }
}

/// Which parameters follow which, as [`Flat::followers`] holds them.
type FollowerNames = BTreeMap<(ModuleId, String), Vec<(ModuleId, String)>>;

/// Adds `list` to what follows `base`, each once: a control can have a MIDI
/// mapping and a place in a Scene.
pub(crate) fn follow(followers: &mut FollowerNames, base: (ModuleId, String), list: Vec<(ModuleId, String)>) {
    let known = followers.entry(base).or_default();
    for one in list {
        if !known.contains(&one) {
            known.push(one);
        }
    }
}

/// Refuses two lists for one Scene. The controller would quietly keep the
/// last one, which hides the mistake.
pub(crate) fn check(scenes: &[PatchScene]) -> Result<(), PatchError> {
    let mut seen = BTreeSet::new();
    if scenes.iter().all(|scene| seen.insert(scene.module)) {
        Ok(())
    } else {
        Err(KudelmaError::InvalidScenes("a Scene has two lists in the file").into())
    }
}

/// Every parameter whose value the Scenes of a flat level set or show: the
/// picked controls, and the parameters that `own` gives for each Scene, which
/// it moves by itself.
pub(crate) fn parameters(scenes: &[PatchScene], own: impl Fn(ModuleId) -> Vec<String>) -> Vec<(ModuleId, String)> {
    let mut all = Vec::new();
    for scene in scenes {
        let id = ModuleId(scene.module);
        // A placeholder has no parameters of a Scene, and its place in the list
        // stays the same in every copy because all copies lack it.
        all.extend(own(id).into_iter().map(|name| (id, name)));
        all.extend(
            scene
                .controls
                .iter()
                .map(|c| (ModuleId(c.target.0), c.target.1.clone())),
        );
    }
    all
}

/// A control that leaves one module for another, or for nothing.
pub(crate) type Moved = ((ModuleId, usize), Option<(ModuleId, usize)>);

/// The controls that a Scene holds and `leaves` picks out, each once.
pub(crate) fn held_controls(graph: &Graph, leaves: impl Fn(ModuleId) -> bool) -> BTreeSet<(ModuleId, usize)> {
    graph
        .scene_lists()
        .flat_map(|(_, list)| &list.controls)
        .filter(|control| leaves(control.target))
        .map(|control| (control.target, control.param))
        .collect()
}

/// Moves controls in every Scene, as a slot does when its part changes. One
/// that has no new place, or whose new place cannot have the stored values,
/// is taken out. Returns those.
pub(crate) fn move_controls(
    controller: &mut Controller,
    moved: &[Moved],
) -> Result<Vec<(ModuleId, usize)>, PatchError> {
    let mut gone = BTreeSet::new();
    let lists: Vec<(ModuleId, SceneList)> = controller
        .graph()
        .scene_lists()
        .map(|(id, list)| (id, list.clone()))
        .collect();
    for (scene, mut list) in lists {
        let before = list.clone();
        let mut kept: Vec<SceneControl> = Vec::with_capacity(list.controls.len());
        for mut control in std::mem::take(&mut list.controls) {
            let old = (control.target, control.param);
            if let Some((_, to)) = moved.iter().find(|(from, _)| *from == old) {
                let fits = |&(target, param): &(ModuleId, usize)| {
                    let spec = controller.graph().node(target).and_then(|node| node.spec(param));
                    controller.check_scene_control(target, param).is_ok()
                        && spec.is_none_or(|spec| control.values.iter().all(|value| spec.read_saved(value).is_ok()))
                        && !kept.iter().any(|other| (other.target, other.param) == (target, param))
                };
                let Some((target, param)) = to.filter(fits) else {
                    gone.insert(old);
                    continue;
                };
                (control.target, control.param) = (target, param);
            }
            kept.push(control);
        }
        list.controls = kept;
        if list != before {
            controller.set_scenes(scene, list)?;
        }
    }
    Ok(gone.into_iter().collect())
}

/// True when an end of the bar of the Scene `id` is "Now", or when this build
/// does not have the module and so cannot know.
fn holds_now(graph: &Graph, id: ModuleId) -> bool {
    graph.node(id).is_some_and(|node| {
        let ends = node.descriptor.role.scene_params().map(|own| [own.from, own.to]);
        ends.is_none_or(|ends| ends.iter().any(|&end| node.params.get(end) == Some(&0.0)))
    })
}

impl Hierarchy {
    /// The lists of the graph's Scenes as a file writes them, each with its
    /// level. A Scene as it is when new is left out, so it writes nothing.
    pub(crate) fn shown_scenes<'a>(
        &'a self,
        graph: &'a Graph,
        skip: &'a BTreeSet<ModuleId>,
    ) -> impl Iterator<Item = (ModulePath, PatchScene)> + 'a {
        graph
            .scene_lists()
            .filter(|(id, list)| !skip.contains(id) && **list != SceneList::default())
            .map(|(id, list)| {
                let path = self.path_of(id);
                let level = path.parent().unwrap_or_else(ModulePath::root);
                let held = holds_now(graph, id);
                let controls = list
                    .controls
                    .iter()
                    .filter_map(|control| {
                        Some(PatchSceneControl {
                            target: self.shown_control(graph, &level, control.target, control.param, skip)?,
                            values: control.values.clone(),
                            curve: control.curve.map(|curve| curve.name().to_string()),
                            now: control.now.clone().filter(|_| held),
                        })
                    })
                    .collect();
                let names = list.names.clone();
                let scene = PatchScene {
                    module: path.last(),
                    names,
                    controls,
                };
                (level, scene)
            })
    }
}

#[cfg(test)]
mod tests;
