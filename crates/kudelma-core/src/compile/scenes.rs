//! Scenes compiled into the operations the engine applies (scene.md, In the
//! engine, rule 1).

use super::*;
use crate::ParamRange;
use crate::scene::{MAX_SCENES, NO_SCENE_CELL, SceneCurve, scene_key};

/// "No fill", for a place whose parameter is not modulated.
pub(crate) const NO_FILL: u32 = u32::MAX;
/// "No Scene", for a parameter that no Scene is moving.
pub(crate) const NO_SCENE: u32 = u32::MAX;

/// One place a value goes to: a parameter of one instance, and its fill.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ScenePlace {
    pub slot: u32,
    pub param: u16,
    /// Index into [`Schedule::fills`], or [`NO_FILL`].
    pub fill: u32,
}

/// One parameter that at least one Scene can set. Two Scenes with the same
/// control share it, so there is one record of its value and its owner.
pub(crate) struct SceneParam {
    /// [`scene_key`] of the parameter. [`Schedule::scene_params`] is sorted
    /// by it.
    pub key: u64,
    /// The first instance's slot and the parameter's index, for an edit.
    pub slot: u32,
    pub param: u16,
    /// Every instance that takes the value: voices, sides, and the same
    /// control in the other copies of a stacked sub-patch.
    pub places: Vec<ScenePlace>,
    /// Maps between the value and the knob's travel, in its selected range.
    pub mapper: ParamMapper,
    /// True for a choice, a switch, or a whole number: it changes when the
    /// scene arrives.
    pub stepped: bool,
    /// Its cell in the scene table. Set by the controller after compiling.
    pub cell: u32,
    /// Its MIDI mapping, as an index into [`Schedule::midi_maps`].
    pub map: Option<u32>,
    /// The base value now.
    pub now: f32,
    /// Index into [`Schedule::scenes`] of the Scene that moves it, or
    /// [`NO_SCENE`].
    pub owner: u32,
    /// True when a Scene was the last to set it, so a swap keeps the value.
    pub by_scene: bool,
    /// The sequence number of the last write to its cell.
    pub sequence: u32,
    /// The write the graph held when this schedule was compiled. Set by the
    /// controller after compiling.
    pub synced: Option<u32>,
}

/// One control of one Scene.
pub(crate) struct SceneTarget {
    /// Index into [`Schedule::scene_params`].
    pub param: u32,
    /// The stored value of each scene, clamped to the selected range.
    pub values: [f32; MAX_SCENES],
    /// Where the change started, on the knob's travel.
    pub from: f32,
    /// Where it ends, on the knob's travel.
    pub to: f32,
    /// Its own curve, or `None` to follow the module's.
    pub own: Option<SceneCurve>,
    /// The curve of the change that runs. It is set when the change starts, so
    /// a new choice does not make the control jump.
    pub curve: SceneCurve,
}

/// One Scene module, as the engine runs it.
pub(crate) struct SceneOp {
    pub id: ModuleId,
    pub slot: u32,
    /// The index of its Scene parameter.
    pub param: u16,
    pub count: usize,
    /// True when an input has a cable, so it is read on every grid point.
    pub cabled: bool,
    /// The Scenes in the other copies of a stacked sub-patch, by slot.
    pub followers: Vec<u32>,
    pub targets: Vec<SceneTarget>,
    /// The cell of its Scene parameter.
    pub cell: u32,
    /// The MIDI mapping on it, as an index into [`Schedule::midi_maps`].
    pub map: Option<u32>,
    /// The scene it goes to, or went to last.
    pub to: usize,
}

/// The index of a Scene module's Scene parameter, if `node` is one.
pub(crate) fn scene_param(node: &crate::Node) -> Option<usize> {
    node.descriptor.role.scene_param()
}

/// The span a MIDI control sweeps on a Scene's Scene parameter: the scenes
/// that exist (scene.md, Changing scene).
pub(super) fn scene_span(graph: &Graph, module: ModuleId, spec: ParamSpec) -> ParamSpec {
    let count = graph.scenes.get(&module).map_or(1, crate::SceneList::count);
    spec.in_range(ParamRange::new(0.0, count.saturating_sub(1) as f32))
}

