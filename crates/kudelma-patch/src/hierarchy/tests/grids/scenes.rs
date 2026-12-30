//! The buttons and the bar of a Scene as one item of a surface (scene.md, On
//! the front panel): one entry and one widget in the file, and four widgets
//! where it is drawn.

use super::*;
use crate::hierarchy::WidgetPlace;
use crate::{ItemIndex, ItemRef, PanelKind};
use kudelma_core::{SCENE_ITEM_SIZE, SCENE_PARTS, WidgetKind};
use kudelma_modules::ui::SCENE;

/// A patch with a filter, and a Scene whose From is on the front panel alone.
/// `front` is the rest of the front panel.
fn patch(front: &str) -> String {
    format!(
        r#"Patch(
    version: 1,
    metadata: Metadata(name: "Set"),
    modules: [
        PatchModule(id: 3, kind: "core.control.scene@1"),
        PatchModule(id: 4, kind: "core.filter.multimode@2"),
    ],
    {front}
)"#
    )
}

/// The two knobs of a designed panel, with the scenes between them.
const DESIGNED: &str = r#"exposed: [
        Exposed(name: "Cutoff", module: 4, param: "cutoff"),
        Exposed(name: "Scenes", module: 3, control: "scenes"),
        Exposed(name: "Resonance", module: 4, param: "resonance"),
    ],
    panel: Some(Panel(size: (30, 16), widgets: [
        Widget(kind: Knob, at: (0, 0), bind: "Cutoff"),
        Widget(kind: Scenes, at: (2, 4), bind: "Scenes"),
        Widget(kind: Knob, at: (0, 13), bind: "Resonance"),
    ])),"#;

/// The names of the entries that `saved` has on the front panel.
fn entries(saved: &Patch) -> Vec<(&str, &ItemRef)> {
    saved.exposed.iter().map(|e| (e.name.as_str(), &e.item)).collect()
}

/// Expose makes one entry of the four parameters, called Scenes. A From that
/// was there alone goes into it. The file opens again as it was saved, and
/// Unexpose takes all of it off.
#[test]
fn a_scene_is_exposed_whole_and_saves_as_one_entry() {
    let root = ModulePath::root();
    let single = r#"exposed: [Exposed(name: "From", module: 3, param: "from")],"#;
    let (mut controller, mut hierarchy) = load_text(&patch(single));
    let done = (hierarchy.expose_control(controller.graph(), &root, 3, "scenes")).expect("it exposes");
    hierarchy.sync(&mut controller).expect("the sync");
    assert_eq!(
        (done.name.as_str(), done.taken.as_slice()),
        ("Scenes", &["From".to_string()][..])
    );
    let parts: Vec<&str> = (hierarchy.surface_items(&root).iter())
        .filter_map(Exposed::param)
        .collect();
    assert_eq!(parts, SCENE_PARTS);

    let saved = written(&hierarchy, &controller, &Metadata::default());
    assert_eq!(entries(&saved), [("Scenes", &ItemRef::control("scenes"))]);
    let (again, reopened) = load(&saved);
    assert_eq!(text(&written(&reopened, &again, &Metadata::default())), text(&saved));

    assert!(hierarchy.unexpose_control(&root, "Scenes"));
    assert!(hierarchy.surface_items(&root).is_empty());
}

