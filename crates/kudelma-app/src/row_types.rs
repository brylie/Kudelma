//! What the rows of a step grid are for: which list says it, the steps a row
//! nobody has edited takes with a new kind, and what a row's value output
//! sends (p2-modules.md, The row's type).

#[cfg(test)]
mod tests;

use crate::App;
use kudelma_core::{DataKind, GridSpec, Lane, ModuleDescriptor, ModuleId, Pattern, SlotData, Step};
use std::sync::Arc;

/// One row whose kind a parameter says.
#[derive(Debug, Clone, Copy)]
struct Row {
    /// The grid's slot.
    slot: usize,
    /// The row, counted from 0.
    lane: usize,
    /// How many steps the slot holds.
    steps: usize,
    /// The grid.
    spec: &'static GridSpec,
}

/// The row of `d` whose kind the parameter named `param` says, if one does.
fn row_of(d: &ModuleDescriptor, param: &str) -> Option<Row> {
    d.step_grids().find_map(|(slot, spec)| {
        let DataKind::Pattern(pattern) = d.data[slot].kind else {
            return None;
        };
        let lane = spec.lanes.iter().position(|lane| lane.kind == Some(param))?;
        Some(Row {
            slot,
            lane,
            steps: pattern.steps,
            spec,
        })
    })
}

/// The row, counted from 0, whose kind a select list of the parameter
/// `param` says, if it is such a list.
pub(crate) fn list_lane(d: &ModuleDescriptor, param: &str) -> Option<u8> {
    row_of(d, param).and_then(|row| u8::try_from(row.lane).ok())
}

/// The choice a parameter of `d` holds at `value`, counted from 0.
fn choice(d: &ModuleDescriptor, param: usize, value: f32) -> usize {
    let spec = &d.params[param];
    (spec.clamp(value) - spec.min).round() as usize
}

/// `pattern` with every step of lane `lane` at `start`.
fn with_lane(pattern: &Pattern, lane: usize, start: Step, steps: usize) -> Pattern {
    let mut lanes = pattern.lanes().to_vec();
    if lanes.len() <= lane {
        lanes.resize(lane + 1, Lane::Steps(Vec::new()));
    }
    lanes[lane] = Lane::Steps(vec![start; steps]);
    Pattern::new(lanes, Vec::new()).0
}

/// What the steps of `d`'s slot `slot` reset to at the parameters `params`:
/// `default`, with each row that says its kind at that kind's starting
/// steps.
pub(crate) fn resets_to(d: &ModuleDescriptor, slot: usize, params: &[f32], default: Arc<Pattern>) -> Arc<Pattern> {
    let DataKind::Pattern(pattern) = d.data[slot].kind else {
        return default;
    };
    let Some((_, spec)) = d.step_grids().find(|&(of, spec)| of == slot && !spec.starts.is_empty()) else {
        return default;
    };
    let mut steps = (*default).clone();
    for (index, lane) in spec.lanes.iter().enumerate() {
        let start = d
            .lane_kind(lane)
            .and_then(|param| spec.start(choice(d, param, *params.get(param)?)));
        if let Some(start) = start {
            steps = with_lane(&steps, index, start, pattern.steps);
        }
    }
    Arc::new(steps)
}

impl App {
    /// The slot and the pattern that go with a new `value` of `module`'s
    /// parameter `index`: where it says what a row is for, and nobody has
    /// edited the row, the row takes the new kind's starting steps. `None`
    /// when the pattern stays as it is.
    pub(crate) fn starting_steps(&self, module: ModuleId, index: usize, value: f32) -> Option<(usize, SlotData)> {
        let node = self.session.controller.graph().node(module)?;
        let d = node.descriptor;
        let row = row_of(d, d.params.get(index)?.name)?;
        // Steps this build cannot read are not at their start.
        if node.raw_data.contains_key(d.data[row.slot].name) {
            return None;
        }
        let was = row.spec.start(choice(d, index, *node.params.get(index)?))?;
        let now = row.spec.start(choice(d, index, value))?;
        if was == now {
            return None;
        }
        let pattern = self.pattern_now(module, row.slot)?;
        let unedited = (0..row.steps).all(|step| pattern.step(row.lane, step) == was);
        unedited.then(|| {
            let next = with_lane(&pattern, row.lane, now, row.steps);
            (row.slot, SlotData::Pattern(Arc::new(next)))
        })
    }
}
