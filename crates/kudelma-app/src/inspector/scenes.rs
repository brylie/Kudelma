//! Choosing the controls of a Scene without the canvas (`docs/design/scene.md`,
//! Choosing the controls): the **Scene** part of the inspector, and "Add to
//! Scene" on the menu of a control.
//!
//! Under the parameters of a tile, each Scene on the level has a list to add a
//! control from, and a line with an × for each control it holds. The inspector
//! of a Scene has a line for every control it holds.

use super::{Message, ids};
use crate::menus::MenuItem;
use crate::{App, Message as AppMessage};
use kudelma_canvas::ControlPart;
use kudelma_core::{MAX_SCENE_CONTROLS, ModuleId, SceneControl};
use kudelma_ui_core::UiId;
use serde::Serialize;

/// What the status line says of a control for a Scene that has no room.
const FULL: &str = "A Scene holds 64 controls";

/// One control, as the inspector names it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Held {
    /// Its label on the tile, or with its module's name in a Scene's own list.
    pub label: String,
    /// The module whose parameter it moves.
    pub module: u32,
    /// The parameter's place.
    pub index: usize,
}

/// What one Scene has to do with the tile that the inspector shows.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SceneRows {
    /// The Scene.
    pub scene: u32,
    /// Its name.
    pub name: String,
    /// True in the inspector of the Scene itself.
    pub own: bool,
    /// The controls of the tile that are not in it.
    pub free: Vec<Held>,
    /// The controls of the tile that are in it, or all of them.
    pub held: Vec<Held>,
}

/// The UI ID of the part for `scene` on tile `tile`.
fn part_id(tile: u32, scene: u32) -> UiId {
    ids::part(&ids::panel(tile), "scenes").with(scene)
}

/// The key of a line. It has the module, because a sub-patch shows the
/// controls of many.
pub(crate) fn line_key(held: &Held) -> String {
    format!("{}:{}", held.module, held.index)
}

/// The UI ID of the list to add a control from.
pub(crate) fn add_id(tile: u32, scene: u32) -> UiId {
    part_id(tile, scene).with("add")
}

/// The UI ID of a line's ×.
pub(crate) fn remove_id(tile: u32, scene: u32, held: &Held) -> UiId {
    part_id(tile, scene).with(line_key(held)).with("remove")
}

/// The message that adds or removes one control.
fn message(scene: u32, held: &Held, add: bool) -> AppMessage {
    AppMessage::Inspector(Message::SceneControls {
        scene,
        controls: vec![(held.module, held.index)],
        add,
    })
}

/// The parts of `rows` that a screen reader and the keys reach.
pub(super) fn items(tile: u32, rows: &[SceneRows]) -> Vec<crate::panel_actions::Item> {
    use crate::panel_actions::Item;
    rows.iter()
        .map(|row| {
            let add = (!row.free.is_empty()).then(|| Item::new(add_id(tile, row.scene)));
            let lines = row.held.iter().map(|held| {
                let id = remove_id(tile, row.scene, held);
                Item::button(id, Some(message(row.scene, held, false)))
            });
            Item::group(part_id(tile, row.scene), add.into_iter().chain(lines).collect())
        })
        .collect()
}

/// The message for option `index` of the list `id`.
pub(super) fn chose(tile: u32, rows: &[SceneRows], id: &UiId, index: usize) -> Option<AppMessage> {
    let row = rows.iter().find(|row| *id == add_id(tile, row.scene))?;
    Some(message(row.scene, row.free.get(index)?, true))
}

impl App {
    /// The Scenes on the level that is open, in the order of the patch.
    pub(crate) fn scenes_here(&self) -> Vec<ModuleId> {
        let session = &self.session;
        let here = |id: ModuleId| {
            let path = session.hierarchy.path_of(id);
            path.parent().is_some_and(|level| level == session.level)
        };
        let nodes = session.controller.graph().nodes();
        nodes
            .filter(|(id, node)| node.descriptor.role.scene_param().is_some() && here(*id))
            .map(|(id, _)| id)
            .collect()
    }

    /// What each Scene on the level has to do with `controls`, the controls of
    /// the tile that the inspector shows.
    pub(super) fn scene_rows(
        &self,
        names: &crate::modulation::Names<'_>,
        controls: impl Iterator<Item = (u32, String, usize)>,
    ) -> Vec<SceneRows> {
        let controller = &self.session.controller;
        let controls: Vec<Held> = controls
            .filter(|(module, _, index)| controller.check_scene_control(ModuleId(*module), *index).is_ok())
            .map(|(module, label, index)| Held { label, module, index })
            .collect();
        if controls.is_empty() {
            return Vec::new();
        }
        let split = |scene: ModuleId| {
            let holds = |held: &Held| self.scene_holds(scene, (held.module, held.index));
            let (held, free) = controls.iter().cloned().partition(holds);
            SceneRows {
                scene: scene.0,
                name: names.module(scene),
                own: false,
                free,
                held,
            }
        };
        self.scenes_here().into_iter().map(split).collect()
    }

    /// Every control of the Scene `id`, for its own inspector. `None` for any
    /// other module.
    pub(super) fn own_scene_rows(&self, id: u32) -> Option<SceneRows> {
        let session = &self.session;
        let graph = session.controller.graph();
        graph.node(ModuleId(id))?.descriptor.role.scene_param()?;
        let list = graph.scenes(ModuleId(id));
        let controls = list.into_iter().flat_map(|list| &list.controls);
        let line = |control: &SceneControl| {
            let (module, index) = (control.target.0, control.param);
            Held {
                label: crate::learn::param_name(&session.controller, &session.hierarchy, (module, index)),
                module,
                index,
            }
        };
        Some(SceneRows {
            scene: id,
            name: String::new(),
            own: true,
            free: Vec::new(),
            held: controls.map(line).collect(),
        })
    }

