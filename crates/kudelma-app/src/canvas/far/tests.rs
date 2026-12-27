//! The far steps in the app (zoom.md): how the names of the library patches
//! meet, and the change as the window shows it and a screen reader hears it.

use crate::ui_test::Ui;
use kudelma_canvas::{CanvasModel, FarPlace, FarTiles, Scene};
use kudelma_core::EngineConfig;
use kudelma_patch::ModulePath;
use kudelma_style::DARK;
use kudelma_ui_core::Rect;
use std::collections::{BTreeMap, BTreeSet};

mod choices;

/// A zoom in the icon and name step.
fn far_out() -> f32 {
    let zooms = DARK.detail_zooms();
    (zooms.far + zooms.names) / 2.0
}

/// One library patch's top level as the app opens it.
struct Opened {
    /// The file's name.
    name: String,
    /// The tiles as the canvas shows them, at the places saved in the file.
    scene: Scene,
    /// What they show far out.
    far: FarTiles,
}

/// Every patch in the library, opened as the app opens it.
fn library() -> Vec<Opened> {
    let folder = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut paths: Vec<_> = ["patch-library/patches", "examples/held"]
        .iter()
        .flat_map(|f| std::fs::read_dir(folder.join(f)).unwrap())
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|e| e == "ron"))
        .collect();
    paths.sort();
    paths
        .into_iter()
        .map(|path| {
            let patch = kudelma_patch::Patch::from_ron(&std::fs::read_to_string(&path).unwrap()).unwrap();
            let prepared = patch
                .prepare(kudelma_modules::registry(), EngineConfig::default(), None)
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
            let far = super::Far::new(controller, hierarchy).tiles;
            Opened {
                name: path.file_name().unwrap().to_string_lossy().into_owned(),
                scene,
                far,
            }
        })
        .collect()
}

/// True when `a` and `b` share more than a hair of area.
fn overlap(a: Rect, b: Rect) -> bool {
    a.intersection(b)
        .is_some_and(|both| both.size().width > 0.5 && both.size().height > 0.5)
}

/// In the library patches, at the zoom where names leave, at most 1 name in
/// 100 meets another name or another tile (zoom.md, Acceptance criteria).
/// Prints the number. No name has a number, and none is cut.
#[test]
fn library_names_keep_clear_of_each_other() {
    let opened = library();
    assert!(opened.len() > 40, "the library is read");
    let (mut names, mut met, mut smallest) = (0, Vec::new(), f32::MAX);
    for Opened { name, scene, far } in &opened {
        let none = BTreeSet::new();
        let model = CanvasModel::new(scene, &none).far_tiles(Some(far));
        let camera = kudelma_canvas::Camera {
            zoom: DARK.detail_zooms().names,
            ..kudelma_canvas::Camera::default()
        };
        let places: Vec<FarPlace> = model.far_places(camera);
        assert_eq!(places.len(), scene.modules().len(), "{name}: every tile has a place");
        for place in &places {
            names += 1;
            let words = place.lines.join(" ").replace("- ", "-");
            assert_eq!(words, far.tiles[&place.module].name, "{name}: the whole name");
            let title = &scene.module(place.module).unwrap().title;
            assert!(title.starts_with(&words), "{name}: {title} starts with {words}");
            let own = scene.module(place.module).unwrap().bounds();
            let own = own.width * camera.zoom - 2.0 * DARK.canvas.far.pad;
            assert!(
                place.under || place.name.width <= own + 0.01,
                "{name}: {words} keeps a margin in its tile: {} in {own}",
                place.name.width
            );
            smallest = smallest.min(place.size);
            let others = places.iter().filter(|other| other.module != place.module);
            let hit = others.into_iter().any(|other| {
                let tile = scene.module(other.module).unwrap().bounds();
                let on_screen = Rect::new(camera.to_screen(tile.position()), tile.size() * camera.zoom);
                overlap(place.name, other.name) || overlap(place.name, on_screen)
            });
            if hit {
                met.push(format!("{name}: {words}"));
            }
        }
    }
    println!(
        "{} of {names} names meet another name or tile; the smallest is {smallest} px",
        met.len()
    );
    assert!(met.len() * 100 <= names, "{} of {names}: {met:?}", met.len());
}

