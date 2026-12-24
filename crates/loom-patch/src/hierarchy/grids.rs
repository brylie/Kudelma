//! A whole crossing grid in the hierarchy: opened into one member entry for
//! each of its parameters when a patch is read, and closed into one entry
//! again when it is written (sub-patches.md, Exposing a whole crossing
//! grid). The flattener opens the file's entry the same way, and is the
//! one that refuses a bad one.

use super::Stored;
use crate::flatten::ModulePath;
use crate::{Exposed, GridOf, ItemRef, PatchModule, SubPatch};
use loom_core::{Graph, Registry};
use std::collections::{BTreeMap, BTreeSet};

/// `exposed`, a level's list as the file has it, with each grid entry
/// opened into its members, in its place. `modules` are that level's, and
/// `table` the patch's definitions. `values` are the names of the
/// instance's values: a grid on a placeholder, whose parameters no build
/// knows, opens into the members they name, so each is written back where
/// it was read (unknown-modules.md). A grid that cannot be opened stays one
/// entry.
pub(crate) fn open<'a>(
    registry: &Registry,
    modules: &[PatchModule],
    table: &BTreeMap<String, SubPatch>,
    exposed: &[Exposed],
    values: impl Iterator<Item = &'a String> + Clone,
) -> Vec<Exposed> {
    let mut opened = Vec::with_capacity(exposed.len());
    for entry in exposed {
        let found = entry.is_grid().then(|| {
            params(registry, modules, table, entry, 0).or_else(|| placeholder(registry, modules, entry, values.clone()))
        });
        match found.flatten() {
            Some((params, nested)) => opened.extend(params.iter().map(|param| {
                let inner = if nested {
                    Exposed::member_name(&entry.item.name, param)
                } else {
                    param.clone()
                };
                Exposed {
                    name: Exposed::member_name(&entry.name, param),
                    module: entry.module,
                    item: ItemRef::param(inner),
                    range: None,
                    hover: entry.hover.clone(),
                    grid: Some(GridOf {
                        name: entry.name.clone(),
                        key: entry.item.name.clone(),
                        param: param.clone(),
                        parts: params.len(),
                    }),
                }
            })),
            None => opened.push(entry.clone()),
        }
    }
    opened
}

/// `exposed`, a level's opened list, with each grid's members closed into
/// one grid entry, where its first member is. A grid is only ever edited
/// whole, so a grid with a part missing is a bug: a debug build stops on it,
/// and a release build still writes the whole entry, which a reader opens
/// with the missing part at its inner value.
pub(crate) fn close(exposed: &[Exposed]) -> Vec<Exposed> {
    debug_assert!(is_whole(exposed), "a grid on the surface is missing a part");
    let mut closed: Vec<Exposed> = Vec::with_capacity(exposed.len());
    for entry in exposed {
        let Some(grid) = &entry.grid else {
            closed.push(entry.clone());
            continue;
        };
        let written = closed
            .iter()
            .any(|e| e.is_grid() && e.name == grid.name && e.module == entry.module);
        if !written {
            closed.push(Exposed {
                name: grid.name.clone(),
                module: entry.module,
                item: ItemRef::grid(&grid.key),
                range: None,
                hover: entry.hover.clone(),
                grid: None,
            });
        }
    }
    closed
}

/// True when every grid in `exposed`, a level's opened list, has all of its
/// parts.
pub(crate) fn is_whole(exposed: &[Exposed]) -> bool {
    exposed
        .iter()
        .filter_map(|e| Some((e, e.grid.as_ref()?)))
        .all(|(entry, grid)| {
            let same = |e: &&Exposed| e.module == entry.module && e.grid.as_ref().is_some_and(|g| g.name == grid.name);
            exposed.iter().filter(same).count() == grid.parts
        })
}

