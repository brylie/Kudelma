//! One module of an older patch, as an upgrade step changes it.
//!
//! A setting of a module can be in many places of a file: its value on the
//! module, or on each sub-patch that exposes it, and the assignments, MIDI
//! mappings, and panel widgets at any of those levels. A step asks for the
//! setting by the module's own name, and this finds the places.

use super::UpgradeNote;
use crate::{DesignedPanel, Exposed, PartKey, Patch, PatchData, PatchMidiMapping, PatchModulation, PatchModule};
use kudelma_core::SavedValue;
use std::collections::BTreeMap;

/// A level of a patch: the key of a definition, or `None` for the top.
type LevelKey = Option<String>;

/// Where a file keeps the values of a module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Place {
    /// Its level.
    level: LevelKey,
    /// The module's ID there. For a part that a slot holds, the slot's.
    module: u32,
    /// The part, when a slot holds it and does not play it.
    held: Option<PartKey>,
}

/// A setting at one place: by the module's own name, or by the one that a
/// slot or a sub-patch around it gives it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Setting {
    /// The module, slot, or instance.
    at: Place,
    /// The name it has there.
    name: String,
}

impl Setting {
    /// Whether `target` is this setting, on its level. Nothing reaches a part
    /// that a slot only holds.
    fn is(&self, target: &(u32, String)) -> bool {
        self.at.held.is_none() && target.0 == self.at.module && target.1 == self.name
    }

    /// Whether `exposed` shows this setting, on the surface of its level.
    fn is_shown_by(&self, exposed: &Exposed) -> bool {
        self.at.held.is_none() && exposed.module == self.at.module && exposed.param() == Some(self.name.as_str())
    }
}

/// The values at a [`Place`].
struct Values<'a> {
    params: &'a BTreeMap<String, SavedValue>,
    data: &'a BTreeMap<String, PatchData>,
}

/// [`Values`], to change.
struct ValuesMut<'a> {
    params: &'a mut BTreeMap<String, SavedValue>,
    ranges: &'a mut BTreeMap<String, (f32, f32)>,
    data: &'a mut BTreeMap<String, PatchData>,
}

/// What a level has besides its modules and cables, to change.
struct LevelMut<'a> {
    modulation: &'a mut Vec<PatchModulation>,
    midi: &'a mut Vec<PatchMidiMapping>,
    exposed: &'a mut Vec<Exposed>,
    panel: Option<&'a mut DesignedPanel>,
    spread: Option<&'a mut BTreeMap<String, f32>>,
}

/// Every module of `kind` in `patch`, with those that slots hold.
pub(super) fn places(patch: &Patch, kind: &str) -> Vec<Place> {
    let part = PartKey::Module(kind.to_string());
    let mut places = Vec::new();
    for (level, module) in modules(patch) {
        let is_held = module.slot.as_ref().is_some_and(|slot| slot.held.contains_key(&part));
        let own = (module.kind == kind).then_some(None);
        for held in own.into_iter().chain(is_held.then(|| Some(part.clone()))) {
            places.push(Place {
                level: level.cloned(),
                module: module.id,
                held,
            });
        }
    }
    places
}

/// Every module of `patch`, with its level.
fn modules(patch: &Patch) -> impl Iterator<Item = (Option<&String>, &PatchModule)> {
    let top = patch.modules.iter().map(|module| (None, module));
    let definitions = patch.subpatches.iter();
    top.chain(definitions.flat_map(|(key, inside)| inside.modules.iter().map(move |module| (Some(key), module))))
}

/// One module that a step changes.
pub(crate) struct OldModule<'a> {
    patch: &'a mut Patch,
    place: Place,
    title: &'static str,
    notes: &'a mut Vec<UpgradeNote>,
}

impl<'a> OldModule<'a> {
    /// The module at `place`, which the player calls `title`.
    pub(super) fn new(
        patch: &'a mut Patch,
        place: Place,
        title: &'static str,
        notes: &'a mut Vec<UpgradeNote>,
    ) -> Self {
        Self {
            patch,
            place,
            title,
            notes,
        }
    }

    /// The value that setting `name` plays with, or `None` when the file has
    /// none, so it is the default of the old module. A step knows that
    /// default itself, as the present module may have another. A sub-patch can
    /// be used more than once: see [`OldModule::differs`].
    pub(crate) fn value(&self, name: &str) -> Option<SavedValue> {
        // The outermost value is the one that plays.
        let places = self.places_of(name).into_iter().rev();
        places
            .filter_map(|setting| self.values(&setting.at)?.params.get(&setting.name).cloned())
            .next()
    }

