//! The engine's part of a Scene: it sets the controls of other modules
//! (ADR-0113, scene.md).
//!
//! The Scene module says where the bar is and what is at its ends. The engine
//! works out the value of each control at that place, and writes the base
//! values to every place the compiler listed. It splits a block only where a
//! Scene has work ([`Engine::until_scene`]).

use super::*;
use crate::compile::{NO_FILL, NO_SCENE, SceneOp, SceneParam, SceneTarget};
use crate::midi_map::MidiMapOp;
use crate::scene::{SCENE_NEAR as NEAR, SceneDoing, SceneDriver, SceneState, end_of, later};

/// The Scene module in `slot`, if there is one.
fn scene_driver(slots: &mut [Option<Box<dyn Module>>], slot: u32) -> Option<&mut dyn SceneDriver> {
    slots[slot as usize].as_mut().and_then(|module| module.scene())
}

/// Writes `value` to every place of a picked parameter.
fn write_places(slots: &mut [Option<Box<dyn Module>>], fills: &mut [ParamFill], param: &mut SceneParam, value: f32) {
    param.now = value;
    for place in &param.places {
        if let Some(module) = slots[place.slot as usize].as_mut() {
            module.set_param(usize::from(place.param), value);
        }
        if place.fill != NO_FILL {
            fills[place.fill as usize].set_base(value);
        }
    }
}

/// Tells the Scenes that follow another one where it is.
fn show_followers(slots: &mut [Option<Box<dyn Module>>], followers: &[u32], state: &SceneState) {
    for &slot in followers {
        if let Some(driver) = scene_driver(slots, slot) {
            driver.follow(state);
        }
    }
}

/// True when a control has another value than the bar at `place` gives it. A
/// choice has the value of the end `at`, and between the ends it has either.
fn differs(target: &SceneTarget, param: &SceneParam, place: f32, at: Option<usize>) -> bool {
    if param.stepped {
        return at.is_some_and(|side| param.now.to_bits() != target.ends[side].to_bits());
    }
    if place <= 0.0 || place >= 1.0 {
        return param.now.to_bits() != target.ends[usize::from(place >= 1.0)].to_bits();
    }
    (param.mapper.spec().normalize(param.now) - target.mix(place)).abs() > NEAR
}

/// The value of a control with the bar at `place`. `left` is the part of its
/// offset that is still there.
fn value_at(target: &SceneTarget, param: &SceneParam, place: f32, left: f32) -> f32 {
    let offset = target.offset * left;
    if offset == 0.0 {
        let [from, to] = target.ends;
        if place <= 0.0 || from.to_bits() == to.to_bits() {
            return from;
        }
        if place >= 1.0 {
            return to;
        }
    }
    param.mapper.denormalize((target.mix(place) + offset).clamp(0.0, 1.0))
}

/// Tells the mapping `map` that something else set its parameter, so a Pickup
/// waits, as after an edit on screen.
fn tell_map(maps: &[MidiMapOp], states: &mut [ControlState], map: Option<u32>, value: f32) {
    if let Some(map) = map.map(|map| &maps[map as usize]) {
        let midi = &mut states[map.control.index()];
        if midi.id == map.id && midi.value.to_bits() != value.to_bits() {
            midi.changed_elsewhere(&map.options, &map.spec, value);
        }
    }
}

/// Releases the controls that the Scene `owner` has and that no longer have the
/// value of the place of the bar: an edit came between. They join again when
/// the bar passes their value.
fn let_go(op: &mut SceneOp, params: &mut [SceneParam], owner: u32) {
    for target in &mut op.targets {
        let param = &mut params[target.param as usize];
        target.offset = 0.0;
        if param.owner == owner && differs(target, param, op.place, None) {
            param.owner = NO_SCENE;
        }
    }
}

/// The value that a step gives a control, or `None` when it leaves it alone.
/// `from` is where the bar was before. A control that was turned joins again
/// when the bar passes its value, but not in a timed change (scene.md, Changing
/// scene, rule 10).
fn moved_to(
    target: &SceneTarget,
    param: &mut SceneParam,
    owner: u32,
    from: f32,
    step: &crate::SceneStep,
) -> Option<f32> {
    let free = param.owner == NO_SCENE && step.travel.is_none();
    if param.stepped {
        let side = step.arrived?;
        if free {
            param.owner = owner;
        }
        return (param.owner == owner).then_some(target.ends[side]);
    }
    if free && from.to_bits() != step.place.to_bits() {
        let now = param.mapper.spec().normalize(param.now);
        let (a, b) = (target.mix(from), target.mix(step.place));
        if now >= a.min(b) - NEAR && now <= a.max(b) + NEAR {
            param.owner = owner;
        }
    }
    let left = step.travel.map_or(0.0, |travel| 1.0 - target.curve.at(travel));
    (param.owner == owner).then(|| value_at(target, param, step.place, left))
}

