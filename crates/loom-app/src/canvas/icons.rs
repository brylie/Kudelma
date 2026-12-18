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

/// What icons view's map was last built from, and the map.
#[derive(Debug, Default)]
pub(crate) struct Icons {
    /// The scene's generation, the level's key, and the style's
    /// fingerprint it was built for.
    built: Option<(u64, u64, u64)>,
    /// The map, while one is wanted.
    pub(crate) map: Option<IconMap>,
    /// True while the canvas shows icons view.
    pub(crate) shown: bool,
    /// Counts the maps built, so each has a key of its own.
    count: u64,
}

/// The map of `level` as `scene` shows its tiles, in `style`, with `key`.
pub(crate) fn icon_map(
    controller: &Controller,
    hierarchy: &Hierarchy,
    level: &ModulePath,
    scene: &Scene,
    style: &Style,
    key: u64,
) -> IconMap {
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
    let drawing = Drawing::placed(&level, style, &tight);
    let icons = level
        .tiles
        .iter()
        .zip(drawing.tiles)
        .map(|(tile, drawn)| IconTile {
            module: tile.id,
            square: drawn.square,
            name: drawn.lines,
            title: drawn.title,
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

impl App {
    /// Builds icons view's map when the canvas needs it: while it shows
    /// icons view, or is zoomed out past the edge on the way back in, so
    /// the map is there when the zoom passes the Reduced step. Farther in,
    /// the map is dropped. A map already built for this scene, level, and
    /// style is kept.
    pub(crate) fn refresh_icons(&mut self) {
        let style = self.drawn_style();
        let session = &mut self.session;
        let zoom = session.cameras.get(&session.level).map(|camera| camera.zoom);
        let wanted = session.icons.shown || zoom.is_some_and(|zoom| zoom < loom_canvas::tiles_edge());
        if !wanted {
            session.icons.map = None;
            session.icons.built = None;
            return;
        }
        let built = (session.scene.generation(), session.level_key, style.fingerprint());
        if session.icons.built == Some(built) {
            return;
        }
        session.icons.count += 1;
        session.icons.map = Some(icon_map(
            &session.controller,
            &session.hierarchy,
            &session.level,
            &session.scene,
            style,
            session.icons.count,
        ));
        session.icons.built = Some(built);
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
            None => format!(
                "{}. {}, {}.",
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
