//! Pick mode (`docs/design/scene.md`, Picking on the canvas): while it is on,
//! touching a control puts it into a Scene, or takes it out.
//!
//! What a press does to the list is in `inspector/scenes.rs`, which the menu of
//! a control and the inspector use too. So each way has the same limits and the
//! same undo step.

use crate::menus::MenuItem;
use crate::{App, Message};
use kudelma_canvas::{CanvasEvent, ControlPart, PickView};
use kudelma_core::ModuleId;

/// What the status line says of a control that no Scene can hold.
const NOT_IN_A_SCENE: &str = "This control cannot be in a Scene.";
/// What it says of a crossing grid, which has many controls in one widget.
const CROSSINGS: &str = "Each crossing has a level and a mute. Add each one in the inspector.";
/// What it says of a part that is no control of its own: a handle of a face, a
/// step, or a point of a curve.
const KNOBS_INSTEAD: &str = "Pick the knobs on this tile instead.";
/// What a screen reader hears when the mode ends.
const ENDED: &str = "Picking ended.";

/// What a click on a control does in Pick mode, for a screen reader.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Pickable {
    /// The Scene holds the control: a click lets it go.
    InScene,
    /// The Scene does not hold it: a click picks it.
    NotInScene,
    /// No Scene can hold it: a click says why.
    Cannot,
}

/// Pick mode's state. View state: it is in no file and in no undo step, and it
/// goes with the session, so New and Open end it.
#[derive(Debug, Default)]
pub(crate) struct Picking {
    /// The Scene that is picked for, while the mode is on.
    scene: Option<ModuleId>,
    /// Built again when the patch, the level, or the list changes.
    view: PickView,
}

impl Picking {
    /// The Scene that is picked for, while the mode is on.
    pub(crate) fn scene(&self) -> Option<ModuleId> {
        self.scene
    }

    /// What the canvas shows while the mode is on.
    pub(crate) fn shown(&self) -> Option<&PickView> {
        self.scene.map(|_| &self.view)
    }

    /// What a click on a control does while the mode is on.
    pub(crate) fn pickable(&self, tile: u32, widget: usize) -> Option<Pickable> {
        Some(match self.shown()?.controls.get(&(tile, widget)) {
            Some(true) => Pickable::InScene,
            Some(false) => Pickable::NotInScene,
            None => Pickable::Cannot,
        })
    }
}

impl App {
    /// True in the modes where touching a control does not change its value:
    /// MIDI learn and Pick.
    pub(crate) fn touch_is_safe(&self) -> bool {
        self.session.learn.is_on() || self.session.picking.scene.is_some()
    }

    /// Ends the one of those modes that is on.
    pub(crate) fn end_safe_touch(&mut self) {
        if self.session.learn.is_on() {
            self.stop_learning();
        } else {
            self.stop_picking();
        }
    }

    /// A press on Pick of the Scene on `tile`: starts the mode for it, or ends
    /// it when it is on for that Scene.
    pub(crate) fn press_pick(&mut self, tile: u32) {
        let scene = ModuleId(crate::surface::part_tile(&self.session.hierarchy, tile));
        if self.session.picking.scene == Some(scene) {
            self.stop_picking();
            return;
        }
        // A touch does one thing at a time.
        if self.session.learn.is_on() {
            self.session.learn.stop();
            self.refresh_learn();
        }
        self.close_slider_gesture();
        self.session.picking.scene = Some(scene);
        self.session.dock.notes.let_go_for_a_mode();
        self.refresh_picking();
        self.fill_scene_lists();
        if let Some(line) = self.pick_line() {
            self.alerts.announce(line);
        }
    }

    /// Ends the mode.
    pub(crate) fn stop_picking(&mut self) {
        self.session.picking = Picking::default();
        self.refresh_picking();
        self.fill_scene_lists();
        self.alerts.announce(ENDED);
    }

    /// Rebuilds what the canvas and the status line show, after the patch, the
    /// level, or the list changed. A Scene that is no longer on the open level
    /// ends the mode.
    pub(crate) fn refresh_picking(&mut self) {
        let Some(scene) = self.session.picking.scene else {
            self.alerts.set_picking(None);
            return;
        };
        if !self.scenes_here().contains(&scene) {
            self.stop_picking();
            return;
        }
        let session = &self.session;
        let tiles = session.scene.modules().iter();
        let on_tiles = tiles.flat_map(|tile| (0..tile.panel.widgets.len()).map(|widget| (tile.id, widget)));
        // The controls of the panel in the Panel pane stand for those of tiles.
        let panel = session.hierarchy.surface_tile(&session.level).into_iter();
        let on_panel = panel.flat_map(|id| {
            crate::surface::surface_widgets(&session.hierarchy, id).map(move |(widget, _)| (id.0, widget.0))
        });
        let controls = on_tiles
            .chain(on_panel)
            .filter_map(|(tile, widget)| {
                let targets = self.scene_targets(tile, widget);
                let held = targets.iter().all(|&target| self.scene_holds(scene, target));
                (!targets.is_empty()).then_some(((tile, widget), held))
            })
            .collect();
        self.session.picking.view = PickView { controls };
        self.alerts.set_picking(self.pick_line());
    }

