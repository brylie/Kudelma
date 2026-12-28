//! The engine's part of a Scene: it sets the controls of other modules
//! (ADR-0113, scene.md).
//!
//! The Scene module says when a change starts and how much of it is done. The
//! engine then writes the base values, to every place the compiler listed. It
//! splits a block only where a Scene has work ([`Engine::until_scene`]).

use super::*;
use crate::compile::{NO_FILL, NO_SCENE, SceneParam};
use crate::scene::{SceneDriver, SceneState, later};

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
            let step = driver.step(self.frame, &transport);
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
        let owner = index as u32;
        if let Some(scene) = step.start {
            op.to = scene.min(op.count.saturating_sub(1));
            for target in &mut op.targets {
                let param = &mut schedule.scene_params[target.param as usize];
                let spec = param.mapper.spec();
                target.from = spec.normalize(param.now);
                target.to = spec.normalize(target.values[op.to]);
                target.curve = target.own.unwrap_or(step.curve);
                // The Scene that started last has the control.
                param.owner = owner;
            }
        }
        if !step.arrived && step.travel.is_none() {
            return;
        }
        let travel = step.travel.unwrap_or(1.0);
        self.scene_sequence = self.scene_sequence.wrapping_add(1).max(1);
        let sequence = self.scene_sequence;
        let mut wrote = false;
        for target in &op.targets {
            let param = &mut schedule.scene_params[target.param as usize];
            if param.owner != owner {
                continue;
            }
            let value = if step.arrived {
                param.owner = NO_SCENE;
                target.values[op.to]
            } else if param.stepped || target.from == target.to {
                continue;
            } else {
                param
                    .mapper
                    .denormalize(target.from + (target.to - target.from) * target.curve.at(travel))
            };
            if value.to_bits() == param.now.to_bits() {
                continue;
            }
            write_places(&mut self.slots, &mut schedule.fills, param, value);
            param.by_scene = true;
            param.sequence = sequence;
            self.scene_table.write(param.cell, sequence, value);
            wrote = true;
            // A Pickup waits after a scene, as after an edit on screen.
            if let Some(map) = param.map {
                let map = &schedule.midi_maps[map as usize];
                let midi = &mut self.midi_states[map.control.index()];
                if midi.id == map.id {
                    midi.changed_elsewhere(&map.options, &map.spec, value);
                }
            }
        }
        if step.arrived {
            let there = state.there as f32;
            self.scene_table.write(op.cell, sequence, there);
            wrote = true;
            if let Some(map) = op.map {
                let map = &schedule.midi_maps[map as usize];
                let midi = &mut self.midi_states[map.control.index()];
                if midi.id == map.id && midi.value.to_bits() != there.to_bits() {
                    midi.changed_elsewhere(&map.options, &map.spec, there);
                }
            }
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
        if let Some(param) = self.schedule.scene_params.iter_mut().find(|param| param.cell == cell) {
            param.now = value;
            param.owner = NO_SCENE;
            param.by_scene = false;
        }
        // An edit on the letter itself, as undo makes, ends the morph. The
        // module has ended it, so the controls are free too.
        let schedule = &mut *self.schedule;
        if let Some(index) = schedule.scenes.iter().position(|op| op.cell == cell) {
            for param in &mut schedule.scene_params {
                if param.owner == index as u32 {
                    param.owner = NO_SCENE;
                }
            }
            let op = &schedule.scenes[index];
            if let Some(state) = scene_driver(&mut self.slots, op.slot).map(|driver| driver.state()) {
                show_followers(&mut self.slots, &op.followers, &state);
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

    /// A MIDI control on Scene `index` gave the letter `scene`. The letter in
    /// the graph is the scene that is there, so its cell says that again: the
    /// MIDI mapping reported the letter it asked for.
    pub(super) fn midi_scene(&mut self, index: u32, scene: usize, moved: bool) {
        let op = &self.schedule.scenes[index as usize];
        let Some(driver) = scene_driver(&mut self.slots, op.slot) else {
            return;
        };
        if moved {
            driver.ask(scene);
        }
        let there = driver.state().there as f32;
        self.scene_sequence = self.scene_sequence.wrapping_add(1).max(1);
        self.scene_table.write(op.cell, self.scene_sequence, there);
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
            self.scene_table
                .claim(op.cell, crate::scene::scene_key(op.id, usize::from(op.param)));
            if let Some(before) = old.scenes.iter().find(|before| before.id == op.id) {
                op.to = before.to.min(op.count.saturating_sub(1));
                for target in &mut op.targets {
                    let param = &mut schedule.scene_params[target.param as usize];
                    let key = param.key;
                    let was = before
                        .targets
                        .iter()
                        .find(|target| old.scene_params[target.param as usize].key == key);
                    match was {
                        Some(was) => (target.from, target.to, target.curve) = (was.from, was.to, was.curve),
                        // Picked during the change: it takes no part in it.
                        None if param.owner == index as u32 => param.owner = NO_SCENE,
                        None => {}
                    }
                }
            }
            if let Some(driver) = scene_driver(&mut self.slots, op.slot) {
                driver.set_count(op.count);
                let state = driver.state();
                show_followers(&mut self.slots, &op.followers, &state);
            }
        }
    }
}
