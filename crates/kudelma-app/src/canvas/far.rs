//! What the canvas shows and says far out (zoom.md): each tile's name with
//! no number, its module's own icon, and the choice that picks it.
//!
//! The canvas decides the step from the zoom. The app keeps the words and
//! the icons ready at every zoom, since they cost one look at each tile, so
//! the first far frame has them. A choice that picks a module's icon, such
//! as an Oscillator's Shape, swaps that icon alone (ADR-0110).

use crate::App;
use kudelma_canvas::{FarTile, FarTiles};
use kudelma_core::{Controller, ModuleId};
use kudelma_patch::{Hierarchy, ModulePath};
use kudelma_picture::{Level, TileIcon};
use std::collections::BTreeMap;

/// The far steps of the level on screen.
#[derive(Debug, Default)]
pub(crate) struct Far {
    /// What each tile shows far out.
    pub(crate) tiles: FarTiles,
    /// True while the canvas is at a far step.
    pub(crate) shown: bool,
}

impl Far {
    /// The far steps of the level a patch opens on, before the canvas has
    /// drawn, so the first zoom out finds each tile's icon and name.
    pub(crate) fn new(controller: &Controller, hierarchy: &Hierarchy) -> Self {
        Self {
            tiles: FarTiles {
                key: 0,
                tiles: read_tiles(controller, hierarchy, ModulePath::root()),
            },
            shown: false,
        }
    }

    /// The entry of `module`'s tile, while the canvas is far out.
    pub(crate) fn shown_tile(&self, module: u32) -> Option<&FarTile> {
        self.tiles.tiles.get(&module).filter(|_| self.shown)
    }
}

/// The choice and the drawing of `icon`. A theme changes how a drawing looks
/// and not which one it is.
fn drawn(icon: Option<TileIcon>) -> (Option<&'static str>, Option<kudelma_style::Icon>) {
    let choice = icon.and_then(|icon| icon.choice());
    (choice, icon.and_then(|icon| icon.drawing(&kudelma_style::DARK)))
}

/// What each tile of `level` shows far out, as its module is set now, with
/// no live word.
fn read_tiles(controller: &Controller, hierarchy: &Hierarchy, level: ModulePath) -> BTreeMap<u32, FarTile> {
    let read = Level::tiles_of(controller, hierarchy, level).into_iter();
    read.map(|tile| {
        let (choice, icon) = drawn(Some(tile.icon));
        let shown = FarTile {
            name: tile.name,
            choice,
            live: None,
            icon,
        };
        (tile.id, shown)
    })
    .collect()
}

impl App {
    /// Reads the level's tiles again, after an edit. A live word that shows
    /// is kept until its 250 ms are over, and a new one gets a whole hold of
    /// its own (zoom.md, rule 22).
    pub(crate) fn refresh_far(&mut self) {
        let session = &self.session;
        let mut tiles = read_tiles(&session.controller, &session.hierarchy, session.level.clone());
        let held = &session.far.tiles.tiles;
        let mut new = false;
        for (id, now) in self.live_choices() {
            if let Some(tile) = tiles.get_mut(&id) {
                let word = held.get(&id).and_then(|shown| shown.live);
                new |= word.is_none();
                tile.live = Some(word.unwrap_or(now));
            }
        }
        if new {
            self.timers.start_over(crate::timers::Timer::ChoiceWords);
        }
        let far = &mut self.session.far.tiles;
        if far.tiles != tiles {
            far.tiles = tiles;
            far.key += 1;
        }
    }

    /// Shows each icon as its module and its choice are set now, on the
    /// small map too. Modulation of the choice swaps nothing. A choice that
    /// nothing moves any more says no live one.
    pub(crate) fn swap_icons(&mut self) {
        let mut swapped = false;
        let session = &mut self.session;
        session.patch_map.swap_icons(&session.controller, &session.hierarchy);
        for (&id, tile) in &mut session.far.tiles.tiles {
            let (choice, icon) = drawn(TileIcon::now(&session.controller, &session.hierarchy, id));
            if (choice, icon) != (tile.choice, tile.icon) {
                (tile.choice, tile.icon) = (choice, icon);
                swapped = true;
            }
        }
        if swapped {
            session.far.tiles.key += 1;
        }
        if session.far.tiles.tiles.values().any(|tile| tile.live.is_some()) && !self.icon_choices_move() {
            self.say_live_choices();
        }
    }

