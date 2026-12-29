//! Scenes compiled into the operations the engine applies (scene.md, In the
//! engine, rule 1).

use super::*;
use crate::ParamRange;
use crate::scene::{MAX_SCENES, NO_SCENE_CELL, SCENE_PARAMS, SceneCurve, end_of, scene_key};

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
    /// Its place in the Scene's list.
    pub index: usize,
    /// The stored value of each scene, clamped to the selected range.
    pub values: [f32; MAX_SCENES],
    /// Its value at an end that is "Now".
    pub held: f32,
    /// The cell of [`Self::held`].
    pub held_cell: u32,
    /// Its value at each end of the bar.
    pub ends: [f32; 2],
    /// The same on the knob's travel.
    pub norms: [f32; 2],
    /// How far it was from the mix when a timed change started, on the knob's
    /// travel. It fades out over the change, so nothing jumps.
    pub offset: f32,
    /// Its own curve, or `None` to follow the module's.
    pub own: Option<SceneCurve>,
    /// The curve in use. It is set when the bar leaves an end, where all curves
    /// agree, so a new choice does not make the control jump.
    pub curve: SceneCurve,
}

impl SceneTarget {
    /// Looks up its value at each end of the bar.
    pub fn aim(&mut self, ends: [Option<usize>; 2], count: usize, spec: &ParamSpec) {
        self.ends = ends.map(|end| end.map_or(self.held, |scene| self.values[scene.min(count.saturating_sub(1))]));
        self.norms = self.ends.map(|value| spec.normalize(value));
    }

    /// Where the mix has it with the bar at `place`, on the knob's travel.
    ///
    /// Its offset is not in it.
    pub fn mix(&self, place: f32) -> f32 {
        let [from, to] = self.norms;
        from + (to - from) * self.curve.at(place)
    }
}

/// One Scene module, as the engine runs it.
pub(crate) struct SceneOp {
    pub id: ModuleId,
    pub slot: u32,
    /// The indices of the parameters it moves by itself, in the order of
    /// [`crate::SceneParams::all`].
    pub params: [u16; SCENE_PARAMS],
    /// Their values as the graph hears of them.
    pub own: [f32; SCENE_PARAMS],
    pub count: usize,
    /// True when an input has a cable or Position is modulated, so it is read
    /// on every grid point.
    pub cabled: bool,
    /// The fill of Position, or [`NO_FILL`].
    pub fill: u32,
    /// The Scenes in the other copies of a stacked sub-patch, by slot.
    pub followers: Vec<u32>,
    pub targets: Vec<SceneTarget>,
    /// The cells of its own parameters.
    pub cells: [u32; SCENE_PARAMS],
    /// The MIDI mappings on them, as indices into [`Schedule::midi_maps`].
    pub maps: [Option<u32>; SCENE_PARAMS],
    /// The scene at each end of the bar, or `None` for "Now".
    pub ends: [Option<usize>; 2],
    /// Where the bar was at the last step.
    pub place: f32,
    /// How much of a timed change's time is gone, or `None` while none runs.
    pub travel: Option<f32>,
    /// True once the curves of the targets are set.
    pub ready: bool,
    /// The sequence number of the last values of "Now" that it wrote, or 0.
    pub held_sequence: u32,
    /// The write of them that the graph held when this schedule was compiled.
    /// Set by the controller after compiling.
    pub held_synced: Option<u32>,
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
    let scenes: Vec<(ModuleId, crate::SceneParams, u32)> = graph
        .nodes
        .iter()
        .filter(|(id, _)| !followed.contains(id))
        .filter_map(|(&id, node)| Some((id, node.descriptor.role.scene_params()?, node.slot? as u32)))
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
    for (id, own, slot) in scenes {
        let list = graph.scenes.get(&id);
        let count = list.map_or(1, crate::SceneList::count);
        let values = own.all().map(|param| graph.nodes[&id].params[param]);
        let ends = [end_of(values[1]), end_of(values[3])];
        let targets = list
            .into_iter()
            .flat_map(|list| list.controls.iter().enumerate())
            .filter_map(|(at, control)| {
                let param = *index.get(&scene_key(control.target, control.param))?;
                let picked = &schedule.scene_params[param as usize];
                let spec = picked.mapper.spec();
                let mut values = [0.0; MAX_SCENES];
                for (value, stored) in values.iter_mut().zip(&control.values) {
                    // `set_scenes` refused a value that cannot be read.
                    *value = spec.clamp(spec.read_saved(stored).unwrap_or(spec.default));
                }
                let held = control.now.as_ref().and_then(|now| spec.read_saved(now).ok());
                let mut target = SceneTarget {
                    param,
                    index: at,
                    values,
                    held: held.map_or(picked.now, |held| spec.clamp(held)),
                    held_cell: NO_SCENE_CELL,
                    ends: [0.0; 2],
                    norms: [0.0; 2],
                    offset: 0.0,
                    own: control.curve,
                    curve: SceneCurve::Even,
                };
                target.aim(ends, count, spec);
                Some(target)
            })
            .collect();
        schedule.scenes.push(SceneOp {
            id,
            slot,
            params: own.all().map(|param| param as u16),
            own: values,
            count,
            cabled: graph.cables.keys().any(|to| to.module == id) || fills.contains_key(&(slot, own.position as u16)),
            fill: fills.get(&(slot, own.position as u16)).copied().unwrap_or(NO_FILL),
            followers: graph
                .midi_followers(id, own.scene)
                .iter()
                .filter_map(|(module, _)| Some(graph.nodes.get(module)?.slot? as u32))
                .collect(),
            targets,
            cells: [NO_SCENE_CELL; SCENE_PARAMS],
            maps: [None; SCENE_PARAMS],
            ends,
            place: values[2],
            travel: None,
            ready: false,
            held_sequence: 0,
            held_synced: None,
        });
    }
    for (i, map) in schedule.midi_maps.iter_mut().enumerate() {
        let on_it = |slot: u32, param: u16| slot == map.slot && param == map.param;
        let scene = schedule.scenes.iter().enumerate().find_map(|(scene, op)| {
            let own = op.params.iter().position(|&param| on_it(op.slot, param))?;
            Some((scene, own))
        });
        let picked = schedule.scene_params.iter().position(|p| on_it(p.slot, p.param));
        if let Some((scene, own)) = scene {
            schedule.scenes[scene].maps[own] = Some(i as u32);
        }
        if let Some(picked) = picked {
            schedule.scene_params[picked].map = Some(i as u32);
        }
        map.scene = scene.map(|(op, own)| (op as u32, own as u8));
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
