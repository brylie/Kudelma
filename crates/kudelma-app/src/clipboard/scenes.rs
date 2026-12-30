//! The Scenes in a copied group (`docs/design/scene.md`, Undo, files, and
//! copies): a control that is copied together with its Scene goes to the copy,
//! as an assignment does. Duplicate keeps the controls outside the group too.

use super::{Group, Source};
use kudelma_core::{Controller, Graph, ModuleId, SavedValue, SceneControl, SceneCurve, SceneList};
use kudelma_patch::{End, Hierarchy, ModulePath, PatchScene, PatchSceneControl};
use std::collections::BTreeMap;

/// What one copied Scene stores.
#[derive(Clone, Debug)]
pub(super) struct Copied {
    /// Its id in the group.
    module: u32,
    /// The name of each scene.
    names: Vec<String>,
    /// Its controls.
    controls: Vec<CopiedControl>,
}

/// One control of a copied Scene.
#[derive(Clone, Debug)]
struct CopiedControl {
    /// Where it is, inside the group or outside it.
    place: Source,
    /// Its value in each scene.
    values: Vec<SavedValue>,
    /// Its own curve.
    curve: Option<SceneCurve>,
    /// Its value at an end that is "Now".
    now: Option<SavedValue>,
}

/// The Scenes of a level that the group takes. `place` says where a control is, or `None` for one that the
/// group leaves out.
pub(super) fn from_level(scenes: &[PatchScene], place: &dyn Fn(&End) -> Option<Source>) -> Vec<Copied> {
    scenes
        .iter()
        .filter_map(|scene| {
            // Only a selected module is inside the group.
            let Some(Source::Inside(module, _)) = place(&(scene.module, String::new())) else {
                return None;
            };
            Some(Copied {
                module,
                names: scene.names.clone(),
                controls: scene
                    .controls
                    .iter()
                    .filter_map(|control| {
                        Some(CopiedControl {
                            place: place(&control.target)?,
                            values: control.values.clone(),
                            curve: control.own_curve().ok()?,
                            now: control.now.clone(),
                        })
                    })
                    .collect(),
            })
        })
        .collect()
}

/// The Scenes that patch text holds. A control on a module that the group
/// does not have, such as the Transport, is left out.
pub(super) fn from_patch(scenes: &[PatchScene], group: &Group) -> Result<Vec<Copied>, String> {
    scenes
        .iter()
        .filter(|scene| group.member(scene.module).is_some())
        .map(|scene| {
            let mut controls = Vec::with_capacity(scene.controls.len());
            for control in &scene.controls {
                let (id, name) = &control.target;
                if group.member(*id).is_none() {
                    continue;
                }
                if !group.has_param(*id, name) {
                    return Err(format!("{} has no parameter `{name}`", group.name_of(*id)?));
                }
                let curve = control.own_curve().map_err(|error| error.to_string())?;
                controls.push(CopiedControl {
                    place: Source::Inside(*id, name.clone()),
                    values: control.values.clone(),
                    curve,
                    now: control.now.clone(),
                });
            }
            Ok(Copied {
                module: scene.module,
                names: scene.names.clone(),
                controls,
            })
        })
        .collect()
}

/// The Scenes as patch text holds them, without the controls outside.
pub(super) fn to_patch(scenes: &[Copied]) -> Vec<PatchScene> {
    let inside = |control: &CopiedControl| match &control.place {
        Source::Inside(id, name) => Some(PatchSceneControl {
            target: (*id, name.clone()),
            values: control.values.clone(),
            curve: control.curve.map(|curve| curve.name().to_string()),
            now: control.now.clone(),
        }),
        Source::Outside(_) => None,
    };
    scenes
        .iter()
        .map(|scene| PatchScene {
            module: scene.module,
            names: scene.names.clone(),
            controls: scene.controls.iter().filter_map(inside).collect(),
        })
        .collect()
}

/// The flat parameter behind `name` of the tile `target`: a module's own, a
/// slot's by the role's name, or a sub-patch's by the exposed name.
pub(super) fn param_behind(
    graph: &Graph,
    hierarchy: &Hierarchy,
    target: ModuleId,
    name: &str,
) -> Option<(ModuleId, String)> {
    if graph.node(target).is_some() {
        return Some((target, name.to_string()));
    }
    if hierarchy.slot(target).is_some() {
        return hierarchy.slot_parameter(graph, target, name);
    }
    let index = hierarchy.exposed_index(target, name)?;
    let exposed = hierarchy.exposed_target(target, index)?;
    Some((exposed.module, exposed.param))
}

/// Gives each pasted Scene its list. `ids` has the new id of each tile of the
/// group, and `level` is where it goes.
pub(super) fn add(
    scenes: &[Copied],
    controller: &mut Controller,
    hierarchy: &Hierarchy,
    ids: &BTreeMap<u32, ModuleId>,
    level: &ModulePath,
) -> Result<(), String> {
    for scene in scenes {
        let mut controls: Vec<SceneControl> = Vec::with_capacity(scene.controls.len());
        for control in &scene.controls {
            let (Source::Inside(_, name) | Source::Outside((_, name))) = &control.place;
            let tile = match &control.place {
                Source::Inside(id, _) => ids.get(id).copied(),
                Source::Outside(end) => hierarchy.id_at(level, end.0),
            };
            let found = tile
                .and_then(|tile| param_behind(controller.graph(), hierarchy, tile, name))
                .and_then(|(module, param)| Some((module, controller.param_index(module, &param).ok()?)));
            // An empty slot has nothing behind its parameter.
            let Some((target, param)) = found else { continue };
            controls.push(SceneControl {
                target,
                param,
                values: control.values.clone(),
                curve: control.curve,
                now: control.now.clone(),
            });
        }
        let list = SceneList {
            names: scene.names.clone(),
            controls,
        };
        controller
            .set_scenes(ids[&scene.module], list)
            .map_err(|error| error.to_string())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