/// Zooming out past the far edge says so once, and leaves the patch, its
/// places, and the undo history as they were; zooming back in says that
/// (rules 1 and 20).
#[test]
fn zooming_out_says_so_once() {
    let mut ui = Ui::open("fm-feedback.ron");
    let _ = ui.redraw();
    let mut listener = crate::ui_test::announced::Listener::starts(&mut ui);
    let _ = listener.hears(&mut ui);
    let dirty = ui.app().session.edits.history.is_saved();
    let places = ui.app().session.positions.clone();
    let undo = ui.app().session.edits.history.len();

    ui.zoom_canvas(far_out());
    assert!(ui.app().session.far.shown, "far out");
    let heard = listener.hears(&mut ui);
    assert_eq!(heard.len(), 1, "said once: {heard:?}");
    assert!(heard[0].starts_with("Icons. "), "{heard:?}");

    ui.zoom_canvas(1.0);
    assert!(!ui.app().session.far.shown, "working tiles are back");
    let heard = listener.hears(&mut ui);
    assert_eq!(heard.len(), 1, "said once: {heard:?}");
    assert!(heard[0].starts_with("Tiles. "), "{heard:?}");
    assert_eq!(
        ui.app().session.edits.history.is_saved(),
        dirty,
        "no change to the patch (rule 1)"
    );
    assert_eq!(ui.app().session.edits.history.len(), undo, "no undo step (rule 1)");
    assert_eq!(ui.app().session.positions, places, "no module moved");
}

/// Far out a screen reader finds each module as one item where its tile is,
/// with no ports or controls inside, since none is drawn (rule 19).
#[test]
fn a_screen_reader_finds_each_tile_as_one_item() {
    let mut ui = Ui::open("fm-feedback.ron");
    for zoom in [far_out(), DARK.detail_zooms().names * 0.8] {
        ui.zoom_canvas(zoom);
        assert!(ui.app().session.far.shown, "far out");
        let view = ui.canvas();
        let tiles: Vec<(u32, Rect)> = {
            let modules = ui.app().session.scene.modules().iter();
            modules.map(|tile| (tile.id, tile.bounds())).collect()
        };
        let tree = ui.a11y_tree();
        for (module, bounds) in tiles {
            let id = crate::a11y::tree::tile_id(module);
            let node = tree.node_by_id(&id);
            let name = &ui.app().session.far.tiles.tiles[&module].name;
            assert_eq!(node.name().map(|heard| heard.starts_with(name)), Some(true));
            let at = view.rect_to_window(bounds);
            let heard = node.bounds().expect("the tile's place");
            assert!((heard.x0 - f64::from(at.x)).abs() < 1.0, "{name}: {heard:?} at {at:?}");
            assert!((heard.y0 - f64::from(at.y)).abs() < 1.0, "{name}: {heard:?} at {at:?}");
            assert_eq!(
                tree.parts_under(&id),
                std::slice::from_ref(&id),
                "{name}: nothing inside"
            );
        }
    }
}

/// A focused knob gives its focus to its module's tile on the way out,
/// and has it again on the way back in (rule 21).
#[test]
fn a_focused_knob_gives_its_focus_to_the_tile() {
    let mut ui = Ui::open("fm-feedback.ron");
    let snapshot = ui.app().ui_snapshot();
    let tile = snapshot
        .tiles
        .iter()
        .find(|tile| !tile.widgets.is_empty())
        .expect("a tile with a control");
    let module = tile.id;
    let knob = ui
        .app()
        .a11y_widget_ids(&snapshot)
        .get(module, 0)
        .expect("the control's UI ID")
        .clone();
    ui.app_mut().effect(kudelma_ui::Effects::focus(knob.clone()));
    ui.send(crate::Message::Tick);
    let _ = ui.redraw();
    assert_eq!(ui.canvas_focused_control(), Some((module, 0)));

    ui.zoom_canvas(far_out());
    assert!(ui.app().session.far.shown, "far out");
    let tile_node = crate::a11y::tree::tile_id(module);
    assert_eq!(
        ui.a11y_tree().focused().ui_id(),
        Some(&tile_node),
        "the tile has the focus"
    );

    ui.zoom_canvas(1.0);
    assert!(!ui.app().session.far.shown, "working tiles are back");
    assert_eq!(
        ui.canvas_focused_control(),
        Some((module, 0)),
        "the knob has the focus again"
    );
    assert_eq!(ui.a11y_tree().focused().ui_id(), Some(&knob));
}

