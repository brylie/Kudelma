//! A whole crossing grid in the hierarchy: opened into one member entry for
//! each of its parameters when a patch is read, and closed into one entry
//! again when it is written (sub-patches.md, Exposing a whole crossing
//! grid). The flattener opens the file's entry the same way, and is the
//! one that refuses a bad one.

#![expect(
    clippy::disallowed_methods,
    reason = "edge: loom-patch works on the names a patch file saves (ADR-0080)"
)]

use crate::{Exposed, GridOf, ItemRef, PatchModule, SubPatch};
use loom_core::Registry;
use std::collections::BTreeMap;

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
                    }),
                }
            })),
            None => opened.push(entry.clone()),
        }
    }
    opened
}

/// `exposed`, a level's opened list, with each grid's members closed into
/// one grid entry, where its first member is.
pub(crate) fn close(exposed: &[Exposed]) -> Vec<Exposed> {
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

/// The members of the grid `entry` on a placeholder that the instance's
/// value names `values` name, or `None` for a module this build has.
fn placeholder<'a>(
    registry: &Registry,
    modules: &[PatchModule],
    entry: &Exposed,
    values: impl Iterator<Item = &'a String>,
) -> Option<(Vec<String>, bool)> {
    let module = modules.iter().find(|m| m.id == entry.module)?;
    if module.slot.is_some() || module.subpatch.is_some() || registry.resolve(&module.kind).is_ok() {
        return None;
    }
    let named = values.filter_map(|name| name.strip_prefix(entry.name.as_str())?.strip_prefix(' '));
    let params: Vec<String> = named.map(str::to_string).collect();
    (!params.is_empty()).then_some((params, false))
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
