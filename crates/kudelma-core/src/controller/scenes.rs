//! Scenes: one group of [`Controller`]'s methods.

use super::*;
use crate::compile::Schedule;
use crate::live::LiveCells;
use crate::scene::{NO_SCENE_CELL, SCENE_CELLS, SceneTable, end_of, later, now_key, scene_key};
use crate::{SceneControl, SceneList};

/// # Scenes
///
/// What each Scene module stores, and the values it sets
/// (`docs/design/scene.md`).
impl Controller {
    /// Replaces what a Scene module stores. Takes effect on the next
    /// [`Controller::commit`].
    ///
    /// Refuses a list that [`SceneList::check`] refuses, a control that MIDI
    /// learn could not map, a control of a Scene or of the Transport
    /// (scene.md, Choosing the controls), and a value that its
    /// control cannot have. A module that this build does not have keeps the
    /// list it is given, for the file.
    ///
    /// While an end of the bar is "Now", a control with no value for it gets
    /// the one that it has at present: it was just picked, and that must not
    /// change the sound.
    pub fn set_scenes(&mut self, module: ModuleId, mut list: SceneList) -> Result<(), KudelmaError> {
        let node = self.node(module)?;
        if node.descriptor.role.scene_param().is_none() && node.unknown.is_none() {
            return Err(KudelmaError::NotAScene(module));
        }
        list.check().map_err(KudelmaError::InvalidScenes)?;
        for control in &list.controls {
            self.check_scene_control(control.target, control.param)?;
            let node = self.node(control.target)?;
            if let Some(spec) = node.spec(control.param)
                && (control.values.iter().chain(&control.now)).any(|value| spec.read_saved(value).is_err())
            {
                return Err(KudelmaError::InvalidScenes(
                    "a Scene stores a value that its control cannot have",
                ));
            }
        }
        let node = self.node(module)?;
        let holds_now = (node.descriptor.role.scene_params())
            .is_some_and(|own| [own.from, own.to].iter().any(|&end| end_of(node.params[end]).is_none()));
        for control in list
            .controls
            .iter_mut()
            .filter(|control| holds_now && control.now.is_none())
        {
            let target = self.node(control.target)?;
            control.now = target
                .spec(control.param)
                .map(|spec| spec.saved(target.params[control.param]));
        }
        if self.graph.scenes.get(&module) != Some(&list) {
            self.graph.scenes.insert(module, list);
            self.mark_dirty();
        }
        Ok(())
    }

    /// Checks that a Scene may hold a control.
    pub fn check_scene_control(&self, target: ModuleId, param: usize) -> Result<(), KudelmaError> {
        self.check_target(target, param)?;
        let role = self.node(target)?.descriptor.role;
        if role.is_transport() {
            return Err(KudelmaError::InvalidScenes(
                "the controls of the Transport cannot be in a Scene",
            ));
        }
        if role.scene_param().is_some() {
            return Err(KudelmaError::InvalidScenes(
                "the controls of a Scene cannot be in a Scene",
            ));
        }
        Ok(())
    }

    /// Asks a Scene module for one of its scenes, as a press on its letter
    /// does. It starts when the module says. To put the letter somewhere without a
    /// change, set the module's Scene parameter.
    pub fn ask_scene(&mut self, module: ModuleId, scene: usize) -> Result<(), KudelmaError> {
        let node = self.node(module)?;
        if node.descriptor.role.scene_param().is_none() {
            return Err(KudelmaError::NotAScene(module));
        }
        match node.slot {
            Some(slot) if !self.slots.is_fresh(slot) => self.send(Command::AskScene { slot, scene }),
            // Not in the engine yet, so nothing plays that could change.
            _ => Ok(()),
        }
    }
}

