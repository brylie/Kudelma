//! Icons view's map of the level on screen (zoom-to-icons.md): the
//! tightened layout of the tiles' places, drawn with the library picture's
//! lines, handed to the canvas as plain data.
//!
//! It is worked out only while the canvas is zoomed out far enough to need
//! it, and again only when the scene, the level, or the style changes, so
//! a patch played at the default zoom never pays for it.

use crate::App;
use loom_canvas::{IconLine, IconMap, IconStep, IconTile, Scene};
use loom_core::Controller;
use loom_patch::{Hierarchy, ModulePath};
use loom_picture::{Drawing, Level, Step, Tight, TightRoom};
use loom_style::Style;
use loom_ui_core::Rect;

/// Icons view's map, and what it was built from.
#[derive(Debug, Default)]
pub(crate) struct Icons {
    /// The scene's generation, the level's key, and the style's
    /// fingerprint last looked at, so a scene that did not change is not
    /// looked at again.
    looked: Option<(u64, u64, u64)>,
    /// What the map shown or asked for is drawn from: the level as the
    /// picture sees it, the tiles' places, and the style's fingerprint. A
    /// change elsewhere, such as a value, builds no new map (rule 4).
    from: Option<(Level, Vec<Rect>, u64)>,
    /// The map, while one is wanted.
    pub(crate) map: Option<IconMap>,
    /// True while the canvas shows icons view.
    pub(crate) shown: bool,
    /// The last map asked for. Its number is the map's key, and a map that
    /// comes back for an older one is dropped.
    request: u64,
}

/// What `level` holds as `scene` shows its tiles: the level as the picture
/// sees it, the tiles' places in its order, and the tightened layout.
fn plan(
    controller: &Controller,
    hierarchy: &Hierarchy,
    level: &ModulePath,
    scene: &Scene,
) -> (Level, Vec<Rect>, Tight) {
    let mut level = Level::of(controller, hierarchy, level.clone());
    // Only what the canvas shows: a tile it has no place for has no icon.
    level.tiles.retain(|tile| scene.module(tile.id).is_some());
    let rects: Vec<Rect> = level
        .tiles
        .iter()
        .filter_map(|tile| scene.module(tile.id).map(|module| module.bounds()))
        .collect();
    let at = |id: u32| level.tiles.iter().position(|tile| tile.id == id);
    let pairs: Vec<(usize, usize)> = level
        .links
        .iter()
        .filter_map(|link| Some((at(link.from)?, at(link.to)?)))
        .collect();
    let room = TightRoom {
        column_gap: loom_style::tile::COLUMN_GAP,
        row_gap: loom_style::tile::ROW_GAP,
    };
    let tight = Tight::new(&rects, &pairs, room);
    (level, rects, tight)
}

/// The map of `level` in the `tight` layout, in `style`, with `key`. The
/// lines take the time: this runs as background work in the app.
fn draw(level: &Level, tight: &Tight, style: &Style, key: u64) -> IconMap {
    let drawing = Drawing::placed(level, style, tight);
    let icons = level
        .tiles
        .iter()
        .zip(drawing.tiles)
        .map(|(tile, drawn)| IconTile {
            module: tile.id,
            square: drawn.square,
            name: drawn.lines,
            // The hover text shows the name alone (rule 20).
            title: tile.name.clone(),
            icon: drawn.icon,
        })
        .collect();
    let lines = drawing
        .lines
        .into_iter()
        .map(|line| IconLine {
            start: line.start,
            steps: line
                .steps
                .into_iter()
                .map(|step| match step {
                    Step::Line(to) => IconStep::Line(to),
                    Step::Curve(points) => IconStep::Curve(points),
                })
                .collect(),
            colour: line.colour,
            width: line.width,
            dash: line.dash,
        })
        .collect();
    IconMap {
        key,
        size: drawing.size,
        text_size: drawing.text_size,
        icons,
        lines,
    }
}

/// The map of `level` as `scene` shows its tiles, in `style`, with `key`,
/// built at once.
#[cfg(test)]
pub(crate) fn icon_map(
    controller: &Controller,
    hierarchy: &Hierarchy,
    level: &ModulePath,
    scene: &Scene,
    style: &Style,
    key: u64,
) -> IconMap {
    let (level, _, tight) = plan(controller, hierarchy, level, scene);
    draw(&level, &tight, style, key)
}

impl App {
    /// Asks for icons view's map when the canvas needs it: while it shows
    /// icons view, or is zoomed out past the edge on the way back in, so
    /// the map is there when the zoom passes the Reduced step. Farther in,
    /// the map is dropped. The lines take long to work out in a large
    /// patch, so the map is built as background work, and the canvas
    /// shows the tiles, or the map it had, until it comes.
    pub(crate) fn refresh_icons(&mut self) {
        let style = self.drawn_style();
        let icons = &mut self.session.icons;
        let zoom = self.session.cameras.get(&self.session.level).map(|camera| camera.zoom);
        let wanted = icons.shown || zoom.is_some_and(|zoom| zoom < loom_canvas::tiles_edge());
        if !wanted {
            icons.map = None;
            icons.looked = None;
            icons.from = None;
            // A map still being built is dropped when it comes.
            icons.request += 1;
            return;
        }
        let looked = (
            self.session.scene.generation(),
            self.session.level_key,
            style.fingerprint(),
        );
        if icons.looked == Some(looked) {
            return;
        }
        icons.looked = Some(looked);
        let (level, rects, tight) = plan(
            &self.session.controller,
            &self.session.hierarchy,
            &self.session.level,
            &self.session.scene,
        );
        let from = (level, rects, style.fingerprint());
        if icons.from.as_ref() == Some(&from) {
            return;
        }
        let level = from.0.clone();
        icons.from = Some(from);
        icons.request += 1;
        let request = icons.request;
        self.effect(loom_ui::Effects::job(move |waker| {
            let map = draw(&level, &tight, style, request);
            let _ = waker.send(crate::Message::IconMap {
                request,
                map: Box::new(map),
            });
        }));
    }

    /// Icons view's map for `request` came: it is shown, unless a newer
    /// one was asked for or icons view is no longer wanted.
    pub(crate) fn icon_map_built(&mut self, request: u64, map: IconMap) {
        if request == self.session.icons.request {
            self.session.icons.map = Some(map);
        }
    }

    /// The canvas went to icons view or back: notes it, and says so once,
    /// politely, with the focused module at its new level (zoom-to-icons.md,
    /// rule 19).
    pub(crate) fn icons_view_changed(&mut self, icons: bool) {
        self.session.icons.shown = icons;
        self.refresh_icons();
        let view = if icons { "Icons" } else { "Tiles" };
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
                if about.is_empty() {
                    format!("{}.", tile.name)
                } else {
                    format!("{}. {about}", tile.name)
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