    /// The choices that modulation moves and that pick an icon on this
    /// level: each with its icon's tile, the module, and the parameter.
    fn moving_choices(&self) -> impl Iterator<Item = (u32, ModuleId, usize)> + '_ {
        let graph = self.session.controller.graph();
        graph
            .assignments()
            .filter(|(_, a)| a.enabled)
            .filter_map(move |(_, a)| {
                let descriptor = graph.node(a.target)?.descriptor;
                if kudelma_style::icon_param(descriptor.id)? != descriptor.params[a.param].name {
                    return None;
                }
                let tile = self.session.hierarchy.slot_of_part(a.target).unwrap_or(a.target);
                self.session.scene.module(tile.0)?;
                Some((tile.0, a.target, a.param))
            })
    }

    /// True while a far tile shows an icon whose choice modulation moves, so
    /// its words follow the live choice.
    pub(crate) fn icon_choices_move(&self) -> bool {
        self.session.far.shown && self.moving_choices().next().is_some()
    }

    /// The live choice of each tile whose choice modulation moves. Empty
    /// while the tiles show their parts, where nothing says it.
    fn live_choices(&self) -> BTreeMap<u32, &'static str> {
        if !self.session.far.shown {
            return BTreeMap::new();
        }
        let controller = &self.session.controller;
        self.moving_choices()
            .filter_map(|(tile, module, param)| {
                let spec = &controller.graph().node(module)?.descriptor.params[param];
                let position = controller.modulated(module, param)?;
                Some((tile, spec.choice_name(spec.denormalize(position))?))
            })
            .collect()
    }

    /// Gives each icon the live choice as it is now, for its words: "Saw,
    /// now Sine". Every 250 ms, so a fast modulator can still be read.
    pub(crate) fn say_live_choices(&mut self) {
        let live = self.live_choices();
        let far = &mut self.session.far.tiles;
        let mut changed = false;
        for (id, tile) in &mut far.tiles {
            let now = live.get(id).copied();
            changed |= tile.live != now;
            tile.live = now;
        }
        if changed {
            far.key += 1;
        }
    }

    /// The canvas went to the far steps or back: notes it, and says so once,
    /// politely, with the focused module at its new level (zoom.md, rule 20).
    pub(crate) fn far_changed(&mut self, far: bool) {
        self.session.far.shown = far;
        self.say_live_choices();
        self.timers.start_over(crate::timers::Timer::ChoiceWords);
        // A focused port has the focus again on the way in only if the
        // focus stayed on its module: an arrow to another tile moved it.
        if !far
            && let Some(port) = self.session.outline.focus_port
            && self.session.selection.iter().any(|&module| module != port.module)
        {
            self.session.outline.focus_port = None;
        }
        let view = if far { "Icons" } else { "Tiles" };
        let structure = &self.session.patch_map.structure;
        let module = self.focused_tile().or_else(|| {
            let mut selected = self.session.selection.iter();
            match (selected.next(), selected.next()) {
                (Some(&one), None) => Some(one),
                _ => None,
            }
        });
        let level = match module.and_then(|module| Some((module, structure.tiles.get(&module)?))) {
            Some((module, tile)) => {
                let about = crate::outline::neighbours(structure, module);
                // Its node's own words: with the choice its icon shows.
                let shown = self.session.far.shown_tile(module);
                let name = shown.map_or_else(|| tile.name.clone(), |shown| shown.with_choice(&tile.name));
                if about.is_empty() {
                    format!("{name}.")
                } else {
                    format!("{name}. {about}")
                }
            }
            // The counts of this level, not of the whole patch the status
            // bar counts, so it says which.
            None => format!(
                "{}. {}, {} at this level.",
                self.session.document.name(),
                crate::outline::count(structure.tiles.len(), "module"),
                crate::outline::count(structure.cables.len(), "cable"),
            ),
        };
        self.alerts.announce(format!("{view}. {level}"));
    }
}

#[cfg(test)]
mod tests;