impl Controller {
    /// Moves the bar of a Scene to `place`, as a hand on it does: the controls
    /// follow. To put the bar there and move no control, set the module's
    /// Position parameter. With a cable in Position, or with one scene, the bar
    /// stays, and [`Controller::sync_midi`] says so.
    pub fn move_scene(&mut self, module: ModuleId, place: f32) -> Result<(), KudelmaError> {
        let node = self.node(module)?;
        let Some(params) = node.descriptor.role.scene_params() else {
            return Err(KudelmaError::NotAScene(module));
        };
        let place = place.clamp(0.0, 1.0);
        match node.slot {
            Some(slot) if !self.slots.is_fresh(slot) => {
                if !self.send_edit(module, slot, params.position, place, true) {
                    return Err(KudelmaError::QueueFull);
                }
                let node = self.graph.nodes.get_mut(&module).expect("the module was found above");
                node.params[params.position] = place;
                Ok(())
            }
            // Nothing plays yet that could follow.
            _ => self.set_param(module, params.position, place).map(|_| ()),
        }
    }

    /// True while the last move of the bar of the Scene `module` is on its way
    /// to the engine, so the controls do not follow it yet. Call
    /// [`Controller::sync_midi`] first.
    pub fn scene_move_waits(&self, module: ModuleId) -> bool {
        let params = self
            .graph
            .node(module)
            .and_then(|node| node.descriptor.role.scene_params());
        params.is_some_and(|own| self.scenes.edits.contains_key(&scene_key(module, own.position)))
    }
}

/// What the controller knows about picked parameters beyond the graph: the
/// engine's table, which cell each one has, the last write it copied, and the
/// screen edits that the engine has not confirmed yet.
pub(super) struct SceneSync {
    table: Arc<SceneTable>,
    cells: LiveCells,
    /// The sequence number of the last write copied, by key.
    seen: BTreeMap<u64, u32>,
    /// The token of the latest edit on its way, by key.
    edits: BTreeMap<u64, u32>,
    /// The token the next edit gets. Never 0, which means none.
    next_edit: u32,
}

impl SceneSync {
    /// No Scenes yet, reading the engine's `table`.
    pub(super) fn new(table: Arc<SceneTable>) -> Self {
        Self {
            table,
            cells: LiveCells::new(SCENE_CELLS),
            seen: BTreeMap::new(),
            edits: BTreeMap::new(),
            next_edit: 1,
        }
    }

    /// The engine's table, for a watcher.
    pub(super) fn table(&self) -> Arc<SceneTable> {
        Arc::clone(&self.table)
    }

    /// The cell of a parameter that a Scene can set, and the token its next
    /// edit carries. Call [`Self::record_edit`] once the command is sent.
    pub(super) fn next_token(&self, module: ModuleId, param: usize) -> Option<(u32, u32)> {
        Some((self.cells.cell(scene_key(module, param))?, self.next_edit))
    }

    /// Notes that an edit was sent with the token of [`Self::next_token`].
    /// Until the engine confirms it, [`Self::sync`] leaves the graph's value
    /// alone, because every write so far came before it.
    pub(super) fn record_edit(&mut self, module: ModuleId, param: usize) {
        let key = scene_key(module, param);
        if self.cells.cell(key).is_some() {
            self.edits.insert(key, self.next_edit);
            self.next_edit = self.next_edit.wrapping_add(1).max(1);
        }
    }

    /// Gives each picked parameter of a new schedule its cell.
    pub(super) fn assign(&mut self, schedule: &mut Schedule) {
        let own = |op: &crate::compile::SceneOp| op.params.map(|param| scene_key(op.id, usize::from(param)));
        let keys: Vec<u64> = schedule
            .scene_params
            .iter()
            .map(|param| param.key)
            .chain(schedule.scenes.iter().flat_map(own))
            .chain((schedule.scenes.iter()).flat_map(|op| op.targets.iter().map(|target| now_key(op.id, target.index))))
            .collect();
        let (released, _) = self.cells.assign(&keys);
        for param in &mut schedule.scene_params {
            param.cell = self.cells.cell(param.key).unwrap_or(NO_SCENE_CELL);
            // With an edit on its way, every write so far is older than the
            // graph's value.
            param.synced = if self.edits.contains_key(&param.key) {
                self.table.read(param.cell, param.key).map(|write| write.sequence)
            } else {
                self.seen.get(&param.key).copied()
            };
        }
        for op in &mut schedule.scenes {
            op.cells = own(op).map(|key| self.cells.cell(key).unwrap_or(NO_SCENE_CELL));
            for target in &mut op.targets {
                let key = now_key(op.id, target.index);
                target.held_cell = self.cells.cell(key).unwrap_or(NO_SCENE_CELL);
            }
            // They are written together, and the first one last.
            op.held_synced = (op.targets.first())
                .and_then(|target| self.seen.get(&now_key(op.id, target.index)))
                .copied();
        }
        schedule.scene_release = released;
        self.seen.retain(|key, _| self.cells.cell(*key).is_some());
        self.edits.retain(|key, _| self.cells.cell(*key).is_some());
    }

