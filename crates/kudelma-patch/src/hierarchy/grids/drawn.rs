//! A whole control drawn on a surface, shown by its first part, on the module
//! the parts reach: a crossing grid, one widget for all of its parts
//! (panel-widgets.md, Crossing grid, Exposed on a surface), or a Scene, which
//! has four (scene.md, On the front panel).

use crate::flatten::ModulePath;
use crate::{Exposed, ItemIndex};
use kudelma_core::{CrossingSpec, Graph, ModuleId, SCENE_PARTS, WholeControl, WidgetKind};

/// True when the item `index` of `exposed` is the first part of its grid:
/// the one that stands for the whole grid on a surface.
pub(crate) fn first_part(exposed: &[Exposed], index: usize) -> bool {
    let Some(grid) = exposed.get(index).and_then(|e| e.grid.as_ref()) else {
        return false;
    };
    let module = exposed[index].module;
    !exposed[..index]
        .iter()
        .any(|e| e.module == module && e.grid.as_ref().is_some_and(|g| g.name == grid.name))
}

/// The index of the first part of the grid that the item `index` of
/// `exposed` is a part of.
pub(crate) fn first_of(exposed: &[Exposed], index: usize) -> Option<usize> {
    let grid = exposed.get(index)?.grid.as_ref()?;
    let module = exposed[index].module;
    exposed
        .iter()
        .position(|e| e.module == module && e.grid.as_ref().is_some_and(|g| g.name == grid.name))
}

/// The items of `exposed` that each have a widget of their own beside the
/// widget of `first`, the first part of a whole control: From, Position, and To
/// of a Scene, in the order of the keys. A crossing grid has none. It asks for
/// the names of the parts, which no crossing grid has, because the module
/// behind them is not always known.
pub(crate) fn beside(exposed: &[Exposed], first: usize) -> Vec<usize> {
    let Some(grid) = exposed.get(first).and_then(|e| e.grid.as_ref()) else {
        return Vec::new();
    };
    let part = |name: &str| {
        exposed.iter().position(|e| {
            e.module == exposed[first].module
                && (e.grid.as_ref()).is_some_and(|other| other.name == grid.name && other.param == name)
        })
    };
    let found: Vec<usize> = SCENE_PARTS.iter().filter_map(|name| part(name)).collect();
    if found.len() == SCENE_PARTS.len() && found[0] == first {
        found[1..].to_vec()
    } else {
        Vec::new()
    }
}

impl crate::hierarchy::Hierarchy {
    /// The flat module that the part `exposed` of a whole control on `level`'s
    /// surface reaches, and the module's control that has the part's
    /// parameter. `None` when the part reaches no module that has one, as on
    /// a module this build does not know: such a control is not drawn.
    pub fn whole_behind(
        &self,
        graph: &Graph,
        level: &ModulePath,
        exposed: &Exposed,
    ) -> Option<(ModuleId, WholeControl)> {
        exposed.grid.as_ref()?;
        let (module, param) = self.resolve_exposed(level, exposed)?;
        let node = graph.node(module).filter(|node| node.unknown.is_none())?;
        let mut controls = node.descriptor.whole_controls();
        let control = controls.find(|control| control.params().contains(&param.as_str()))?;
        Some((module, control))
    }

    /// For each item of `level`'s surface, the widget of the whole control it
    /// shows: the first part of one that can be drawn has it.
    pub(in crate::hierarchy) fn drawn_grids(&self, graph: &Graph, level: &ModulePath) -> Vec<Option<WidgetKind>> {
        let exposed = self.surface_items(level);
        (0..exposed.len())
            .map(|index| {
                if !first_part(exposed, index) {
                    return None;
                }
                let (_, control) = self.whole_behind(graph, level, &exposed[index])?;
                Some(control.widget())
            })
            .collect()
    }

    /// The flat module and the whole control that the item `item` of the
    /// sub-patch tile or front panel `instance` draws, when it is the first
    /// part of one that can be drawn.
    pub fn whole_at(&self, graph: &Graph, instance: ModuleId, item: ItemIndex) -> Option<(ModuleId, WholeControl)> {
        let level = self.surface_path(instance)?;
        let exposed = self.surface_items(level);
        first_part(exposed, item.0).then_some(())?;
        self.whole_behind(graph, level, &exposed[item.0])
    }

    /// [`Hierarchy::whole_at`] for a crossing grid.
    ///
    /// [`Hierarchy::whole_at`]: crate::Hierarchy::whole_at
    pub fn grid_at(
        &self,
        graph: &Graph,
        instance: ModuleId,
        item: ItemIndex,
    ) -> Option<(ModuleId, &'static CrossingSpec)> {
        match self.whole_at(graph, instance, item)? {
            (module, WholeControl::Crossings(spec)) => Some((module, spec)),
            _ => None,
        }
    }

    /// The Scene whose buttons the item `item` of `instance` draws, when it is
    /// the first part of a Scene's item (scene.md, On the front panel).
    pub fn scene_at(&self, graph: &Graph, instance: ModuleId, item: ItemIndex) -> Option<ModuleId> {
        match self.whole_at(graph, instance, item)? {
            (module, WholeControl::Scenes) => Some(module),
            _ => None,
        }
    }

    /// The part of the grid that the item `item` of `instance` draws that
    /// stands for the cell `cell`'s level, or with `mute` its mute.
    pub fn grid_cell(
        &self,
        graph: &Graph,
        instance: ModuleId,
        item: ItemIndex,
        cell: usize,
        mute: bool,
    ) -> Option<ItemIndex> {
        let (_, spec) = self.grid_at(graph, instance, item)?;
        let crossing = spec.cells.get(cell)?;
        let param = if mute { crossing.mute } else { crossing.level };
        let exposed = self.surface_items(self.surface_path(instance)?);
        let first = &exposed[item.0];
        let name = &first.grid.as_ref()?.name;
        let part = exposed.iter().position(|e| {
            e.module == first.module && e.grid.as_ref().is_some_and(|g| g.name == *name && g.param == param)
        })?;
        Some(ItemIndex(part))
    }
}