    /// Whether copies of the module play setting `name` with different values,
    /// as when a sub-patch that shows it is used twice. The copies share the
    /// module's data, so a step cannot turn their values into data and keep
    /// each one's sound. A copy with no value of its own plays the one further
    /// in, and a default counts as a value.
    pub(crate) fn differs(&self, name: &str) -> bool {
        let mut played: Option<Option<SavedValue>> = None;
        // Each place outwards, with the value that plays without its own. The
        // same pair is looked at once, however many ways lead to it.
        let mut found = vec![(self.own(name), None)];
        let mut next = 0;
        while let Some((setting, inner)) = found.get(next).cloned() {
            next += 1;
            let own = self
                .values(&setting.at)
                .and_then(|values| values.params.get(&setting.name).cloned());
            let value = own.or(inner);
            let around = self.around(&setting);
            if around.is_empty() && *played.get_or_insert_with(|| value.clone()) != value {
                return true;
            }
            for outer in around {
                let pair = (outer, value.clone());
                if !found.contains(&pair) {
                    found.push(pair);
                }
            }
        }
        false
    }

    /// Whether something in the patch moves setting `name`: an assignment
    /// that is on, a MIDI mapping, or the spread of a stack.
    pub(crate) fn is_moved(&self, name: &str) -> bool {
        self.places_of(name).iter().any(|setting| {
            let assigned = |a: &PatchModulation| a.enabled && a.depth != 0.0 && setting.is(&a.target);
            let (modulation, midi) = match self.inside(&setting.at.level) {
                Some(inside) => (&inside.modulation, &inside.midi),
                None => (&self.patch.modulation, &self.patch.midi),
            };
            let spread = self.inside(&setting.at.level).is_some_and(|inside| {
                let mut shown = self.shown_by(setting);
                shown.any(|exposed| inside.spread.contains_key(&exposed.name))
            });
            spread || modulation.iter().any(assigned) || midi.iter().any(|m| setting.is(&m.target))
        })
    }

    /// Gives setting `name` the value `value`, wherever the file has one.
    /// What moves it stays. A range that does not hold the value goes.
    pub(crate) fn set(&mut self, name: &str, value: impl Into<SavedValue>) {
        let value = value.into();
        let holds = |range: (f32, f32)| value.number().is_none_or(|v| (range.0..=range.1).contains(&v));
        for (depth, setting) in self.places_of(name).into_iter().enumerate() {
            if let Some(level) = self.level_mut(&setting.at.level) {
                for exposed in level.exposed.iter_mut().filter(|exposed| setting.is_shown_by(exposed)) {
                    exposed.range = exposed.range.filter(|range| holds(*range));
                }
            }
            if let Some(values) = self.values_mut(&setting.at) {
                values
                    .ranges
                    .retain(|param, range| *param != setting.name || holds(*range));
                if depth == 0 || values.params.contains_key(&setting.name) {
                    values.params.insert(setting.name, value.clone());
                }
            }
        }
    }

    /// Takes setting `name` out, which the player knew as `label`, with all
    /// that moved it or showed it. The player is told when something did.
    pub(crate) fn remove(&mut self, name: &str, label: &str) {
        let mut used = false;
        for setting in self.places_of(name) {
            let shown: Vec<String> = self.shown_by(&setting).map(|exposed| exposed.name.clone()).collect();
            if let Some(values) = self.values_mut(&setting.at) {
                values.params.remove(&setting.name);
                values.ranges.remove(&setting.name);
            }
            let Some(mut level) = self.level_mut(&setting.at.level) else {
                continue;
            };
            let movers = level.modulation.len() + level.midi.len();
            level.modulation.retain(|a| !setting.is(&a.target));
            level.midi.retain(|m| !setting.is(&m.target));
            used |= level.modulation.len() + level.midi.len() < movers || !shown.is_empty();
            level.exposed.retain(|exposed| !setting.is_shown_by(exposed));
            for name in &shown {
                if let Some(panel) = &mut level.panel {
                    panel.drop_item(name);
                }
                if let Some(spread) = &mut level.spread {
                    spread.remove(name);
                }
            }
        }
        if used {
            self.tell(format!(
                "has no {label} setting now, so what moved it or showed it was left out."
            ));
        }
    }

    /// Whether the file has data for the slot `name`.
    pub(crate) fn has_data(&self, name: &str) -> bool {
        self.values(&self.place)
            .is_some_and(|values| values.data.contains_key(name))
    }

    /// Writes data in the slot `name`, as the text a file has for it.
    pub(crate) fn set_data(&mut self, name: &str, text: &str) {
        let place = self.place.clone();
        if let Some(values) = self.values_mut(&place) {
            values.data.insert(name.to_string(), PatchData::from_text(text));
        }
    }

    /// Tells the player what is different. `what` is the rest of a sentence
    /// that starts with the module's name.
    pub(crate) fn tell(&mut self, what: impl Into<String>) {
        let inside = self.inside(&self.place.level);
        let module = self.module(&self.place).filter(|_| self.place.held.is_none());
        let note = UpgradeNote {
            title: self.title,
            label: module.and_then(|module| module.label.clone()),
            inside: inside.map(|inside| inside.metadata.name.clone()),
            what: what.into(),
        };
        self.notes.push(note);
    }

