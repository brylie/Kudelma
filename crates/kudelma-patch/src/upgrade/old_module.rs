//! One module of an older patch, as an upgrade step changes it.
//!
//! A setting of a module can be in many places of a file: its value on the
//! module, or on each sub-patch that exposes it, and the assignments, MIDI
//! mappings, and panel widgets at any of those levels. A step asks for the
//! setting by the module's own name, and this finds the places.

mod ports;

use super::UpgradeNote;
use crate::hierarchy::is_span;
use crate::{
    DesignedPanel, Exposed, ItemRef, PartKey, Patch, PatchData, PatchMidiMapping, PatchModulation, PatchModule,
    PatchScene,
};
use kudelma_core::SavedValue;
pub(crate) use ports::Sent;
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

/// What a setting plays with, seen from one of its places.
#[derive(Debug, Clone, PartialEq)]
struct Played {
    /// The value that plays, or `None` for the default.
    value: Option<SavedValue>,
    /// Whether the value is from a place around the module.
    is_outer: bool,
    /// The range that a value from here is held to on its way in.
    held_to: (f32, f32),
}

impl Played {
    /// `value`, given here, as it plays.
    fn hold(&self, value: &SavedValue) -> SavedValue {
        value.number().map_or_else(
            || value.clone(),
            |number| SavedValue::Number(number.clamp(self.held_to.0, self.held_to.1)),
        )
    }

    /// The same, seen from outside an entry with `range`. A value is held to
    /// the outer range first, and then to those further in.
    fn through(&self, range: Option<(f32, f32)>) -> Self {
        let (low, high) = self.held_to;
        let mut outside = self.clone();
        if let Some(range) = range.filter(|range| is_span(*range)) {
            outside.held_to = (range.0.clamp(low, high), range.1.clamp(low, high));
        }
        outside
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
    scenes: &'a mut Vec<PatchScene>,
    exposed: &'a mut Vec<Exposed>,
    panel: Option<&'a mut DesignedPanel>,
    spread: Option<&'a mut BTreeMap<String, f32>>,
}

impl LevelMut<'_> {
    /// Takes out every assignment, MIDI mapping, and control of a Scene that
    /// moves `setting`. Gives whether there was one.
    fn stop_moving(&mut self, setting: &Setting) -> bool {
        let before = self.movers();
        self.modulation.retain(|a| !setting.is(&a.target));
        self.midi.retain(|m| !setting.is(&m.target));
        for scene in self.scenes.iter_mut() {
            scene.controls.retain(|control| !setting.is(&control.target));
        }
        self.movers() < before
    }

    /// How many assignments, MIDI mappings, and controls of Scenes it has.
    fn movers(&self) -> usize {
        let in_scenes: usize = self.scenes.iter().map(|scene| scene.controls.len()).sum();
        self.modulation.len() + self.midi.len() + in_scenes
    }
}

