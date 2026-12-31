//! A cable that the player plugs into an input sets the choice that uses it
//! (`docs/design/cables-set-a-choice.md`).

use crate::App;
use kudelma_core::{InputRef, ModuleId};

impl App {
    /// Acts on a cable that the player has plugged into input `input` of
    /// `module` by hand, inside that edit: a filter's Key track goes on, and
    /// a choice that does not use the input gives way to one that does.
    /// Returns what the status bar says then. A tile that is no module of the
    /// graph, such as a sub-patch, keeps all inside it as it is (rule 10).
    pub(crate) fn plugged_by_hand(&mut self, module: u32, input: usize) -> Option<String> {
        self.note_patched(module, input);
        let id = ModuleId(module);
        let graph = self.session.controller.graph();
        let node = graph.node(id)?;
        let d = node.descriptor;
        let (index, choices) = d.choices_for_input(input)?;
        // A phase cable wins over the choice, so the choice stays (rule 4).
        let port = &d.inputs[input];
        let cabled = |port| graph.source_of(InputRef { module: id, port }).is_some();
        if let Some(unused) = d.cable_unused_text(port.name, cabled) {
            return Some(format!("{} is {}.", port.label, unused.replacen("Not", "not", 1)));
        }
        let holds = |values: &[f32]| choices.contains(&(d.held_choice(index, values) as u32));
        if holds(&node.params) {
            return None;
        }
        let spec = &d.params[index];
        let name = self.session.patch_map.structure.name(module).to_string();
        let set = spec.min + *choices.first()? as f32;
        self.set_param(module, index, set);
        // A narrower front panel control may have kept the value.
        let now = &self.session.controller.graph().node(id)?.params;
        let choice = spec.choice_name(now[index]).filter(|_| holds(now))?;
        Some(format!("{name}: {} is now {choice}.", spec.label))
    }
}

#[cfg(test)]
mod tests;