/// Takes the bar of a Scene over from the schedule before: `(scene, parameters,
/// index)` now, and `(scene, parameters)` before. Values of "Now" that the
/// graph has not heard of are written again, because the list can have another
/// order.
fn go_on(
    (op, params, owner): (&mut SceneOp, &mut [SceneParam], u32),
    (before, old): (&SceneOp, &[SceneParam]),
    (table, sequence): (&crate::scene::SceneTable, u32),
) {
    (op.own, op.ends, op.place) = (before.own, before.ends, before.place);
    (op.travel, op.ready, op.held_sequence) = (before.travel, before.ready, before.held_sequence);
    let newer = before.held_sequence != 0 && (op.held_synced).is_none_or(|synced| later(before.held_sequence, synced));
    if newer {
        op.held_sequence = sequence;
    }
    for target in op.targets.iter_mut().rev() {
        let param = &mut params[target.param as usize];
        let was = (before.targets.iter()).find(|was| old[was.param as usize].key == param.key);
        if let Some(was) = was {
            (target.offset, target.curve) = (was.offset, was.curve);
            if newer {
                target.held = was.held;
            }
        } else {
            target.curve = target.own.unwrap_or_default();
            // Picked during a change: it takes no part in it.
            if param.owner == owner {
                param.owner = NO_SCENE;
            }
        }
        if newer {
            table.write(target.held_cell, sequence, target.held);
        }
        target.aim(op.ends, op.count, param.mapper.spec());
        // The list has other values now, so the mix would jump.
        let stored = was.is_none_or(|was| was.ends.map(f32::to_bits) != target.ends.map(f32::to_bits));
        if stored && param.owner == owner && !param.stepped {
            let far = param.mapper.spec().normalize(param.now) - target.mix(op.place);
            let left = op.travel.map_or(0.0, |travel| 1.0 - target.curve.at(travel));
            if far.abs() <= NEAR {
                target.offset = 0.0;
            } else if left > NEAR {
                // A timed change takes it there from where it is.
                target.offset = far / left;
            } else {
                param.owner = NO_SCENE;
            }
        }
    }
}

impl Engine {
    /// Runs every Scene that has work at this frame.
    pub(super) fn run_scenes(&mut self) {
        if self.schedule.scenes.is_empty() || !self.frame.is_multiple_of(TRANSPORT_GRID as u64) {
            return;
        }
        let transport = self.transport.info(self.frame);
        for index in 0..self.schedule.scenes.len() {
            let op = &self.schedule.scenes[index];
            let Some(driver) = scene_driver(&mut self.slots, op.slot) else {
                continue;
            };
            if driver.wake(self.frame, &transport, op.cabled) != Some(self.frame) {
                continue;
            }
            let at = driver.state().at;
            let params = &self.schedule.scene_params;
            let changed = at.is_some()
                && (op.targets.iter()).any(|target| differs(target, &params[target.param as usize], op.place, at));
            let step = driver.step(self.frame, &transport, changed);
            let state = driver.state();
            show_followers(&mut self.slots, &op.followers, &state);
            self.apply_scene(index, step, &state);
        }
    }

    /// The frames from here to the next grid point where a Scene has work, at
    /// most `n`. A block ends there (scene.md, In the engine).
    pub(super) fn until_scene(&mut self, mut n: usize) -> usize {
        if self.schedule.scenes.is_empty() {
            return n;
        }
        let transport = self.transport.info(self.frame).later(1);
        for op in &self.schedule.scenes {
            if let Some(wake) = scene_driver(&mut self.slots, op.slot)
                .and_then(|driver| driver.wake(self.frame + 1, &transport, op.cabled))
            {
                n = n.min((wake - self.frame).min(n as u64) as usize);
            }
        }
        n
    }