/// Moves what `map` has under `old` to `new`, unless it has something there.
fn move_key<V>(map: &mut BTreeMap<String, V>, old: &str, new: &str) {
    if let Some(value) = map.remove(old) {
        map.entry(new.to_string()).or_insert(value);
    }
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
    /// default itself, as the present module may have another. A number is
    /// held to the range of each sub-patch entry that it comes in through, as
    /// the load holds it; the name of a choice is given as the file has it. A
    /// sub-patch can be used more than once: see [`OldModule::differs`].
    pub(crate) fn value(&self, name: &str) -> Option<SavedValue> {
        let played = self.played(name);
        // An entry that a sub-patch has twice can lead to a place with no
        // value of its own, beside the one that has it.
        let from_outside = played.iter().rfind(|played| played.is_outer);
        from_outside.or(played.last())?.value.clone()
    }

    /// Whether copies of the module play setting `name` with different values,
    /// as when a sub-patch that shows it is used twice. The copies share the
    /// module's data, so a step cannot turn their values into data and keep
    /// each one's sound. A copy with no value of its own plays the one further
    /// in, and a default counts as a value.
    pub(crate) fn differs(&self, name: &str) -> bool {
        let played = self.played(name);
        played.iter().any(|copy| copy.value != played[0].value)
    }

    /// What each copy of the module plays setting `name` with.
    fn played(&self, name: &str) -> Vec<Played> {
        let start = Played {
            value: None,
            is_outer: false,
            held_to: (f32::NEG_INFINITY, f32::INFINITY),
        };
        // Each place outwards, with what plays if no place further out has a
        // value. The same pair is looked at once, however many ways lead to it.
        let mut found = vec![(self.own(name), start)];
        let mut copies = Vec::new();
        let mut next = 0;
        while let Some((setting, mut played)) = found.get(next).cloned() {
            let own = self.values(&setting.at);
            if let Some(value) = own.and_then(|values| values.params.get(&setting.name)) {
                played.value = Some(played.hold(value));
                played.is_outer = next > 0;
            }
            next += 1;
            let around = self.around(&setting);
            if around.is_empty() {
                copies.push(played);
                continue;
            }
            for (outer, range) in around {
                let pair = (outer, played.through(range));
                if !found.contains(&pair) {
                    found.push(pair);
                }
            }
        }
        copies
    }

    /// Whether something in the patch moves setting `name`: an assignment
    /// that is on, a MIDI mapping, a Scene, or the spread of a stack.
    pub(crate) fn is_moved(&self, name: &str) -> bool {
        self.places_of(name).iter().any(|setting| {
            let assigned = |a: &PatchModulation| a.enabled && a.depth != 0.0 && setting.is(&a.target);
            let (modulation, midi, scenes) = match self.inside(&setting.at.level) {
                Some(inside) => (&inside.modulation, &inside.midi, &inside.scenes),
                None => (&self.patch.modulation, &self.patch.midi, &self.patch.scenes),
            };
            let spread = self.inside(&setting.at.level).is_some_and(|inside| {
                let is_spread = |name: &String| inside.spread.get(name).is_some_and(|amount| *amount > 0.0);
                // Only a stack has more than one copy.
                inside.copy_count() > 1 && self.shown_by(setting).any(|exposed| is_spread(&exposed.name))
            });
            let mut in_scenes = scenes.iter().flat_map(|scene| &scene.controls);
            spread
                || modulation.iter().any(assigned)
                || midi.iter().any(|m| setting.is(&m.target))
                || in_scenes.any(|control| setting.is(&control.target))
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

    /// Puts the choice `new` where the file has the choice `old` of setting
    /// `name`. Gives whether it had it somewhere.
    pub(crate) fn replace_choice(&mut self, name: &str, old: &str, new: &str) -> bool {
        let mut had = false;
        self.change_values(name, |value| {
            if *value == SavedValue::from(old) {
                *value = SavedValue::from(new);
                had = true;
            }
        });
        had
    }

    /// Runs `change` on each value that the file has of setting `name`.
    pub(crate) fn change_values(&mut self, name: &str, mut change: impl FnMut(&mut SavedValue)) {
        for setting in self.places_of(name) {
            let value = self
                .values_mut(&setting.at)
                .and_then(|values| values.params.get_mut(&setting.name));
            if let Some(value) = value {
                change(value);
            }
        }
    }

    /// Gives the module itself `value` for setting `name` when the file has
    /// none there. For a setting whose value stays, and whose default is
    /// another now: a copy with no value of its own plays the one here.
    pub(crate) fn fill(&mut self, name: &str, value: impl Into<SavedValue>) {
        let place = self.place.clone();
        if let Some(values) = self.values_mut(&place) {
            values.params.entry(name.to_string()).or_insert_with(|| value.into());
        }
    }

    /// Gives setting `old` the name `new`, with its value and range, and with
    /// all that moves it or shows it. A slot has the names of the part that it
    /// plays, so it is changed too. A sub-patch that shows the setting has a
    /// name of its own for it, which the player chose, so that name stays.
    pub(crate) fn rename(&mut self, old: &str, new: &str) {
        let mut places = vec![self.own(old)];
        places.extend(self.slots_playing().into_iter().map(|at| Setting {
            at,
            name: old.to_string(),
        }));
        for setting in places {
            if let Some(values) = self.values_mut(&setting.at) {
                move_key(values.params, old, new);
                move_key(values.ranges, old, new);
            }
            let Some(level) = self.level_mut(&setting.at.level) else {
                continue;
            };
            let controls = level.scenes.iter_mut().flat_map(|scene| &mut scene.controls);
            let targets = (level.modulation.iter_mut().map(|a| &mut a.target))
                .chain(level.midi.iter_mut().map(|m| &mut m.target))
                .chain(controls.map(|control| &mut control.target));
            for target in targets.filter(|target| setting.is(target)) {
                target.1 = new.to_string();
            }
            for exposed in level.exposed.iter_mut().filter(|exposed| setting.is_shown_by(exposed)) {
                exposed.item = ItemRef::param(new);
            }
        }
    }

    /// The slots that play the module, on its own level.
    fn slots_playing(&self) -> Vec<Place> {
        let Place { level, module, held } = &self.place;
        let plays = |slot: &PatchModule| slot.slot.as_ref().is_some_and(|slot| slot.part == Some(*module));
        modules(self.patch)
            .filter(|(at, slot)| held.is_none() && *at == level.as_ref() && plays(slot))
            .map(|(_, slot)| Place {
                level: level.clone(),
                module: slot.id,
                held: None,
            })
            .collect()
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
            used |= level.stop_moving(&setting) || !shown.is_empty();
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

    /// Takes out all that moves setting `name`, and keeps its value and what
    /// shows it. Gives whether something moved it.
    pub(crate) fn hold_still(&mut self, name: &str) -> bool {
        let mut moved = false;
        for setting in self.places_of(name) {
            let shown: Vec<String> = self.shown_by(&setting).map(|exposed| exposed.name.clone()).collect();
            let Some(mut level) = self.level_mut(&setting.at.level) else {
                continue;
            };
            moved |= level.stop_moving(&setting);
            if let Some(spread) = &mut level.spread {
                for name in &shown {
                    moved |= spread.remove(name).is_some_and(|amount| amount > 0.0);
                }
            }
        }
        moved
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
            for (outer, _) in self.around(&setting) {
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
    /// each sub-patch, or slot that holds one, that shows it. With the range of
    /// the entry that shows it there.
    fn around(&self, setting: &Setting) -> Vec<(Setting, Option<(f32, f32)>)> {
        let shown: Vec<&Exposed> = self.shown_by(setting).collect();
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
            let by_shown =
                around.flat_map(|held| shown.iter().map(move |entry| (held.clone(), &entry.name, entry.range)));
            let by_slot = is_part.then_some((None, &setting.name, None));
            for (held, name, range) in by_slot.into_iter().chain(by_shown) {
                let at = Place {
                    level: level.cloned(),
                    module: module.id,
                    held,
                };
                let name = name.clone();
                found.push((Setting { at, name }, range));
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
                    scenes: &mut inside.scenes,
                    exposed: &mut inside.exposed,
                    panel: inside.panel.as_mut(),
                    spread: Some(&mut inside.spread),
                }
            }
            None => LevelMut {
                modulation: &mut self.patch.modulation,
                midi: &mut self.patch.midi,
                scenes: &mut self.patch.scenes,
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

    /// Replace the type after updating its controls. A slot keys its
    /// inactive parts by kind, so the key has to move as well.
    pub(crate) fn replace_kind(&mut self, kind: &str) {
        let place = &self.place;
        let modules = match &place.level {
            Some(key) => &mut self.patch.subpatches.get_mut(key).expect("known definition").modules,
            None => &mut self.patch.modules,
        };
        let module = modules.iter_mut().find(|m| m.id == place.module).expect("known module");
        if let Some(part) = &place.held {
            let held = &mut module.slot.as_mut().expect("known slot").held;
            let new = PartKey::Module(kind.to_owned());
            if held.contains_key(&new) {
                self.tell("could not replace a stored part because the slot already holds its replacement.");
            } else if let Some(data) = held.remove(part) {
                held.insert(new, data);
            }
        } else {
            kind.clone_into(&mut module.kind);
        }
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