    /// Copies the values that Scenes set into `graph`. `midi` lists the
    /// parameters that [`MidiSync::sync`] changed just now: for a picked one
    /// the cell says what came last, so it is copied again. Returns the
    /// parameters that changed.
    pub(super) fn sync(&mut self, graph: &mut Graph, midi: &[(ModuleId, usize)]) -> Vec<(ModuleId, usize)> {
        let mut changed = Vec::new();
        let picked = graph
            .scenes
            .values()
            .flat_map(|list| &list.controls)
            .map(|control| (control.target, control.param));
        let own = graph
            .nodes
            .iter()
            .filter_map(|(&id, node)| Some((id, node.descriptor.role.scene_params()?)))
            .flat_map(|(id, params)| params.all().map(|param| (id, param)));
        let params: BTreeSet<(ModuleId, usize)> = picked.chain(own).collect();
        for (module, param) in params {
            let key = scene_key(module, param);
            let Some(cell) = self.cells.cell(key) else {
                continue;
            };
            let Some(write) = self.table.read(cell, key) else {
                self.confirm(cell, key);
                continue;
            };
            let unseen = self.seen.get(&key) != Some(&write.sequence);
            if let Some(&token) = self.edits.get(&key) {
                match self.table.read_edit(cell, key) {
                    Some((applied, at)) if applied == token => {
                        self.edits.remove(&key);
                        // Only a write after the edit is news.
                        if !later(write.sequence, at) {
                            self.seen.insert(key, write.sequence);
                            continue;
                        }
                    }
                    // The edit is on its way, so the graph is newer.
                    _ => continue,
                }
            } else if !unseen && !midi.contains(&(module, param)) {
                continue;
            } else if !unseen
                && let Some((_, at)) = self.table.read_edit(cell, key)
                && later(at, write.sequence)
            {
                continue;
            }
            self.seen.insert(key, write.sequence);
            let followers = graph.midi_followers(module, param).to_vec();
            for (module, param) in std::iter::once((module, param)).chain(followers) {
                if let Some(value) = graph.nodes.get_mut(&module).and_then(|node| node.params.get_mut(param)) {
                    *value = write.value;
                }
            }
            changed.push((module, param));
        }
        self.sync_now(graph);
        changed
    }

    /// Copies the values of the ends that are "Now" into the lists of `graph`.
    fn sync_now(&mut self, graph: &mut Graph) {
        let nodes = &graph.nodes;
        for (&scene, list) in &mut graph.scenes {
            for (index, control) in list.controls.iter_mut().enumerate() {
                let key = now_key(scene, index);
                let Some(write) = self.cells.cell(key).and_then(|cell| self.table.read(cell, key)) else {
                    continue;
                };
                if self.seen.insert(key, write.sequence) == Some(write.sequence) {
                    continue;
                }
                if let Some(spec) = nodes.get(&control.target).and_then(|node| node.spec(control.param)) {
                    control.now = Some(spec.saved(write.value));
                }
            }
        }
    }

    /// Forgets an edit that the engine confirmed on a cell with no write.
    fn confirm(&mut self, cell: u32, key: u64) {
        if let Some((applied, _)) = self.table.read_edit(cell, key)
            && self.edits.get(&key) == Some(&applied)
        {
            self.edits.remove(&key);
        }
    }
}

/// Takes the controls of a removed module out of every Scene, and the
/// module's own list.
pub(super) fn forget_module(graph: &mut Graph, id: ModuleId) {
    graph.scenes.remove(&id);
    for list in graph.scenes.values_mut() {
        list.controls.retain(|control: &SceneControl| control.target != id);
    }
}
