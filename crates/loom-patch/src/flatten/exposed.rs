//! Exposed entries as the flattener reads them: what an entry stands for,
//! and a whole crossing grid opened into one member for each of its
//! parameters (sub-patches.md, Exposing; Exposing a whole crossing grid).

#![expect(
    clippy::disallowed_methods,
    reason = "edge: loom-patch works on the names a patch file saves (ADR-0080)"
)]

use super::*;
use crate::GridOf;

/// The flat parameter `param` of the member that `exposed` names. `Ok(None)`
/// when the member has it and nothing is behind it: an empty slot, or a part
/// without the optional parameter.
pub(super) fn exposed_target(
    members: &BTreeMap<u32, Member>,
    exposed: &Exposed,
    param: &str,
) -> Result<Option<(ModuleId, String)>, PatchError> {
    match members.get(&exposed.module) {
        Some(Member::Module(id, resolved)) => {
            // A placeholder cannot say whether it has the parameter;
            // the file says so (unknown-modules.md, rule 1).
            if resolved.unknown.is_none() && resolved.parameter_index(param).is_none() {
                return Err(PatchError::BadExposed {
                    name: exposed.name.clone(),
                    reason: format!("module {} has no parameter `{}`", exposed.module, param),
                });
            }
            Ok(Some((*id, param.to_string())))
        }
        Some(Member::Instance(child)) => match child.exposed.get(param) {
            Some(target) => Ok(Some(target.clone())),
            None if child.chains.contains_key(param) => Ok(None),
            None => Err(PatchError::BadExposed {
                name: exposed.name.clone(),
                reason: format!("sub-patch {} exposes no `{}`", exposed.module, param),
            }),
        },
        // A slot's role parameter, routed to its part. Nothing behind
        // it (an empty slot, or a part without the optional
        // parameter) makes no entry.
        Some(Member::Slot(slot)) => {
            if slot.role.param(param).is_none() {
                return Err(PatchError::BadExposed {
                    name: exposed.name.clone(),
                    reason: format!("slot {} has no role parameter `{}`", exposed.module, param),
                });
            }
            Ok(slot_param(members, slot, param))
        }
        Some(Member::Input(_) | Member::Output(_)) => Err(PatchError::BadExposed {
            name: exposed.name.clone(),
            reason: format!("module {} is a port and has no parameters", exposed.module),
        }),
        None => Err(PatchError::BadExposed {
            name: exposed.name.clone(),
            reason: format!("there is no module {}", exposed.module),
        }),
    }
}

/// A definition's exposed list with its grids opened, and the parameters of
/// each opened grid by its name. See [`open_grids`].
pub(super) type Opened = (Vec<Exposed>, BTreeMap<String, Vec<String>>);

/// The entries of a definition's `exposed` list with each grid opened into
/// its members, and the parameters of each opened grid by its name, for
/// the level outside to open a grid of this one. A grid on a placeholder
/// stays one entry: its parameters are not known (unknown-modules.md).
/// Refuses a grid its module does not have, an entry whose name another
/// has, and a grid entry that sets a parameter another entry sets.
pub(super) fn open_grids(members: &BTreeMap<u32, Member>, exposed: &[Exposed]) -> Result<Opened, PatchError> {
    let mut opened = Vec::with_capacity(exposed.len());
    let mut grids = BTreeMap::new();
    for entry in exposed {
        if !entry.is_grid() {
            opened.push(entry.clone());
            continue;
        }
        let Some((params, nested)) = grid_params(members, entry)? else {
            opened.push(entry.clone());
            continue;
        };
        for param in &params {
            let inner = if nested {
                Exposed::member_name(&entry.item.name, param)
            } else {
                param.clone()
            };
            opened.push(member(entry, param, inner));
        }
        grids.insert(entry.name.clone(), params);
    }
    check_names(exposed, &opened)?;
    check_overlap(members, &opened)?;
    Ok((opened, grids))
}

/// The member of the grid `entry` for the module's parameter `param`, set
/// through `inner`, the parameter or nested name it reaches.
fn member(entry: &Exposed, param: &str, inner: String) -> Exposed {
    Exposed {
        name: Exposed::member_name(&entry.name, param),
        module: entry.module,
        item: ItemRef::param(inner),
        range: None,
        hover: None,
        grid: Some(GridOf {
            name: entry.name.clone(),
            key: entry.item.name.clone(),
            param: param.to_string(),
        }),
    }
}

