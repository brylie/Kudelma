//! Upgrades a patch that an older Kudelma saved, as its text is read
//! (`docs/design/patch-upgrades.md`, ADR-0112).
//!
//! A [`Step`] changes the modules of one kind from their old form to the
//! present one. A patch file says how many steps it has had, so each step
//! runs on it once. After the last one, the rest of the program sees only
//! the present form.

mod drums;
mod escape_time;
mod note_ports;
mod old_module;
mod phase_warp;
mod voices;
mod wandering_particle;

use crate::Patch;
use crate::data::name::quoted;
pub(crate) use old_module::{OldModule, Sent};
use std::fmt;

/// Every step, oldest first.
///
/// A step never changes, moves, or goes once it is merged: patches count how
/// many they have had. A pull request that changes a module's form adds its
/// step at the end.
const STEPS: &[Step] = &[
    Step {
        kind: "core.phase.warp@1",
        title: "Phase Warp",
        change: phase_warp::change,
    },
    note_ports::CHORD_SEQUENCER,
    note_ports::ARPEGGIATOR,
    note_ports::KEYBOARD,
    note_ports::HOLD,
    note_ports::STRUM,
    note_ports::REPEAT,
    note_ports::CHORD_SEQUENCER_HOLDS,
    wandering_particle::MOMENTUM,
    escape_time::PLACE,
    Step {
        kind: "core.acoustic.drum@1",
        title: "Drum",
        change: drums::change,
    },
    voices::STEPS[0],
    voices::STEPS[1],
    voices::STEPS[2],
    voices::STEPS[3],
    voices::STEPS[4],
    voices::STEPS[5],
    voices::STEPS[6],
    voices::STEPS[7],
    voices::STEPS[8],
    voices::STEPS[9],
];

/// One change of one kind of module.
#[derive(Clone, Copy)]
pub(crate) struct Step {
    /// The kind that changed, `"id@version"`, as files name it.
    pub(crate) kind: &'static str,
    /// What the player calls it.
    pub(crate) title: &'static str,
    /// Changes one module of the kind. It does nothing to one that has the
    /// new form already.
    pub(crate) change: fn(&mut OldModule<'_>),
}

/// How many steps a patch has had that this build writes.
pub(crate) const fn count() -> u32 {
    STEPS.len() as u32
}

/// Something of a module that an upgrade could not keep as it was.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpgradeNote {
    /// The module's type, as the player calls it.
    pub title: &'static str,
    /// The player's own name for it, if it has one.
    pub label: Option<String>,
    /// The name of the sub-patch it is in, if it is in one.
    pub inside: Option<String>,
    /// What is different, as the rest of a sentence about the module.
    pub what: String,
}

impl fmt::Display for UpgradeNote {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.title)?;
        if let Some(label) = &self.label {
            write!(f, " {}", quoted(label))?;
        }
        if let Some(inside) = &self.inside {
            write!(f, " in {}", quoted(inside))?;
        }
        write!(f, " {}", self.what)
    }
}

/// Runs the steps that `patch` has not had.
pub(crate) fn run(patch: &mut Patch) {
    run_steps(patch, STEPS);
}

/// [`run`] with `steps`. When they changed something, [`Patch::upgraded`]
/// says what they could not keep. A patch with more steps than these is from
/// a newer Kudelma, and none runs.
fn run_steps(patch: &mut Patch, steps: &[Step]) {
    let had = usize::try_from(patch.upgrades).unwrap_or(usize::MAX);
    patch.upgrades = count();
    let Some(steps) = steps.get(had..).filter(|steps| !steps.is_empty()) else {
        return;
    };
    let before = patch.clone();
    let mut notes = Vec::new();
    for step in steps {
        for place in old_module::places(patch, step.kind) {
            (step.change)(&mut OldModule::new(patch, place, step.title, &mut notes));
        }
    }
    if *patch != before {
        patch.upgraded = Some(notes);
    }
}

#[cfg(test)]
mod tests;