/// The exposed list of `definition`, the definition of the instance
/// `module`, with each grid opened: [`open`] with the instance's values.
/// `table` is the patch's definitions, and `outer` the opened surface of
/// the level the instance is on. A grid whose parameters no build knows
/// opens by the names of the instance's values and by the parts that a
/// grid of `outer` routes into it, so a value set from further out has its
/// part on every level (unknown-modules.md).
pub(crate) fn of_instance(
    registry: &Registry,
    definition: &SubPatch,
    table: &BTreeMap<String, SubPatch>,
    module: &PatchModule,
    outer: &[Exposed],
) -> Vec<Exposed> {
    let routed = outer
        .iter()
        .filter(|e| e.module == module.id && e.grid.is_some())
        .filter_map(|e| e.param().map(str::to_string));
    let mut names: Vec<String> = module.params.keys().cloned().chain(routed).collect();
    names.sort();
    names.dedup();
    open(registry, &definition.modules, table, &definition.exposed, names.iter())
}

/// The members of the grid `entry` whose parameters no build knows, as the
/// instance's value names `values` name them: a grid on a placeholder, or
/// on a nested sub-patch whose own grid is on one. `None` for a grid that
/// can be known, and for a slot.
fn placeholder<'a>(
    registry: &Registry,
    modules: &[PatchModule],
    entry: &Exposed,
    values: impl Iterator<Item = &'a String>,
) -> Option<(Vec<String>, bool)> {
    let module = modules.iter().find(|m| m.id == entry.module)?;
    if module.slot.is_some() || (module.subpatch.is_none() && registry.resolve(&module.kind).is_ok()) {
        return None;
    }
    let named = values.filter_map(|name| name.strip_prefix(entry.name.as_str())?.strip_prefix(' '));
    let params: Vec<String> = named.map(str::to_string).collect();
    (!params.is_empty()).then_some((params, module.subpatch.is_some()))
}

/// The module's parameters behind the grid entry `entry` of a level with
/// `modules`, and whether a nested surface is between: a module's grid by
/// its key, or a nested instance's grid by its name there. `None` when it
/// cannot be known: a placeholder, a slot, a missing module or grid, or a
/// loop of definitions.
fn params(
    registry: &Registry,
    modules: &[PatchModule],
    table: &BTreeMap<String, SubPatch>,
    entry: &Exposed,
    depth: usize,
) -> Option<(Vec<String>, bool)> {
    let module = modules.iter().find(|m| m.id == entry.module)?;
    if module.slot.is_some() || depth > table.len() {
        return None;
    }
    let Some(key) = &module.subpatch else {
        let spec = registry.resolve(&module.kind).ok()?.crossing_grid(&entry.item.name)?;
        return Some((spec.params().map(str::to_string).collect(), false));
    };
    let definition = table.get(key)?;
    let inner = definition
        .exposed
        .iter()
        .find(|e| e.is_grid() && e.name == entry.item.name)?;
    let (params, _) = params(registry, &definition.modules, table, inner, depth + 1)?;
    Some((params, true))
}

/// Points the part of a grid `entry` at what `through`, the entry it went
/// through on a dissolved sub-patch, exposes: its grid then names the
/// grid that `through` is a part of (sub-patches.md, Dissolving).
pub(super) fn through(entry: &mut Exposed, through: &Exposed) {
    if let (Some(grid), Some(inner)) = (entry.grid.as_mut(), &through.grid) {
        grid.key = inner.key.clone();
    }
}

impl super::Hierarchy {
    /// The opened surface and the definition-side values of `definition`,
    /// the definition of the instance `module` on `level`, as read from a
    /// file. The level's own surface is read already.
    pub(super) fn opened(
        &self,
        registry: &Registry,
        definition: &SubPatch,
        table: &BTreeMap<String, SubPatch>,
        module: &PatchModule,
        level: &ModulePath,
    ) -> (Vec<Exposed>, BTreeMap<(u32, String), super::Stored>) {
        let outer = self.surface_items(level);
        let exposed = of_instance(registry, definition, table, module, outer);
        (exposed, super::defaults_of(definition, table, module, outer, registry))
    }