/// A screen reader finds a module by its name far out, hears what feeds it,
/// and clicks it. Enter goes to it close up with its first control focused
/// (rules 17 and 19).
#[test]
fn enter_on_a_far_tile_reaches_its_first_knob() {
    use kudelma_ui_core::{Key, Modifiers};
    let mut ui = Ui::open("fm-feedback.ron");
    let snapshot = ui.app().ui_snapshot();
    let fed = |id: u32| ui.app().session.scene.cables().iter().any(|cable| cable.to.0 == id);
    let tile = snapshot
        .tiles
        .iter()
        .find(|tile| !tile.widgets.is_empty() && fed(tile.id))
        .expect("a fed tile with a control");
    let module = tile.id;
    let first = ui
        .app()
        .session
        .scene
        .module(module)
        .and_then(|tile| tile.panel.widgets.iter().position(|widget| widget.is_focus_stop()))
        .expect("its first control");
    ui.zoom_canvas(far_out());
    assert!(ui.app().session.far.shown, "far out");
    let name = ui.app().session.far.tiles.tiles[&module].name.clone();
    let tile_node = crate::a11y::tree::tile_id(module);
    let tree = ui.a11y_tree();
    let found = tree.node_by_id(&tile_node);
    assert_eq!(
        found.name().map(|heard| heard.starts_with(&name)),
        Some(true),
        "found by its name"
    );
    let heard = format!("{} {}", found.name().unwrap_or(""), found.description().unwrap_or(""));
    assert!(heard.contains("From "), "says what feeds it: {heard}");
    ui.a11y_action(&tile_node, accesskit::Action::Click);
    let _ = ui.redraw();
    assert_eq!(ui.app().session.selection, [module].into());
    let _ = ui.tap(Key::Enter, Modifiers::NONE);
    let _ = ui.redraw();
    assert!(!ui.app().session.far.shown, "working tiles are back");
    assert!(
        ui.canvas().camera.zoom >= DARK.detail_zooms().full - 1e-4,
        "{}",
        ui.canvas().camera.zoom
    );
    assert_eq!(ui.canvas_focused_control(), Some((module, first)));
    let knob = ui
        .app()
        .a11y_widget_ids(&ui.app().ui_snapshot())
        .get(module, first)
        .expect("the control's UI ID")
        .clone();
    assert_eq!(
        ui.a11y_tree().focused().ui_id(),
        Some(&knob),
        "the first knob has the focus"
    );
}

/// A focused port gives its focus to its module's tile on the way out,
/// with no click, and has it again on the way back in; after Tab to
/// another tile, it does not (rule 21).
#[test]
fn a_focused_port_gives_its_focus_to_the_tile() {
    use kudelma_ui_core::{Key, Modifiers};
    let mut ui = Ui::open("fm-feedback.ron");
    let ids = ui.app().a11y_widget_ids(&ui.app().ui_snapshot());
    let (module, port) = ids
        .ports
        .iter()
        .find(|((_, output, _), _)| *output)
        .map(|(&(module, ..), port)| (module, port.id.clone()))
        .expect("a module with an output");
    // A key takes the focus into the canvas, and a screen reader takes it
    // from there to the port.
    let _ = ui.tap(Key::Tab, Modifiers::NONE);
    let _ = ui.redraw();
    ui.a11y_action(&port, accesskit::Action::Focus);
    let _ = ui.redraw();
    let on_port = ui
        .a11y_tree()
        .focused()
        .ui_id()
        .cloned()
        .expect("the port has the focus");
    let tile_node = crate::a11y::tree::tile_id(module);
    assert_ne!(on_port, tile_node, "the port, not its tile");

    ui.zoom_canvas(far_out());
    assert!(ui.app().session.far.shown, "far out");
    assert_eq!(
        ui.a11y_tree().focused().ui_id(),
        Some(&tile_node),
        "the tile has the focus"
    );
    // So the tile has the ring and the name too (rule 13).
    assert_eq!(ui.app().focused_tile(), Some(module));
    assert_eq!(ui.app().focused_port(), None);

    ui.zoom_canvas(1.0);
    assert!(!ui.app().session.far.shown, "working tiles are back");
    assert_eq!(ui.a11y_tree().focused().ui_id(), Some(&on_port), "the port again");

    // Out again, and Tab to another tile: the port is let go.
    ui.zoom_canvas(far_out());
    ui.app_mut().session.selection = [module].into();
    let _ = ui.redraw();
    let _ = ui.tap(Key::Tab, Modifiers::NONE);
    let _ = ui.redraw();
    let moved = ui.app().session.selection.clone();
    assert!(moved.iter().any(|&m| m != module), "Tab went on: {moved:?}");
    ui.zoom_canvas(1.0);
    assert_ne!(ui.a11y_tree().focused().ui_id(), Some(&on_port), "the port is let go");
    assert_eq!(ui.app().session.outline.focus_port, None);
}

