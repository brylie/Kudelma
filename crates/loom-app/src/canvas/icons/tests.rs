//! Icons view in the app: the map of every library patch, and the change
//! of view as the window shows it and a screen reader hears it
//! (zoom-to-icons.md).

use super::icon_map;
use crate::ui_test::Ui;
use loom_canvas::{IconMap, Scene};
use loom_core::EngineConfig;
use loom_patch::ModulePath;
use loom_style::DARK;
use loom_ui_core::Rect;
use std::collections::BTreeMap;

/// The canvas size the fit is measured on (zoom-to-icons.md, What was
/// measured).
const SCREEN: (f32, f32) = (1280.0, 720.0);

/// One library patch's top level as the app opens it: its scene, with the
/// places saved in the file, and its icon map.
struct Opened {
    /// The file's name.
    name: String,
    /// The tiles as the canvas shows them.
    scene: Scene,
    /// Icons view's map of them.
    map: IconMap,
}

/// Every patch in the library, opened as the app opens it.
fn library() -> Vec<Opened> {
    let folder = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../patch-library/patches");
    let mut paths: Vec<_> = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|e| e == "ron"))
        .collect();
    paths.sort();
    paths
        .into_iter()
        .map(|path| {
            let patch = loom_patch::Patch::from_ron(&std::fs::read_to_string(&path).unwrap()).unwrap();
            let prepared = patch
                .prepare(loom_modules::registry(), EngineConfig::default(), None)
                .unwrap();
            let (mut positions, mut sizes) = (BTreeMap::new(), BTreeMap::new());
            for (id, layout) in prepared.hierarchy.layouts(&prepared.patch) {
                if let Some(at) = layout.position {
                    positions.insert(id.0, at);
                }
                if let Some(size) = layout.size {
                    sizes.insert(id.0, size);
                }
            }
            let controller = &prepared.parts.controller;
            let hierarchy = &prepared.hierarchy;
            crate::layout::auto_layout_levels(controller, hierarchy, &sizes, &mut positions);
            let root = ModulePath::root();
            let scene = crate::scene::build(controller, hierarchy, &root, &positions, &sizes);
            let map = icon_map(controller, hierarchy, &root, &scene, &DARK, 1);
            let again = icon_map(controller, hierarchy, &root, &scene, &DARK, 1);
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            assert_eq!(map, again, "{name}: the same patch gives the same map (rule 3)");
            Opened { name, scene, map }
        })
        .collect()
}

/// True when `a` and `b` share more than a hair of area.
fn overlap(a: Rect, b: Rect) -> bool {
    a.intersection(b)
        .is_some_and(|both| both.size().width > 0.5 && both.size().height > 0.5)
}