    /// Moves the whole grids that the surface of `level` exposes on the
    /// members `members` through the new sub-patch `key`, whose tile at
    /// `level` is `ilid` (sub-patches.md, Collapsing). Each grid becomes one
    /// grid of the new surface, named by the grid's name made free there,
    /// and the grid outside exposes that one, keeping its own names, so its
    /// values, assignments, and mappings stay. A part is never moved alone,
    /// which would leave a grid with a hole.
    pub(super) fn grids_inward(
        &mut self,
        graph: &Graph,
        level: &ModulePath,
        key: &str,
        ilid: u32,
        members: &BTreeSet<u32>,
    ) {
        let outer_key = self.instances.get(level).map(|i| i.key.clone());
        let outer = match &outer_key {
            Some(outer_key) => &self.definitions[outer_key].exposed,
            None => &self.top.exposed,
        };
        let mut grids: Vec<(String, Vec<Exposed>)> = Vec::new();
        for part in outer.iter().filter(|e| members.contains(&e.module)) {
            let Some(grid) = &part.grid else { continue };
            match grids.iter_mut().find(|(name, _)| *name == grid.name) {
                Some((_, parts)) => parts.push(part.clone()),
                None => grids.push((grid.name.clone(), vec![part.clone()])),
            }
        }
        let inside = level.child(ilid);
        for (grid, parts) in grids {
            let stored = |part: &Exposed| {
                let param = part.param()?;
                let defaults = outer_key.as_ref().map(|k| &self.definitions[k].defaults);
                match defaults.and_then(|d| d.get(&(part.module, param.to_string()))) {
                    Some(stored) => Some(stored.clone()),
                    None => {
                        let id = self.ids.get(&inside.child(part.module))?;
                        let value = graph.node(id)?.saved_param(param);
                        Some(Stored { value, range: None })
                    }
                }
            };
            let stored: Vec<Stored> = parts.iter().map(|p| stored(p).unwrap_or_default()).collect();
            let name = self.grid_inside(key, &parts, stored);
            let (outer, defaults) = match &outer_key {
                Some(outer_key) => {
                    let definition = self.definitions.get_mut(outer_key).expect("the enclosing definition");
                    (&mut definition.exposed, Some(&mut definition.defaults))
                }
                None => (&mut self.top.exposed, None),
            };
            let mut defaults = defaults;
            let ours =
                |e: &&mut Exposed| members.contains(&e.module) && e.grid.as_ref().is_some_and(|g| g.name == grid);
            for entry in outer.iter_mut().filter(ours) {
                let Some(of) = entry.grid.as_mut() else { continue };
                let inner = Exposed::member_name(&name, &of.param);
                if let (Some(defaults), Some(param)) = (defaults.as_deref_mut(), entry.item.as_param()) {
                    defaults.remove(&(entry.module, param.to_string()));
                    defaults.insert((ilid, inner.clone()), Stored::default());
                }
                of.key = name.clone();
                entry.module = ilid;
                entry.item = ItemRef::param(&inner);
            }
        }
    }

    /// Exposes `parts`, the parts of one grid on a surface outside, as one
    /// whole grid on the definition `key`, with `stored` as each part's own
    /// value there. Returns the grid's name there: the one outside, or that
    /// with a number after it, until every name made from it is free.
    fn grid_inside(&mut self, key: &str, parts: &[Exposed], stored: Vec<Stored>) -> String {
        let definition = self.definitions.get_mut(key).expect("the new definition");
        let first = parts[0].grid.as_ref().expect("a part of a grid");
        let free = |name: &str| {
            let names = parts
                .iter()
                .filter_map(|p| p.grid.as_ref())
                .map(|g| Exposed::member_name(name, &g.param));
            !definition.exposed.iter().any(|e| e.name == name)
                && names
                    .into_iter()
                    .all(|n| !definition.exposed.iter().any(|e| e.name == n))
        };
        let name = std::iter::once(first.name.clone())
            .chain((2..).map(|n| format!("{} {n}", first.name)))
            .find(|name| free(name))
            .expect("a free name");
        for (part, stored) in parts.iter().zip(stored) {
            let Some(grid) = &part.grid else { continue };
            if let Some(param) = part.item.as_param() {
                definition.defaults.insert((part.module, param.to_string()), stored);
            }
            definition.exposed.push(Exposed {
                hover: part.hover.clone(),
                name: Exposed::member_name(&name, &grid.param),
                module: part.module,
                item: part.item.clone(),
                range: None,
                grid: Some(GridOf {
                    name: name.clone(),
                    key: grid.key.clone(),
                    param: grid.param.clone(),
                    parts: grid.parts,
                }),
            });
        }
        name
    }
}