/// Fills in the schedule's Scenes. Call it once the copies, the fills, and
/// the MIDI mappings are in it.
pub(super) fn compile_scenes(graph: &Graph, schedule: &mut Schedule) {
    let followed: BTreeSet<ModuleId> = graph
        .nodes
        .iter()
        .filter_map(|(&id, node)| Some(graph.midi_followers(id, scene_param(node)?)))
        .flatten()
        .map(|&(module, _)| module)
        .collect();
    let scenes: Vec<(ModuleId, usize, u32)> = graph
        .nodes
        .iter()
        .filter(|(id, _)| !followed.contains(id))
        .filter_map(|(&id, node)| Some((id, scene_param(node)?, node.slot? as u32)))
        .collect();
    if scenes.is_empty() {
        return;
    }
    let fills: BTreeMap<(u32, u16), u32> = schedule
        .fills
        .iter()
        .enumerate()
        .map(|(i, fill)| ((fill.slot, fill.param), i as u32))
        .collect();
    let mut params: BTreeMap<u64, SceneParam> = BTreeMap::new();
    for list in graph.scenes.values() {
        for control in &list.controls {
            let key = scene_key(control.target, control.param);
            if !params.contains_key(&key)
                && let Some(param) = compile_param(graph, schedule, &fills, control.target, control.param)
            {
                params.insert(key, param);
            }
        }
    }
    let index: BTreeMap<u64, u32> = params.keys().enumerate().map(|(i, &key)| (key, i as u32)).collect();
    schedule.scene_params = params.into_values().collect();
    for (id, param, slot) in scenes {
        let list = graph.scenes.get(&id);
        let targets = list
            .into_iter()
            .flat_map(|list| &list.controls)
            .filter_map(|control| {
                let param = *index.get(&scene_key(control.target, control.param))?;
                let spec = schedule.scene_params[param as usize].mapper.spec();
                let mut values = [0.0; MAX_SCENES];
                for (value, stored) in values.iter_mut().zip(&control.values) {
                    // `set_scenes` refused a value that cannot be read.
                    *value = spec.clamp(spec.read_saved(stored).unwrap_or(spec.default));
                }
                Some(SceneTarget {
                    param,
                    values,
                    from: 0.0,
                    to: 0.0,
                    own: control.curve,
                    curve: SceneCurve::Even,
                })
            })
            .collect();
        schedule.scenes.push(SceneOp {
            id,
            slot,
            param: param as u16,
            count: list.map_or(1, crate::SceneList::count),
            cabled: graph.cables.keys().any(|to| to.module == id),
            followers: graph
                .midi_followers(id, param)
                .iter()
                .filter_map(|(module, _)| Some(graph.nodes.get(module)?.slot? as u32))
                .collect(),
            targets,
            cell: NO_SCENE_CELL,
            map: None,
            to: 0,
        });
    }
    for (i, map) in schedule.midi_maps.iter_mut().enumerate() {
        let on_it = |slot: u32, param: u16| slot == map.slot && param == map.param;
        let scene = schedule.scenes.iter().position(|op| on_it(op.slot, op.param));
        let picked = schedule.scene_params.iter().position(|p| on_it(p.slot, p.param));
        if let Some(scene) = scene {
            schedule.scenes[scene].map = Some(i as u32);
        }
        if let Some(picked) = picked {
            schedule.scene_params[picked].map = Some(i as u32);
        }
        map.scene = scene.map(|op| op as u32);
        map.picked = picked.map(|param| param as u32);
    }
}

/// One picked parameter with every place its value goes to, or `None` for a
/// module this build does not have.
fn compile_param(
    graph: &Graph,
    schedule: &Schedule,
    fills: &BTreeMap<(u32, u16), u32>,
    target: ModuleId,
    param: usize,
) -> Option<SceneParam> {
    let node = graph.nodes.get(&target)?;
    let spec = node.spec(param)?;
    let slot = node.slot? as u32;
    let mut places = Vec::new();
    for &(module, param) in std::iter::once(&(target, param)).chain(graph.midi_followers(target, param)) {
        let Some(first) = graph.nodes.get(&module).and_then(|node| node.slot) else {
            continue;
        };
        let param = u16::try_from(param).ok()?;
        for slot in std::iter::once(first).chain(partners(&schedule.copies, first)) {
            let slot = slot as u32;
            places.push(ScenePlace {
                slot,
                param,
                fill: fills.get(&(slot, param)).copied().unwrap_or(NO_FILL),
            });
        }
    }
    Some(SceneParam {
        key: scene_key(target, param),
        slot,
        param: u16::try_from(param).ok()?,
        places,
        mapper: spec.mapper(),
        stepped: spec.options.integer || !spec.options.choices.is_empty(),
        cell: NO_SCENE_CELL,
        map: None,
        now: *node.params.get(param)?,
        owner: NO_SCENE,
        by_scene: false,
        sequence: 0,
        synced: None,
    })
}
