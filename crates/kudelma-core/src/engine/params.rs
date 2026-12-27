//! How a parameter's base value reaches the modules: from a screen edit, and
//! from a MIDI mapping (`docs/design/midi-learn.md`).
//!
//! This is audio-thread code, so the real-time rules of the engine hold here
//! too.

use super::{Engine, MappedControl};
use crate::compile::{ParamFill, partners};
use crate::midi_map::{ControlOutcome, ControlState, MidiControl, MidiMapOp, MidiMode, later};
use crate::module::Module;

impl Engine {
    /// Applies one screen edit, and tells what else sets the parameter: its
    /// MIDI mapping, and the Scene that moves it.
    pub(super) fn apply_edit(
        &mut self,
        slot: usize,
        index: usize,
        value: f32,
        edit: Option<(MidiControl, u32)>,
        scene: Option<(u32, u32)>,
    ) {
        set_base(
            &mut self.slots,
            &mut self.schedule.fills,
            &self.schedule.copies,
            slot,
            index,
            value,
        );
        if let Some((cell, token)) = scene {
            self.scene_param_edited(cell, token, value);
        }
        let Some((control, token)) = edit else {
            return;
        };
        // The mapping on it starts again from this value. Its id tells an
        // edit on a mapping learned just now, and not in this schedule yet,
        // from one that plays.
        let maps = &self.schedule.midi_maps;
        let start = maps.partition_point(|map| map.control < control);
        if let Some(map) = maps[start..]
            .first()
            .filter(|map| map.control == control && map.slot as usize == slot && usize::from(map.param) == index)
        {
            let state = &mut self.midi_states[control.index()];
            if state.id == map.id {
                state.changed_elsewhere(&map.options, &map.spec, value);
            }
        }
        self.feedback_sequence = self.feedback_sequence.wrapping_add(1);
        self.midi_feedback.write_edit(control, token, self.feedback_sequence);
    }

    /// Applies the mapped value before rendering its grid frame.
    pub(super) fn apply_mapped_control(&mut self, MappedControl { control, value, .. }: MappedControl) {
        let maps = &self.schedule.midi_maps;
        let start = maps.partition_point(|map| map.control < control);
        // At most one mapping has the control, so the loop ends after it.
        let mut asked = None;
        for map in maps[start..].iter().take_while(|map| map.control == control) {
            let before = self.midi_states[control.index()].value;
            match self.midi_states[control.index()].control_change(&map.options, &map.spec, value) {
                ControlOutcome::Set(base) => {
                    if map.scene.is_none() {
                        set_mapped(
                            &mut self.slots,
                            &mut self.schedule.fills,
                            &self.schedule.copies,
                            map,
                            base,
                        );
                    }
                    asked = Some((map.scene, map.picked, base, before.to_bits() != base.to_bits()));
                    self.feedback_sequence = self.feedback_sequence.wrapping_add(1);
                    self.midi_feedback
                        .write(control, map.id, self.feedback_sequence, value, base);
                }
                ControlOutcome::Waiting => {
                    self.feedback_sequence = self.feedback_sequence.wrapping_add(1);
                    self.midi_feedback
                        .write_waiting(control, map.id, self.feedback_sequence, value);
                }
                ControlOutcome::Nothing => {}
            }
        }
        match asked {
            // A control on a Scene asks for a scene when the letter changes
            // (scene.md, Changing scene, rule 15).
            Some((Some(op), _, value, moved)) => self.midi_scene(op, value as usize, moved),
            Some((None, Some(param), value, _)) => self.scene_param_set(param, value),
            _ => {}
        }
    }

    /// After a swap, brings each control's state and the new schedule into
    /// step (MIDI learn, rule 2, and Mapping modes):
    ///
    /// - A new mapping id starts its state from the compiled value, and the
    ///   module takes that value, so a control change a renewed mapping
    ///   dropped stops playing as well as showing.
    /// - A control change applied to the old schedule after the new one was
    ///   compiled is missing from the new one's base values. Sets its result
    ///   again, unless a screen edit came after it. The state already has it,
    ///   so a step is not taken twice. Screen edits made after the compile are
    ///   queued behind the swap, so they still win.
    /// - Otherwise a compiled value that differs was changed from somewhere
    ///   else. An unchanged one keeps the state's unrounded position, so an
    ///   unrelated commit does not undo an encoder's small steps.
    pub(super) fn seed_midi_maps(&mut self) {
        for map in &self.schedule.midi_maps {
            let state = &mut self.midi_states[map.control.index()];
            if state.id != map.id {
                let waiting = map.options.mode == MidiMode::Pickup && !map.caught;
                *state = ControlState::seeded(map.id, &map.spec, map.base, waiting);
                // A renewed mapping (a new range) drops a control change the
                // old one applied after the graph last synced: the controller
                // never copies it, so the module goes back to the compiled
                // value too, and what plays is what shows. For a mapping that
                // is new, the module holds this value already. A Scene holds
                // its own letter, which only a change of scene moves.
                if map.scene.is_some() {
                    continue;
                }
                set_mapped(
                    &mut self.slots,
                    &mut self.schedule.fills,
                    &self.schedule.copies,
                    map,
                    map.base,
                );
                continue;
            }
            let entry = self.midi_feedback.read(map.control);
            let (token, edited) = self.midi_feedback.read_edit(map.control);
            let newest = token == 0 || later(entry.sequence, edited);
            if entry.id == map.id
                && !entry.waiting
                && Some(entry.sequence) != map.synced
                && newest
                && map.scene.is_none()
            {
                let value = self.midi_feedback.result(map.control);
                set_mapped(
                    &mut self.slots,
                    &mut self.schedule.fills,
                    &self.schedule.copies,
                    map,
                    value,
                );
                if let Some(param) = map.picked {
                    self.schedule.scene_params[param as usize].now = value;
                }
            } else if state.value != map.base {
                state.changed_elsewhere(&map.options, &map.spec, map.base);
            }
        }
    }
}

/// Sets the base value of a mapped parameter and of every parameter that
/// follows its mapping (the copies of a stacked sub-patch).
fn set_mapped(
    slots: &mut [Option<Box<dyn Module>>],
    fills: &mut [ParamFill],
    copies: &[(u32, u32)],
    map: &MidiMapOp,
    value: f32,
) {
    set_base(slots, fills, copies, map.slot as usize, usize::from(map.param), value);
    for &(slot, param) in &map.followers {
        set_base(slots, fills, copies, slot as usize, usize::from(param), value);
    }
}

/// Sets a parameter's base value: on the module, and on its fill if it is
/// modulated, where a smoothed base glides to it. A module that runs per
/// voices and sides gets the value on every copy.
pub(super) fn set_base(
    slots: &mut [Option<Box<dyn Module>>],
    fills: &mut [ParamFill],
    copies: &[(u32, u32)],
    slot: usize,
    index: usize,
    value: f32,
) {
    for slot in std::iter::once(slot).chain(partners(copies, slot)) {
        if let Some(module) = slots[slot].as_mut() {
            module.set_param(index, value);
        }
        let slot = slot as u32;
        let index = index as u16;
        for fill in fills.iter_mut() {
            if fill.slot == slot && fill.param == index {
                fill.set_base(value);
                break;
            }
        }
    }
}