/// On a designed panel the item is one widget in the file, of the size it has
/// for any number of scenes. Where it is drawn it has four widgets, one after
/// the other, and the widgets after it still find their own items.
#[test]
fn a_scene_is_one_widget_in_the_file_and_four_where_it_is_drawn() {
    let file = Patch::from_ron(&patch(DESIGNED)).unwrap();
    assert_eq!(
        file.clone().settle_panels(&kudelma_modules::registry()),
        [],
        "it needs no repair"
    );
    let (mut controller, mut hierarchy) = load(&file);
    let check = |controller: &Controller, hierarchy: &Hierarchy| {
        let graph = controller.graph();
        let map = hierarchy.surface_map(FRONT_PANEL);
        let shown: Vec<&str> = (0..map.len())
            .map(|widget| {
                let item = map.item(widget).expect("an item");
                assert_eq!(map.widget(item), Some(widget), "and back");
                hierarchy.surface_items(&ModulePath::root())[item.0].param().unwrap()
            })
            .collect();
        assert_eq!(shown, ["cutoff", "scene", "from", "position", "to", "resonance"]);
        let places: Vec<(usize, usize)> = (0..map.len())
            .filter_map(|widget| map.place(widget))
            .map(|WidgetPlace { item, part }| (item, part))
            .collect();
        assert_eq!(places, [(0, 0), (1, 0), (1, 1), (1, 2), (1, 3), (2, 0)]);
        let kind = |item| hierarchy.shown_kind(graph, FRONT_PANEL, ItemIndex(item));
        assert_eq!(kind(1), WidgetKind::Scenes);
        assert_eq!(kind(2), WidgetKind::Select);
        assert!(matches!(kind(3), WidgetKind::Fader { vertical: false, .. }));
        let scene = hierarchy.id_at(&ModulePath::root(), 3);
        assert_eq!(hierarchy.scene_at(graph, FRONT_PANEL, ItemIndex(1)), scene);
        assert_eq!(
            hierarchy.scene_at(graph, FRONT_PANEL, ItemIndex(2)),
            None,
            "only the buttons"
        );
        assert_eq!(
            hierarchy.grid_at(graph, FRONT_PANEL, ItemIndex(1)),
            None,
            "no crossing grid"
        );
    };
    // As last read, and from the definitions.
    check(&controller, &hierarchy);
    let _ = hierarchy.sync(&mut controller).expect("the sync");
    check(&controller, &hierarchy);
    let facts = hierarchy.item_facts_at(controller.graph(), &ModulePath::root());
    assert_eq!(facts[1].1.size(&facts[1].1.own), SCENE_ITEM_SIZE);
    assert_eq!(facts[1].1.shown_as(PanelKind::Crossings), None);
    assert_eq!(facts[0].1.shown_as(PanelKind::Scenes), None);
    let saved = written(&hierarchy, &controller, &file.metadata);
    assert_eq!((saved.exposed, saved.panel), (file.exposed, file.panel));
}

/// A Scene of a build that has it, in one that does not: the item and its
/// widget stay as the file has them, and the panel draws the others.
#[test]
fn a_scene_that_this_build_does_not_have_keeps_its_item() {
    let missing = patch(DESIGNED).replace(&SCENE.kind(), "acme.future.scene@1");
    let file = Patch::from_ron(&missing).unwrap();
    assert_eq!(file.clone().settle_panels(&kudelma_modules::registry()), []);
    let (mut controller, mut hierarchy) = load(&file);
    let _ = hierarchy.sync(&mut controller).expect("the sync");
    assert_eq!(hierarchy.surface_map(FRONT_PANEL).len(), 2, "the knobs only");
    let saved = written(&hierarchy, &controller, &file.metadata);
    assert_eq!((saved.exposed, saved.panel), (file.exposed, file.panel));
}

/// A Scene inside a sub-patch, on its surface and again on the front panel:
/// each surface has the four widgets, and both reach the Scene inside.
#[test]
fn a_scene_exposed_again_outside_reaches_the_scene_inside() {
    let nested = GRID
        .replace(&MATRIX.kind(), &SCENE.kind())
        .replace(
            r#"{"Routing in1_to_out2": 0.5, "Routing mute_in3_to_out3": "On"}"#,
            r#"{"Set position": 0.5}"#,
        )
        .replace(
            r#"name: "Routing", module: 3, control: "crossings""#,
            r#"name: "Set", module: 3, control: "scenes""#,
        )
        .replace(
            "    subpatches: {",
            "    exposed: [Exposed(name: \"Show\", module: 2, control: \"Set\")],\n    subpatches: {",
        );
    let file = Patch::from_ron(&nested).unwrap();
    let (controller, hierarchy) = load(&file);
    let scene = hierarchy.id_at(&ModulePath::top(2), 3).expect("the Scene");
    let node = controller.graph().node(scene).unwrap();
    assert_eq!(node.params[param!(SCENE, "position").index()], 0.5);
    let tile = hierarchy.id_at(&ModulePath::root(), 2).expect("the tile");
    for surface in [FRONT_PANEL, tile] {
        assert_eq!(hierarchy.surface_map(surface).len(), 4);
        let found = hierarchy.scene_at(controller.graph(), surface, ItemIndex(0));
        assert_eq!(found, Some(scene));
    }
    let saved = written(&hierarchy, &controller, &file.metadata);
    assert_eq!((saved.exposed, &saved.subpatches), (file.exposed, &file.subpatches));
}