    /// Does what one Scene asked for at this grid point.
    fn apply_scene(&mut self, index: usize, step: crate::SceneStep, state: &SceneState) {
        let schedule = &mut *self.schedule;
        let op = &mut schedule.scenes[index];
        let params = &mut schedule.scene_params;
        let owner = index as u32;
        let sequence = self.scene_sequence.wrapping_add(1).max(1);
        self.scene_sequence = sequence;
        if step.hold.is_some() {
            op.held_sequence = sequence;
            // The first one is written last, so a reader that has it has all.
            for target in op.targets.iter_mut().rev() {
                target.held = params[target.param as usize].now;
                self.scene_table.write(target.held_cell, sequence, target.held);
            }
        }
        if step.hold.is_some() || op.ends != step.ends {
            op.ends = step.ends;
            for target in &mut op.targets {
                target.aim(op.ends, op.count, params[target.param as usize].mapper.spec());
            }
        }
        let leaves = step.start.is_some() || step.left;
        if leaves || !op.ready {
            op.ready = true;
            for target in &mut op.targets {
                target.curve = target.own.unwrap_or(step.curve);
            }
        }
        if leaves {
            for target in &mut op.targets {
                let param = &mut params[target.param as usize];
                // The Scene that started last has the control.
                param.owner = owner;
                let far = step.start.map_or(0.0, |place| {
                    param.mapper.spec().normalize(param.now) - target.mix(place)
                });
                target.offset = if far.abs() > NEAR { far } else { 0.0 };
            }
        } else if op.travel.is_some() && step.travel.is_none() {
            // A hand took the bar. A control that was on its way to the mix
            // stays, and joins when the bar passes it.
            for target in &mut op.targets {
                let param = &mut params[target.param as usize];
                if std::mem::take(&mut target.offset) != 0.0 && param.owner == owner {
                    param.owner = NO_SCENE;
                }
            }
        }
        let from = std::mem::replace(&mut op.place, step.place);
        op.travel = step.travel.filter(|&travel| travel < 1.0);
        let mut wrote = false;
        if step.placed {
            let_go(op, params, owner);
        } else {
            for target in &op.targets {
                let param = &mut params[target.param as usize];
                let Some(value) = moved_to(target, param, owner, from, &step) else {
                    continue;
                };
                if value.to_bits() == param.now.to_bits() {
                    continue;
                }
                write_places(&mut self.slots, &mut schedule.fills, param, value);
                param.by_scene = true;
                param.sequence = sequence;
                self.scene_table.write(param.cell, sequence, value);
                wrote = true;
                tell_map(&schedule.midi_maps, &mut self.midi_states, param.map, value);
            }
        }
        for (own, value) in state.own().into_iter().enumerate() {
            if op.own[own].to_bits() == value.to_bits() {
                continue;
            }
            op.own[own] = value;
            self.scene_table.write(op.cells[own], sequence, value);
            wrote = true;
            tell_map(&schedule.midi_maps, &mut self.midi_states, op.maps[own], value);
        }
        if op.fill != NO_FILL && schedule.fills[op.fill as usize].base.to_bits() != state.base.to_bits() {
            schedule.fills[op.fill as usize].set_base(state.base);
        }
        if wrote {
            self.feedback_sequence = self.feedback_sequence.wrapping_add(1);
            self.midi_feedback.publish(self.feedback_sequence);
        }
    }

    /// A MIDI control set picked parameter `index` to `value`: it leaves the
    /// morph (scene.md, Changing scene).
    pub(super) fn scene_param_set(&mut self, index: u32, value: f32) {
        let param = &mut self.schedule.scene_params[index as usize];
        param.now = value;
        param.owner = NO_SCENE;
        param.by_scene = false;
        self.scene_sequence = self.scene_sequence.wrapping_add(1).max(1);
        param.sequence = self.scene_sequence;
        self.scene_table.write(param.cell, self.scene_sequence, value);
    }

    /// A screen edit with `token` set the parameter in `cell`: it leaves the
    /// morph (scene.md, Changing scene).
    pub(super) fn scene_param_edited(&mut self, cell: u32, token: u32, value: f32) {
        let schedule = &mut *self.schedule;
        if let Some(param) = schedule.scene_params.iter_mut().find(|param| param.cell == cell) {
            param.now = value;
            param.owner = NO_SCENE;
            param.by_scene = false;
        }
        // The letter, the ends, or the bar. The module has it already.
        for op in &mut schedule.scenes {
            if let Some(own) = op.cells.iter().position(|&own| own == cell) {
                op.own[own] = value;
                if let Some(state) = scene_driver(&mut self.slots, op.slot).map(|driver| driver.state()) {
                    show_followers(&mut self.slots, &op.followers, &state);
                }
                break;
            }
        }
        self.scene_sequence = self.scene_sequence.wrapping_add(1).max(1);
        self.scene_table.write_edit(cell, self.scene_sequence, token);
    }

    /// A press on a letter.
    pub(super) fn ask_scene(&mut self, slot: usize, scene: usize) {
        if let Some(driver) = scene_driver(&mut self.slots, slot as u32) {
            driver.ask(scene);
        }
    }