/// The hover text of a tile shows at once in the icon step, with the whole
/// name, and in the icon and name step only where a choice adds to it
/// (rule 10).
#[test]
fn the_icon_step_says_a_name_on_hover() {
    let mut ui = Ui::open("fm-feedback.ron");
    let zooms = DARK.detail_zooms();
    let (module, name) = {
        let tiles = &ui.app().session.far.tiles.tiles;
        let plain = tiles
            .iter()
            .find(|(_, tile)| tile.choice.is_none() && tile.icon.is_some());
        let (&module, tile) = plain.expect("a module with one icon");
        (module, tile.name.clone())
    };
    for (zoom, drawn) in [(zooms.names * 0.8, 1), (far_out(), 0)] {
        ui.zoom_canvas(zoom);
        ui.app_mut().session.selection.clear();
        let bounds = ui.app().session.scene.module(module).unwrap().bounds();
        let count = |ui: &mut Ui| {
            let painted = ui.view_text(crate::canvas::View::Canvas, &[]).expect("the canvas");
            let whole = |painted: &&kudelma_ui::paint::testing::Painted| matches!(painted, kudelma_ui::paint::testing::Painted::Text { text, .. } if *text == name);
            painted.iter().filter(whole).count()
        };
        let before = count(&mut ui);
        let at = ui.canvas().rect_to_window(bounds).center();
        ui.move_to(at);
        let _ = ui.redraw();
        assert_eq!(count(&mut ui) - before, drawn, "at {zoom}");
    }
}

/// Copy, paste, delete, undo, and adding a module from the browser do the
/// same at every step (rule 14). The pointer's gestures are tested in the
/// canvas (`gestures_are_the_same_at_every_step`).
#[test]
fn edits_are_the_same_at_every_step() {
    use kudelma_ui_core::{Key, Modifiers, Point};
    let command = Modifiers::platform_shortcut();
    for zoom in [1.0, far_out(), DARK.detail_zooms().names * 0.8] {
        let mut ui = Ui::open("subtractive.ron");
        ui.zoom_canvas(zoom);
        let modules = |ui: &Ui| ui.app().session.controller.graph().nodes().count();
        let before = modules(&ui);
        let select = kudelma_canvas::CanvasEvent::Select(vec![4]);
        let _ = ui.app_mut().send(crate::Message::Canvas(select));
        let corner = ui.canvas().bounds.position();
        ui.move_to(Point::new(corner.x + 8.0, corner.y + 8.0));

        ui.tap(Key::Character('c'), command);
        ui.tap(Key::Character('v'), command);
        assert_eq!(modules(&ui), before + 1, "pasted at {zoom}");
        ui.tap(Key::Delete, Modifiers::NONE);
        assert_eq!(modules(&ui), before, "deleted at {zoom}");
        ui.tap(Key::Character('z'), command);
        assert_eq!(modules(&ui), before + 1, "undone at {zoom}");
        ui.tap(Key::Character('a'), Modifiers::NONE);
        ui.typewrite("svf");
        ui.tap(Key::Enter, Modifiers::NONE);
        assert_eq!(modules(&ui), before + 2, "added at {zoom}");
        assert!(
            (ui.canvas().camera.zoom - zoom).abs() < 1e-4,
            "the zoom stays at {zoom}"
        );
    }
}