    /// True when `scene` holds the control.
    pub(crate) fn scene_holds(&self, scene: ModuleId, (module, index): (u32, usize)) -> bool {
        let list = self.session.controller.graph().scenes(scene);
        list.is_some_and(|list| {
            (list.controls.iter()).any(|control| control.target == ModuleId(module) && control.param == index)
        })
    }

    /// The controls that the widget moves which a Scene can hold: both of an
    /// XY pad or a range.
    pub(crate) fn scene_targets(&self, tile: u32, widget: usize) -> Vec<(u32, usize)> {
        let widget = crate::surface::WidgetIndex(widget);
        [ControlPart::Main, ControlPart::Second]
            .into_iter()
            .filter_map(|part| self.control_target(tile, widget, part))
            .filter(|target| {
                let controller = &self.session.controller;
                controller.check_scene_control(target.module, target.index).is_ok()
            })
            .map(|target| (target.module.0, target.index))
            .collect()
    }

    /// "Add to Scene", or "Remove from Scene", on the menu of a control. With
    /// several Scenes on the level each has an item with its name.
    pub(crate) fn scene_control_items(&self, tile: u32, widget: usize) -> Vec<MenuItem> {
        let controls = self.scene_targets(tile, widget);
        if controls.is_empty() {
            return Vec::new();
        }
        let scenes = self.scenes_here();
        let several = scenes.len() > 1;
        let names = crate::modulation::Names::new(self.session.controller.graph(), &self.session.hierarchy);
        let item = |scene: ModuleId| {
            let add = !controls.iter().all(|&control| self.scene_holds(scene, control));
            let name = if several {
                names.module(scene)
            } else {
                "Scene".to_string()
            };
            let label = if add {
                format!("Add to {name}")
            } else {
                format!("Remove from {name}")
            };
            MenuItem {
                id: crate::menus::tile_id(tile).with("scene").with(scene.0),
                label,
                description: None,
                key: None,
                checked: None,
                parted: false,
                message: Some(AppMessage::Inspector(Message::SceneControls {
                    scene: scene.0,
                    controls: controls.clone(),
                    add,
                })),
            }
        };
        scenes.into_iter().map(item).collect()
    }

    /// Adds controls to a Scene, or takes them out, as one undo step. A new one
    /// has its present value in every scene, so no scene sounds different.
    pub(crate) fn set_scene_controls(&mut self, scene: u32, controls: Vec<(u32, usize)>, add: bool) {
        self.overlays.close_tile_menu();
        let id = ModuleId(scene);
        let changes = |&control: &(u32, usize)| self.scene_holds(id, control) != add;
        let controls: Vec<_> = controls.into_iter().filter(changes).collect();
        let Some(&first) = controls.first() else {
            return;
        };
        let held = (self.session.controller.graph().scenes(id)).map_or(0, |list| list.controls.len());
        if add && held + controls.len() > MAX_SCENE_CONTROLS {
            self.alerts.warn(FULL.to_string());
            return;
        }
        let name = match controls.len() {
            1 => crate::learn::param_name(&self.session.controller, &self.session.hierarchy, first),
            count => format!("{count} controls"),
        };
        let focused = self.focus.clone();
        let step = if add {
            format!("add {name} to Scene")
        } else {
            format!("remove {name} from Scene")
        };
        let done = self.edit_scenes(scene, step, None, |controller, list| {
            if !add {
                list.controls
                    .retain(|control| !controls.contains(&(control.target.0, control.param)));
                return;
            }
            let count = list.count();
            for (module, param) in controls {
                let mut control = SceneControl {
                    target: ModuleId(module),
                    param,
                    values: Vec::new(),
                    curve: None,
                    now: None,
                };
                if let Some(now) = crate::scene_lists::saved_now(controller, &control) {
                    control.values = vec![now; count];
                    list.controls.push(control);
                }
            }
        });
        if done {
            let words = if add { "Added" } else { "Removed" };
            let way = if add { "to" } else { "from" };
            // In Pick mode the status line shows the count, so a screen reader
            // hears it with the result.
            let count = self.pick_count().map(|count| format!(". {count}")).unwrap_or_default();
            self.alerts.announce(format!("{words} {name} {way} Scene{count}"));
            self.keep_scene_focus(focused);
        }
    }

    /// When the change took away the part that had the focus, gives it to the
    /// first part left for a Scene, or else to the canvas.
    fn keep_scene_focus(&mut self, focused: Option<UiId>) {
        let parts = super::access::items(&self.inspector_model());
        let gone = focused.filter(|id| {
            id.is_under(&super::panel::inspector_id()) && crate::panel_actions::find(&parts, id).is_none()
        });
        let Some(tile) = self.session.selection.iter().next().copied().filter(|_| gone.is_some()) else {
            return;
        };
        // Only the parts of a Scene take the focus, and not the Scene's group.
        let groups: Vec<UiId> = self.scenes_here().iter().map(|scene| part_id(tile, scene.0)).collect();
        let all = parts.iter().flat_map(crate::panel_actions::Item::walk);
        let mut next = all
            .filter(|item| groups.contains(&item.id))
            .flat_map(|item| &item.children);
        self.effect(match next.next() {
            Some(item) => kudelma_ui::Effects::focus(item.id.clone()),
            None => kudelma_ui::Effects::unfocus(),
        });
    }
}

#[cfg(test)]
mod tests;