/// The module's parameters behind the grid entry `entry`, and whether they
/// are reached through a nested surface. `None` for a placeholder.
fn grid_params(members: &BTreeMap<u32, Member>, entry: &Exposed) -> Result<Option<(Vec<String>, bool)>, PatchError> {
    let key = &entry.item.name;
    let id = entry.module;
    let reason = match members.get(&id) {
        Some(Member::Module(_, resolved)) if resolved.unknown.is_some() => return Ok(None),
        Some(Member::Module(_, resolved)) => match resolved.descriptor.crossing_grid(key) {
            Some(spec) => return Ok(Some((spec.params().map(str::to_string).collect(), false))),
            None => format!(
                "names grid `{key}`, which module {id} ({}) does not have",
                resolved.descriptor.name
            ),
        },
        Some(Member::Instance(child)) => match child.grids.get(key) {
            Some(params) => return Ok(Some((params.clone(), true))),
            None => format!("names grid `{key}`, which sub-patch {id} does not expose"),
        },
        Some(Member::Slot(_)) => format!("module {id} is a slot, and grids inside a slot can't be exposed yet"),
        Some(Member::Input(_) | Member::Output(_)) => format!("module {id} is a port and has no grids"),
        None => format!("there is no module {id}"),
    };
    Err(PatchError::BadExposed {
        name: entry.name.clone(),
        reason,
    })
}

/// Refuses a grid's member whose name another entry has.
fn check_names(exposed: &[Exposed], opened: &[Exposed]) -> Result<(), PatchError> {
    for member in opened.iter().filter(|e| e.grid.is_some()) {
        if opened.iter().filter(|e| e.name == member.name).count() > 1 {
            let grid = member.grid.as_ref().map_or(&member.name, |grid| &grid.name);
            let entry = exposed.iter().find(|e| &e.name == grid).map_or(grid, |e| &e.name);
            return Err(PatchError::BadExposed {
                name: entry.clone(),
                reason: format!("it makes the name `{}`, which another item has", member.name),
            });
        }
    }
    Ok(())
}

/// Refuses two entries that set one inner parameter where one of them is a
/// grid's member. Two single entries may (sub-patches.md, Exposing).
fn check_overlap(members: &BTreeMap<u32, Member>, opened: &[Exposed]) -> Result<(), PatchError> {
    let origin = |e: &Exposed| e.grid.as_ref().map_or(e.name.clone(), |grid| grid.name.clone());
    for (i, first) in opened.iter().enumerate() {
        let Some(param) = first.param() else { continue };
        let later = opened[i + 1..]
            .iter()
            .filter(|e| e.module == first.module && e.param() == Some(param));
        for second in later {
            if first.grid.is_none() && second.grid.is_none() {
                continue;
            }
            let module = match members.get(&first.module) {
                Some(Member::Module(_, resolved)) => format!("module {} ({})", first.module, resolved.descriptor.name),
                _ => format!("sub-patch {}", first.module),
            };
            return Err(PatchError::ExposedOverlap {
                first: origin(first),
                second: origin(second),
                param: param.to_string(),
                module,
            });
        }
    }
    Ok(())
}

/// The entry that the instance value `name` sets: the single entry of that
/// name, or the member of a grid entry that `name` names, which a grid on
/// a placeholder keeps by the name it has. `modules` are the definition's.
pub(super) fn value_entry<'a>(
    ctx: &Context<'_>,
    modules: &[PatchModule],
    exposed: &'a [Exposed],
    name: &str,
) -> Option<Cow<'a, Exposed>> {
    if let Some(single) = exposed.iter().find(|e| e.name == name && !e.is_grid()) {
        return Some(Cow::Borrowed(single));
    }
    exposed.iter().filter(|e| e.is_grid()).find_map(|entry| {
        let param = name.strip_prefix(entry.name.as_str())?.strip_prefix(' ')?;
        let module = modules.iter().find(|m| m.id == entry.module)?;
        if module.slot.is_some() {
            return None;
        }
        if module.subpatch.is_some() {
            let inner = Exposed::member_name(&entry.item.name, param);
            return Some(Cow::Owned(member(entry, param, inner)));
        }
        // A placeholder keeps the value by its name (unknown-modules.md). A
        // grid the module does not have is refused, naming it, when the
        // definition is flattened.
        let known = ctx.registry.resolve(&module.kind).ok();
        if let Some(spec) = known.and_then(|d| d.crossing_grid(&entry.item.name)) {
            spec.params().find(|p| *p == param)?;
        }
        Some(Cow::Owned(member(entry, param, param.to_string())))
    })
}