    /// A hand moves the bar of the Scene in `slot`, whose Position parameter is
    /// `index`.
    pub(super) fn hold_scene(&mut self, slot: usize, index: usize, place: f32) {
        if let Some(driver) = scene_driver(&mut self.slots, slot as u32) {
            driver.hold(place);
            let base = driver.state().base;
            let schedule = &mut *self.schedule;
            for fill in &mut schedule.fills {
                if fill.slot as usize == slot && usize::from(fill.param) == index {
                    fill.set_base(base);
                }
            }
        }
    }

    /// A MIDI control on parameter `own` of Scene `index`, in the order of
    /// [`crate::SceneParams::all`], gave `value`. The graph has the scene that
    /// is there and the place of the bar, so the cell says that again: the
    /// mapping reported what it asked for.
    pub(super) fn midi_scene(&mut self, index: u32, own: u8, value: f32, moved: bool) {
        let op = &self.schedule.scenes[index as usize];
        let (slot, own) = (op.slot, usize::from(own));
        let position = usize::from(op.params[2]);
        if moved {
            if own == 2 {
                self.hold_scene(slot as usize, position, value);
            } else if let Some(driver) = scene_driver(&mut self.slots, slot) {
                match own {
                    0 => driver.ask(value as usize),
                    _ => driver.choose(own / 2, end_of(value)),
                }
            }
        }
        let Some(state) = scene_driver(&mut self.slots, slot).map(|driver| driver.state()) else {
            return;
        };
        let schedule = &mut *self.schedule;
        let op = &mut schedule.scenes[index as usize];
        op.own[own] = state.own()[own];
        // An end that is part of the mix takes no scene, so a Pickup waits for
        // the one that is there. One that has only passed a scene that the end
        // leaves out goes on: its next scene can be taken.
        let far =
            state.count > 1 && state.doing != SceneDoing::Morphs && state.at.is_some_and(|at| 2 * (1 - at) + 1 == own);
        if own % 2 == 1 && !far {
            tell_map(&schedule.midi_maps, &mut self.midi_states, op.maps[own], op.own[own]);
        }
        self.scene_sequence = self.scene_sequence.wrapping_add(1).max(1);
        self.scene_table.write(op.cells[own], self.scene_sequence, op.own[own]);
    }

    /// After a swap, goes on with the changes that were running in `old`, and
    /// sets again every value that a Scene set after the new schedule was
    /// compiled (scene.md, In the engine). Runs after the MIDI
    /// mappings are in step, because a Scene's value is newer than what those
    /// find in the compiled schedule.
    pub(super) fn take_scenes_from(&mut self, old: &Schedule) {
        let schedule = &mut *self.schedule;
        for &cell in &schedule.scene_release {
            self.scene_table.release(cell);
        }
        let moved = |owner: u32, scenes: &[crate::compile::SceneOp]| {
            let id = old.scenes.get(owner as usize)?.id;
            scenes.iter().position(|op| op.id == id).map(|index| index as u32)
        };
        for param in &mut schedule.scene_params {
            self.scene_table.claim(param.cell, param.key);
            let Ok(before) = old.scene_params.binary_search_by_key(&param.key, |param| param.key) else {
                continue;
            };
            let before = &old.scene_params[before];
            param.owner = moved(before.owner, &schedule.scenes).unwrap_or(NO_SCENE);
            param.sequence = before.sequence;
            param.by_scene = before.by_scene;
            // The graph this schedule was compiled from had every write up to
            // `synced`. Only a later one is missing from it.
            if before.by_scene && param.synced.is_none_or(|synced| later(before.sequence, synced)) {
                let value = param.mapper.spec().clamp(before.now);
                write_places(&mut self.slots, &mut schedule.fills, param, value);
            }
        }
        for (index, op) in schedule.scenes.iter_mut().enumerate() {
            for (cell, param) in op.cells.into_iter().zip(op.params) {
                self.scene_table
                    .claim(cell, crate::scene::scene_key(op.id, usize::from(param)));
            }
            for target in &op.targets {
                self.scene_table
                    .claim(target.held_cell, crate::scene::now_key(op.id, target.index));
            }
            if let Some(before) = old.scenes.iter().find(|before| before.id == op.id) {
                self.scene_sequence = self.scene_sequence.wrapping_add(1).max(1);
                go_on(
                    (op, &mut schedule.scene_params, index as u32),
                    (before, &old.scene_params),
                    (&self.scene_table, self.scene_sequence),
                );
            }
            if let Some(driver) = scene_driver(&mut self.slots, op.slot) {
                driver.set_count(op.count);
                let state = driver.state();
                show_followers(&mut self.slots, &op.followers, &state);
            }
        }
    }
}