    /// Every place of setting `name`: the module's own first, then those of
    /// the slots and sub-patches around it, outwards.
    fn places_of(&self, name: &str) -> Vec<Setting> {
        let mut found = vec![self.own(name)];
        let mut next = 0;
        while let Some(setting) = found.get(next).cloned() {
            next += 1;
            for outer in self.around(&setting) {
                // A file made by hand can hold a sub-patch in itself.
                if !found.contains(&outer) {
                    found.push(outer);
                }
            }
        }
        found
    }

    /// Setting `name` on the module itself.
    fn own(&self, name: &str) -> Setting {
        Setting {
            at: self.place.clone(),
            name: name.to_string(),
        }
    }

    /// `setting` one step further out: on the slot that plays its module, and on
    /// each sub-patch, or slot that holds one, that shows it.
    fn around(&self, setting: &Setting) -> Vec<Setting> {
        let shown: Vec<&str> = self.shown_by(setting).map(|exposed| exposed.name.as_str()).collect();
        let mut found = Vec::new();
        for (level, module) in modules(self.patch) {
            let slot = module.slot.as_ref();
            let is_part = setting.at.held.is_none()
                && level == setting.at.level.as_ref()
                && slot.is_some_and(|slot| slot.part == Some(setting.at.module));
            let around = |key: &String| {
                let part = PartKey::SubPatch(key.clone());
                let held = slot.is_some_and(|slot| slot.held.contains_key(&part));
                let own = (module.subpatch.as_ref() == Some(key)).then_some(None);
                own.into_iter().chain(held.then_some(Some(part)))
            };
            let around = setting.at.level.iter().flat_map(around);
            let by_shown = around.flat_map(|held| shown.iter().map(move |name| (held.clone(), *name)));
            let by_slot = is_part.then_some((None, setting.name.as_str()));
            for (held, name) in by_slot.into_iter().chain(by_shown) {
                found.push(Setting {
                    at: Place {
                        level: level.cloned(),
                        module: module.id,
                        held,
                    },
                    name: name.to_string(),
                });
            }
        }
        found
    }

    /// The entries that show `setting` on the surface of its level.
    fn shown_by<'s>(&'s self, setting: &'s Setting) -> impl Iterator<Item = &'s Exposed> {
        let inside = self.inside(&setting.at.level);
        let exposed = inside.map_or(&self.patch.exposed, |inside| &inside.exposed);
        exposed.iter().filter(|exposed| setting.is_shown_by(exposed))
    }

    /// The definition of a level, or `None` for the top.
    fn inside(&self, level: &LevelKey) -> Option<&crate::SubPatch> {
        self.patch.subpatches.get(level.as_ref()?)
    }

    /// What is on a level.
    fn level_mut(&mut self, level: &LevelKey) -> Option<LevelMut<'_>> {
        Some(match level {
            Some(key) => {
                let inside = self.patch.subpatches.get_mut(key)?;
                LevelMut {
                    modulation: &mut inside.modulation,
                    midi: &mut inside.midi,
                    exposed: &mut inside.exposed,
                    panel: inside.panel.as_mut(),
                    spread: Some(&mut inside.spread),
                }
            }
            None => LevelMut {
                modulation: &mut self.patch.modulation,
                midi: &mut self.patch.midi,
                exposed: &mut self.patch.exposed,
                panel: self.patch.panel.as_mut(),
                spread: None,
            },
        })
    }

    /// The module at `place`, or the slot that holds it.
    fn module(&self, place: &Place) -> Option<&PatchModule> {
        let modules = self
            .inside(&place.level)
            .map_or(&self.patch.modules, |inside| &inside.modules);
        modules.iter().find(|module| module.id == place.module)
    }

    /// The values at `place`.
    fn values(&self, place: &Place) -> Option<Values<'_>> {
        let module = self.module(place)?;
        let Some(part) = &place.held else {
            return Some(Values {
                params: &module.params,
                data: &module.data,
            });
        };
        let held = module.slot.as_ref()?.held.get(part)?;
        Some(Values {
            params: &held.params,
            data: &held.data,
        })
    }

    /// [`OldModule::values`], to change.
    fn values_mut(&mut self, place: &Place) -> Option<ValuesMut<'_>> {
        let modules = match &place.level {
            Some(key) => &mut self.patch.subpatches.get_mut(key)?.modules,
            None => &mut self.patch.modules,
        };
        let module = modules.iter_mut().find(|module| module.id == place.module)?;
        let Some(part) = &place.held else {
            return Some(ValuesMut {
                params: &mut module.params,
                ranges: &mut module.ranges,
                data: &mut module.data,
            });
        };
        let held = module.slot.as_mut()?.held.get_mut(part)?;
        Some(ValuesMut {
            params: &mut held.params,
            ranges: &mut held.ranges,
            data: &mut held.data,
        })
    }
}
