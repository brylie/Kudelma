//! Takes a port of an older module out, with its cables, and works out
//! whether the patch can sound different without it.
//!
//! What a cable led to then plays as with no cable. So the question is
//! whether the port sent the value that the input reads on its own. The way
//! goes through the ports of sub-patches and through slots.

use super::{LevelKey, OldModule, modules};
use crate::flatten::port_name;
use crate::{
    INPUT_KIND, OUTPUT_KIND, Patch, PatchCable, PatchModulation, PatchModule, PatchPolarity, SLOT_KIND, SUBPATCH_KIND,
};

/// A port on a level: its module's ID and its name.
type PortRef = (u32, String);

/// The inputs that did not read 0 with no cable in 0.1.0, on any module.
/// Each read 1 or followed the transport.
const NOT_ZERO: [&str; 10] = [
    "b",
    "drop",
    "enable",
    "gate",
    "pedal",
    "phase",
    "release",
    "reset",
    "run",
    "velocity",
];

/// The one other: a `level` input that read 1.
const AMPLIFIER: &str = "core.level.amplifier@1";

/// What a port sent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Sent {
    /// 0 at all times.
    Zero,
    /// The velocity 1 with every note.
    FullVelocity,
    /// Something that a step cannot know.
    Anything,
}

impl Sent {
    /// Whether an input `name` of a module of `kind` reads this with no cable.
    /// `velocity` read 1 on every module of 0.1.0 that had it.
    fn is_read_by(self, kind: &str, name: &str) -> bool {
        match self {
            Self::Zero => !NOT_ZERO.contains(&name) && (kind, name) != (AMPLIFIER, "level"),
            Self::FullVelocity => name == "velocity",
            Self::Anything => false,
        }
    }

    /// Whether an assignment from this moves its target.
    fn moves(self, assignment: &PatchModulation) -> bool {
        // A forced Bipolar reads 0 as the low end.
        let is_still = self == Self::Zero && assignment.polarity != Some(PatchPolarity::Bipolar);
        assignment.enabled && assignment.depth != 0.0 && !is_still
    }
}

impl OldModule<'_> {
    /// Takes the cables out of input `name`, which the module has no more.
    /// Gives whether there was one.
    pub(crate) fn remove_input(&mut self, name: &str) -> bool {
        let port = (self.place.module, name.to_string());
        let Some((cables, _)) = self.links_mut() else {
            return false;
        };
        let had = cables.len();
        cables.retain(|cable| cable.to != port);
        cables.len() < had
    }

    /// Takes out the cables and the assignments from output `name`, which the
    /// module has no more and which sent `sent`. Gives whether the patch can
    /// sound different.
    pub(crate) fn remove_output(&mut self, name: &str, sent: Sent) -> bool {
        let port = (self.place.module, name.to_string());
        let is_heard = Way {
            patch: self.patch,
            sent,
            seen: Vec::new(),
        }
        .is_heard_from(&self.place.level, port.clone());
        if let Some((cables, modulation)) = self.links_mut() {
            cables.retain(|cable| cable.from != port);
            modulation.retain(|assignment| assignment.source != port);
        }
        is_heard
    }

    /// The cables and assignments of the module's level. A part that a slot
    /// only holds has none.
    fn links_mut(&mut self) -> Option<(&mut Vec<PatchCable>, &mut Vec<PatchModulation>)> {
        if self.place.held.is_some() {
            return None;
        }
        match &self.place.level {
            Some(key) => {
                let inside = self.patch.subpatches.get_mut(key)?;
                Some((&mut inside.cables, &mut inside.modulation))
            }
            None => Some((&mut self.patch.cables, &mut self.patch.modulation)),
        }
    }
}

/// The way of a value through the cables of a patch.
struct Way<'a> {
    patch: &'a Patch,
    sent: Sent,
    /// The outputs looked at. A file made by hand can lead back to one.
    seen: Vec<(LevelKey, PortRef)>,
}

impl Way<'_> {
    /// Whether the patch can sound different when `output` on `level` sends
    /// nothing more.
    fn is_heard_from(&mut self, level: &LevelKey, output: PortRef) -> bool {
        let here = (level.clone(), output);
        if self.seen.contains(&here) {
            return false;
        }
        let output = here.1.clone();
        self.seen.push(here);
        let patch = self.patch;
        let (cables, modulation) = match level.as_ref().and_then(|key| patch.subpatches.get(key)) {
            Some(inside) => (&inside.cables, &inside.modulation),
            None => (&patch.cables, &patch.modulation),
        };
        if modulation.iter().any(|a| a.source == output && self.sent.moves(a)) {
            return true;
        }
        cables.iter().filter(|cable| cable.from == output).any(|cable| {
            // Cables into one input add up, so without this one the others
            // play, and not what the input reads on its own.
            let is_alone = !cables.iter().any(|c| c.to == cable.to && c.from != output);
            if is_alone {
                self.is_heard_at(level, &cable.to)
            } else {
                self.sent != Sent::Zero
            }
        })
    }

    /// The same for an input on `level` that has no cable then.
    fn is_heard_at(&mut self, level: &LevelKey, input: &PortRef) -> bool {
        let patch = self.patch;
        let on_level = |id: u32| modules(patch).find(|(at, module)| *at == level.as_ref() && module.id == id);
        let Some((_, module)) = on_level(input.0) else {
            return false;
        };
        match (module.kind.as_str(), level) {
            (SUBPATCH_KIND, _) => {
                let inside = module.subpatch.as_ref().and_then(|key| patch.subpatches.get(key));
                let ports = inside.into_iter().flat_map(|inside| &inside.modules);
                let mut ports = ports.filter(|m| m.kind == INPUT_KIND && port_name(m, "in") == input.1);
                ports
                    .any(|port| self.is_heard_from(&module.subpatch, (port.id, crate::subpatch::INPUT_OUT.to_string())))
            }
            (SLOT_KIND, _) => {
                let part = module.slot.as_ref().and_then(|slot| slot.part);
                part.is_some_and(|part| part != module.id && self.is_heard_at(level, &(part, input.1.clone())))
            }
            (OUTPUT_KIND, Some(key)) => self.is_heard_outside(key, &port_name(module, "out")),
            // A patch to insert into others: its name says what it is for.
            (OUTPUT_KIND, None) => !self.sent.is_read_by(OUTPUT_KIND, &port_name(module, "out")),
            (kind, _) => !self.sent.is_read_by(kind, &input.1),
        }
    }

    /// The same for output `name` of the sub-patch `key`, wherever it is used.
    fn is_heard_outside(&mut self, key: &str, name: &str) -> bool {
        let patch = self.patch;
        let is_used = |module: &PatchModule| module.subpatch.as_deref() == Some(key);
        modules(patch)
            .filter(|(_, module)| is_used(module))
            .any(|(level, module)| {
                let is_slot = |slot: &PatchModule| slot.slot.as_ref().is_some_and(|slot| slot.part == Some(module.id));
                let slot = modules(patch).find(|(at, slot)| *at == level && is_slot(slot));
                let id = slot.map_or(module.id, |(_, slot)| slot.id);
                self.is_heard_from(&level.cloned(), (id, name.to_string()))
            })
    }
}