/// For every library patch: rule 1 holds for each pair of modules, no two
/// icons share a place, names have no number, and at most 10 of 100 lines
/// go behind an icon. Prints how many patches fit whole on a 1,280 by
/// 720 px canvas as tiles at the edge and as icons at 100%, the numbers
/// the spec's "What was measured" gives.
#[test]
fn library_patches_fit_in_icons_view() {
    let opened = library();
    assert!(opened.len() > 40, "the library is read");
    let (mut tiles_fit, mut icons_fit) = (0, 0);
    let (mut lines, mut behind) = (0, 0);
    for Opened { name, scene, map } in &opened {
        let squares: Vec<(u32, Rect, Rect)> = map
            .icons
            .iter()
            .map(|icon| {
                let tile = scene.module(icon.module).expect("an icon has a tile").bounds();
                (icon.module, tile, icon.square)
            })
            .collect();
        assert_eq!(squares.len(), scene.modules().len(), "{name}: one icon per tile");
        for (i, &(a, tile_a, icon_a)) in squares.iter().enumerate() {
            for &(b, tile_b, icon_b) in &squares[i + 1..] {
                assert!(!overlap(icon_a, icon_b), "{name}: icons {a} and {b} share a place");
                let order = |tile: (f32, f32), icon: (f32, f32), what: &str| {
                    if tile.0 < tile.1 {
                        assert!(
                            icon.0 <= icon.1,
                            "{name}: {a} is {what} of {b} as a tile, not as an icon"
                        );
                    }
                    if tile.1 < tile.0 {
                        assert!(
                            icon.1 <= icon.0,
                            "{name}: {b} is {what} of {a} as a tile, not as an icon"
                        );
                    }
                };
                order((tile_a.x, tile_b.x), (icon_a.x, icon_b.x), "left");
                order((tile_a.y, tile_b.y), (icon_a.y, icon_b.y), "above");
            }
        }
        for icon in &map.icons {
            let title = &scene.module(icon.module).unwrap().title;
            assert_eq!(&icon.title, title, "{name}: the whole name is the tile's");
            let drawn: Vec<&str> = icon.name.iter().map(|(_, line)| line.as_str()).collect();
            assert!(
                !drawn
                    .iter()
                    .any(|line| line.chars().any(|c| c.is_ascii_digit()) && !title.starts_with(*line)),
                "{name}: no number in {drawn:?} (rule 10)"
            );
        }
        for line in &map.lines {
            lines += 1;
            let points = loom_canvas::line_points(line);
            let (start, end) = (points[0], points[points.len() - 1]);
            let hit = |square: Rect| {
                let inner = square.expand(-2.0);
                !square.contains(start)
                    && !square.contains(end)
                    && !square.expand(1.0).contains(start)
                    && !square.expand(1.0).contains(end)
                    && points.iter().any(|&at| inner.contains(at))
            };
            if map.icons.iter().any(|icon| hit(icon.square)) {
                behind += 1;
            }
        }
        let bounds = scene.bounds().unwrap_or_default();
        let edge = loom_canvas::icons_edge();
        if bounds.size().width * edge <= SCREEN.0 && bounds.size().height * edge <= SCREEN.1 {
            tiles_fit += 1;
        }
        if map.size.width <= SCREEN.0 && map.size.height <= SCREEN.1 {
            icons_fit += 1;
        }
    }
    println!(
        "{} patches: {tiles_fit} fit as tiles at {:.1}%, {icons_fit} as icons at 100%; {behind} of {lines} lines behind an icon",
        opened.len(),
        loom_canvas::icons_edge() * 100.0
    );
    assert!(behind * 10 <= lines, "{behind} of {lines} lines go behind an icon");
    assert!(icons_fit >= tiles_fit, "icons view fits at least the patches tiles do");
}

/// Zooming out past the edge shows icons view, says so once, and leaves
/// the patch as it was; zooming back in shows the tiles and says that.
#[test]
fn zooming_out_shows_icons_and_says_so_once() {
    let mut ui = Ui::open("fm-feedback.ron");
    let _ = ui.redraw();
    let mut listener = crate::ui_test::announced::Listener::starts(&mut ui);
    let _ = listener.hears(&mut ui);
    let dirty = ui.app().session.edits.history.is_saved();
    let undo = ui.app().session.edits.history.len();

    ui.zoom_canvas(loom_canvas::icons_edge() * 0.8);
    let _ = ui.wake_after(loom_canvas::ICONS_MOVE * 2);
    assert!(ui.app().session.icons.shown, "icons view shows");
    assert!(ui.app().session.icons.map.is_some(), "with its map");
    let heard = listener.hears(&mut ui);
    assert_eq!(heard.len(), 1, "said once: {heard:?}");
    assert!(heard[0].starts_with("Icons. "), "{heard:?}");

    ui.zoom_canvas(1.0);
    let _ = ui.wake_after(loom_canvas::ICONS_MOVE * 2);
    assert!(!ui.app().session.icons.shown, "tiles view is back");
    assert!(ui.app().session.icons.map.is_none(), "the map is dropped past the edge");
    let heard = listener.hears(&mut ui);
    assert_eq!(heard.len(), 1, "said once: {heard:?}");
    assert!(heard[0].starts_with("Tiles. "), "{heard:?}");
    assert_eq!(
        ui.app().session.edits.history.is_saved(),
        dirty,
        "no change to the patch (rule 17)"
    );
    assert_eq!(ui.app().session.edits.history.len(), undo, "no undo step (rule 17)");
}

/// At the default zoom the app builds no map, so a patch played as tiles
/// never pays for icons view.
#[test]
fn no_map_at_the_default_zoom() {
    let mut ui = Ui::open("fm-feedback.ron");
    ui.zoom_canvas(1.0);
    assert!(ui.app().session.icons.map.is_none());
}