    /// What the status line says while the mode is on.
    fn pick_line(&self) -> Option<String> {
        let scene = self.session.picking.scene?;
        let graph = self.session.controller.graph();
        let name = crate::modulation::Names::new(graph, &self.session.hierarchy).module(scene);
        let count = self.pick_count().map(|count| format!(": {count}")).unwrap_or_default();
        Some(format!("Picking for {name}{count}. Escape ends."))
    }

    /// How many controls the Scene holds while the mode is on: "5 controls".
    /// `None` for none, because the app does not write of what is not there.
    pub(crate) fn pick_count(&self) -> Option<String> {
        let list = self.session.controller.graph().scenes(self.session.picking.scene?)?;
        let count = Some(list.controls.len()).filter(|&count| count > 0)?;
        Some(crate::bars::counted(count, "control", "controls"))
    }

    /// Picks what `widget` of `tile` moves, or all that the tile shows, with one
    /// press and one undo step. When the Scene holds all of it already, it lets
    /// it go.
    pub(crate) fn pick_press(&mut self, tile: u32, widget: Option<usize>) {
        self.overlays.close_tile_menu();
        let Some(scene) = self.session.picking.scene else {
            return;
        };
        let targets = match widget {
            // The player can always stop the song (scene.md, Picking on the
            // canvas).
            Some(widget) if self.is_run(tile, widget) => return self.toggle_run(),
            Some(widget) => self.scene_targets(tile, widget),
            None => self.shown_targets(tile),
        };
        if targets.is_empty() {
            // A warning, because it shows over the mode's line and is spoken.
            self.alerts.warn(self.pick_refusal(tile, widget));
            return;
        }
        let add = !targets.iter().all(|&target| self.scene_holds(scene, target));
        self.set_scene_controls(scene.0, targets, add);
    }

    /// Why `widget` of `tile` cannot be picked, and what to do instead.
    fn pick_refusal(&self, tile: u32, widget: Option<usize>) -> &'static str {
        let part = |part| {
            widget
                .is_some_and(|widget| (self.control_target(tile, crate::surface::WidgetIndex(widget), part)).is_some())
        };
        if part(ControlPart::Level(0)) {
            CROSSINGS
        } else if !part(ControlPart::Main) && !self.shown_targets(tile).is_empty() {
            KNOBS_INSTEAD
        } else {
            NOT_IN_A_SCENE
        }
    }

    /// True for the Transport's Run switch, on its tile or on a panel.
    pub(crate) fn is_run(&self, tile: u32, widget: usize) -> bool {
        let target = self.control_target(tile, crate::surface::WidgetIndex(widget), ControlPart::Main);
        let target = target.map(|target| (target.module, target.index));
        target.is_some() && target == crate::transport_run(&self.session.controller)
    }

    /// The controls that `tile` shows now and that a Scene can hold, each once.
    fn shown_targets(&self, tile: u32) -> Vec<(u32, usize)> {
        let widgets = (self.shown_tile(tile)).map_or(&[][..], |shown| &shown.panel.widgets);
        let shown = widgets.iter().enumerate().filter(|(_, w)| !w.hidden && w.is_control());
        let mut targets = Vec::new();
        for target in shown.flat_map(|(widget, _)| self.scene_targets(tile, widget)) {
            if !targets.contains(&target) {
                targets.push(target);
            }
        }
        targets
    }

    /// While the mode is on, the item of a tile's menu that does what a press on
    /// its name does, for the keys and a screen reader.
    pub(crate) fn pick_all_item(&self, tile: u32) -> Option<MenuItem> {
        let scene = self.session.picking.scene?;
        let targets = self.shown_targets(tile);
        if targets.is_empty() {
            return None;
        }
        let all = targets.iter().all(|&target| self.scene_holds(scene, target));
        let label = if all {
            "Let go of all controls"
        } else {
            "Pick all controls"
        };
        Some(MenuItem {
            id: crate::menus::tile_id(tile).with("pick_all"),
            label: label.to_string(),
            description: None,
            key: None,
            checked: None,
            parted: false,
            message: Some(Message::Canvas(CanvasEvent::Pick {
                module: tile,
                widget: None,
            })),
        })
    }
}

#[cfg(test)]
mod tests;
