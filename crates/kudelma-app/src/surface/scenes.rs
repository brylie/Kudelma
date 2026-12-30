//! The scenes of a Scene on a surface (scene.md, On the front panel): one item
//! with four widgets, which are the buttons with their words, From, Position,
//! and To.

use super::*;
use kudelma_core::{SCENE_ITEM_PLACES, SCENE_ITEM_SIZE, SCENE_PARTS};
use std::ops::Range;

/// The Scene whose scenes the widget `widget` of `tile` shows, on the Scene's
/// own tile or on a surface. `None` for any other widget.
pub(crate) fn scene_behind(graph: &Graph, hierarchy: &Hierarchy, tile: u32, widget: usize) -> Option<ModuleId> {
    let tile = ModuleId(part_tile(hierarchy, tile));
    match graph.node(tile) {
        Some(node) => {
            let shown = node.descriptor.panel.widgets.get(widget)?;
            matches!(shown.kind, WidgetKind::Scenes).then_some(tile)
        }
        None => hierarchy.scene_at(graph, tile, item_of(hierarchy, tile, WidgetIndex(widget))?),
    }
}

/// Every surface that shows the scenes of a Scene: the tile that draws it, the
/// widget of its buttons, and the Scene. The surface of a slot's part is on the
/// slot's tile and, while the part is open, in the Panel pane.
pub(crate) fn scenes_on_surfaces(graph: &Graph, hierarchy: &Hierarchy) -> Vec<(u32, usize, ModuleId)> {
    // Most patches have no Scene, and this is asked on every refresh.
    if !graph
        .nodes()
        .any(|(_, node)| node.descriptor.role.scene_param().is_some())
    {
        return Vec::new();
    }
    let mut found = Vec::new();
    for instance in instances(hierarchy) {
        for (widget, item) in surface_widgets(hierarchy, instance) {
            let Some(scene) = hierarchy.scene_at(graph, instance, item) else {
                continue;
            };
            let tiles = hierarchy.slot_of_part(instance).into_iter().chain([instance]);
            found.extend(tiles.map(|tile| (tile.0, widget.0, scene)));
        }
    }
    found
}

/// True for `exposed` when it is a part of a Scene's item. It asks for the
/// part's name, because the module behind it is not always known.
pub(crate) fn is_scene_part(exposed: &Exposed) -> bool {
    (exposed.grid.as_ref()).is_some_and(|grid| SCENE_PARTS.contains(&grid.param.as_str()))
}

/// The widgets of each item of a surface, from where each widget stands.
pub(super) fn items_of(places: &[WidgetPlace]) -> Vec<Range<usize>> {
    let mut items: Vec<Range<usize>> = Vec::new();
    for (widget, place) in places.iter().enumerate() {
        match items.last_mut().filter(|_| place.part > 0) {
            Some(item) => item.end = widget + 1,
            None => items.push(widget..widget + 1),
        }
    }
    items
}

/// The size of an item with these `widgets`.
pub(super) fn item_size(widgets: &[WidgetView]) -> (u8, u8) {
    match widgets {
        [one] => one.size(),
        _ => SCENE_ITEM_SIZE,
    }
}

/// Puts the item with these `widgets` at `at`: a Scene's parts have places of
/// their own inside it.
pub(super) fn place_item(widgets: &mut [WidgetView], at: (u8, u8)) {
    if let [one] = widgets {
        (one.x, one.y) = at;
        return;
    }
    for (widget, (inside, size)) in widgets.iter_mut().zip(SCENE_ITEM_PLACES) {
        (widget.x, widget.y) = (at.0.saturating_add(inside.0), at.1.saturating_add(inside.1));
        widget.given_size = Some(size);
    }
}
