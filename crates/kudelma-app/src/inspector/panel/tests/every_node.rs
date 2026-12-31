//! Every node of the column, for every selection the example patches offer.

use super::*;
use crate::inspector::Inspector;
use crate::ui_test::A11yNode;
use accesskit::{Action, Rect, Role};

/// The roles section 7's table allows in the inspector's column.
const ALLOWED_ROLES: [Role; 13] = [
    Role::Group,
    Role::Label,
    Role::Button,
    Role::CheckBox,
    Role::Switch,
    Role::ComboBox,
    Role::Slider,
    Role::SpinButton,
    Role::TextInput,
    Role::MultilineTextInput,
    Role::Toolbar,
    Role::TextRun,
    Role::ScrollView,
];

/// The name of the kind of inspector shown, `empty` when it shows none.
fn kind_of(inspector: &Inspector) -> &'static str {
    match inspector {
        Inspector::Patch(_) => "patch",
        Inspector::Several(_) => "several",
        Inspector::PanelItem(_) => "panel-item",
        Inspector::PanelItems(_) => "panel-items",
        Inspector::Port(_) => "port",
        Inspector::Module(_) => "module",
        Inspector::Unknown(_) => "unknown",
        Inspector::Slot(_) => "slot",
        Inspector::SubPatch(_) => "sub-patch",
        Inspector::Empty => "empty",
    }
}

/// The general check of the inspector's column, as the runtime gives its
/// nodes (plan 3.2, row 4d), for what is selected now: every role is one
/// section 7's table allows; a check box and a switch say on or off, a
/// select its choice, a slider its number, a field its text; every operable
/// part that is on offers its action; every part but text and a field's runs
/// has a name; every part with bounds has a size and lies inside the column;
/// and the column is a scroll view that cuts its parts' bounds (section 7,
/// rule 28). Returns the kind of inspector shown, or `None` when it is empty.
fn check_column(ui: &mut Ui, at: &str) -> Option<&'static str> {
    let _ = ui.redraw();
    let kind = kind_of(&ui.app().inspector_model());
    if kind == "empty" {
        return None;
    }
    let tree = ui.a11y_tree();
    let inspector = inspector_id();
    let parts = tree.parts_under(&inspector);
    // The column's node: the scroll container under the panel.
    let column = parts
        .iter()
        .find(|id| id.keys().len() == inspector.keys().len() + 1)
        .unwrap_or_else(|| panic!("{at} {kind}: the column's node"));
    let column = tree.node_by_id(column);
    assert_eq!(
        column.role(),
        Role::ScrollView,
        "{at} {kind}: the column is a scroll view"
    );
    let shown = column.bounds().expect("the column's bounds");
    for id in &parts {
        let node = tree.node_by_id(id);
        let role = node.role();
        assert!(ALLOWED_ROLES.contains(&role), "{at} {kind}: {id} is a {role:?}");
        check_says_and_acts(node, id, at);
        if let Some(bounds) = node.bounds().filter(|_| role != Role::TextRun) {
            check_place(bounds, shown, id, at);
        }
    }
    Some(kind)
}

/// A part says its state and its name, and offers the action of its role.
fn check_says_and_acts(node: A11yNode<'_>, id: &UiId, at: &str) {
    let role = node.role();
    match role {
        Role::CheckBox | Role::Switch => {
            assert!(node.toggled().is_some(), "{at}: {id} says on or off");
        }
        Role::ComboBox => assert!(node.value().is_some(), "{at}: {id} says its choice"),
        Role::Slider | Role::SpinButton => assert!(node.number().is_some(), "{at}: {id} says its number"),
        Role::TextInput | Role::MultilineTextInput => {
            assert!(node.value().is_some(), "{at}: {id} says its text");
        }
        _ => {}
    }
    let operable = matches!(role, Role::Button | Role::CheckBox | Role::Switch);
    if operable && !node.is_disabled() {
        assert!(node.offers(Action::Click), "{at}: {id} can be pressed");
    }
    if matches!(role, Role::Slider | Role::SpinButton) && !node.is_disabled() {
        assert!(node.offers(Action::Increment), "{at}: {id} steps");
    }
    if !matches!(role, Role::Label | Role::TextRun) {
        assert!(
            node.name().is_some_and(|name| !name.is_empty()),
            "{at}: {id} has a name"
        );
    }
}

/// A part with `bounds` has a size, and lies inside the column's `shown`.
fn check_place(bounds: Rect, shown: Rect, id: &UiId, at: &str) {
    // A part scrolled out of view is cut to nothing both ways
    // (section 7, rule 28); one squeezed to nothing one way is
    // a layout bug.
    let (wide, tall) = (bounds.width() > 0.0, bounds.height() > 0.0);
    assert!(wide == tall, "{at}: {id} has a size both ways: {bounds:?} in {shown:?}");
    // Cut by the column as drawn: inside it both ways.
    assert!(
        bounds.x0 >= shown.x0 - 0.5
            && bounds.x1 <= shown.x1 + 0.5
            && bounds.y0 >= shown.y0 - 0.5
            && bounds.y1 <= shown.y1 + 0.5,
        "{at}: {id} lies inside the column: {bounds:?} {shown:?}"
    );
}

/// The example patches, sorted by name.
fn example_patches() -> Vec<String> {
    let folders = ["../../patch-library/patches", "../../examples/held"].iter();
    let files = folders.flat_map(|folder| std::fs::read_dir(folder).expect("the example patches"));
    let names = files.filter_map(|entry| entry.ok()?.file_name().into_string().ok());
    let mut patches: Vec<String> = names.collect();
    patches.retain(|name| name.ends_with(".ron"));
    patches.sort();
    patches
}

/// Opens `patch` and calls `visit` with each selection the column can
/// show: nothing, two tiles, each tile alone, and inside each sub-patch
/// each of its port tiles and its own modules. The selections are counted
/// from 0 in that order, and only those `wanted` are made and visited, so
/// a large patch can be spread over several tests.
fn walk_selections(patch: &str, wanted: &dyn Fn(usize) -> bool, visit: &mut dyn FnMut(&mut Ui)) {
    let mut ui = Ui::open(patch);
    ui.app_mut().a11y_event(crate::a11y::Event::Activated);
    let tiles: Vec<u32> = ui.app().ui_snapshot().tiles.iter().map(|tile| tile.id).collect();
    let mut count = 0;
    let mut select = |ui: &mut Ui, tiles: Vec<u32>, visit: &mut dyn FnMut(&mut Ui)| {
        if wanted(count) {
            ui.send(Message::Canvas(CanvasEvent::Select(tiles)));
            visit(ui);
        }
        count += 1;
    };
    select(&mut ui, Vec::new(), visit);
    if tiles.len() > 1 {
        select(&mut ui, tiles[..2].to_vec(), visit);
    }
    for &tile in &tiles {
        select(&mut ui, vec![tile], visit);
        // Inside a sub-patch: its port tiles and its own modules.
        let session = &ui.app().session;
        let tile_kind = session
            .hierarchy
            .tile(session.controller.graph(), kudelma_core::ModuleId(tile));
        if matches!(tile_kind, Some(kudelma_patch::Tile::Instance(_))) {
            ui.send(Message::Canvas(CanvasEvent::Select(vec![tile])));
            ui.send(Message::OpenTile(tile));
            let inner: Vec<u32> = ui.app().ui_snapshot().tiles.iter().map(|tile| tile.id).collect();
            for inside in inner {
                select(&mut ui, vec![inside], visit);
            }
            ui.send(Message::Canvas(CanvasEvent::Select(Vec::new())));
            ui.app_mut().show_level(&kudelma_patch::ModulePath::root());
        }
    }
}

/// Opens Subtractive with an unknown module added, which no example patch
/// has, and selects it.
fn with_an_unknown_module() -> Ui {
    let mut ui = Ui::open("subtractive.ron");
    ui.app_mut().a11y_event(crate::a11y::Event::Activated);
    let missing = kudelma_core::ModuleId(100);
    ui.app_mut()
        .session
        .controller
        .add_unknown_with_id(
            missing,
            kudelma_core::UnknownModule {
                kind: "future.effect@1".into(),
                params: std::collections::BTreeMap::from([("amount".into(), kudelma_core::SavedValue::Number(0.5))]),
                ranges: std::collections::BTreeMap::new(),
                data: Default::default(),
                inputs: vec!["in".into()],
                outputs: vec!["out".into()],
                parameters: vec!["amount".into()],
            },
        )
        .unwrap();
    ui.app_mut().commit();
    ui.send(Message::Canvas(CanvasEvent::Select(vec![missing.0])));
    ui
}

/// The size of file from which an example patch is large: it has so many
/// tiles that its selections, not the patch, are spread over the parts.
const LARGE_PATCH: u64 = 16 * 1024;

/// True if the example patch `patch` is over [`LARGE_PATCH`].
fn is_large(patch: &str) -> bool {
    let file = std::fs::metadata(crate::ui_test::example_path(patch));
    file.expect("the example patch").len() > LARGE_PATCH
}

/// [`check_column`] for every selection [`walk_selections`] makes in the
/// example patches that are not large and fall in part `part`: those whose
/// place in the sorted list leaves `part` over when divided by
/// [`PARTS`].
fn check_example_patches(part: usize) {
    for (index, patch) in example_patches().iter().enumerate() {
        if index % PARTS == part && !is_large(patch) {
            walk_selections(patch, &|_| true, &mut |ui| {
                check_column(ui, patch);
            });
        }
    }
}

/// [`check_column`] for the selections of part `part` in every large
/// example patch: those whose count leaves `part` over when divided by
/// [`PARTS`].
fn check_large_patches(part: usize) {
    for patch in example_patches().iter().filter(|patch| is_large(patch)) {
        walk_selections(patch, &|count| count % PARTS == part, &mut |ui| {
            check_column(ui, patch);
        });
    }
}

/// [`check_column`] across every kind of inspector, across the example
/// patches, at the top level and inside each sub-patch, in parts so the
/// test runner spreads them over its cores.
mod every_inspector_node_is_named_placed_and_acts {
    use super::*;

    in_parts!(
        /// The example patches that are not large, some in each part.
        small,
        check_example_patches
    );

    in_parts!(
        /// The selections in the large example patches, some in each part.
        large,
        check_large_patches
    );

    /// An unknown module, which no example patch has.
    #[test]
    fn an_unknown_module() {
        let mut ui = with_an_unknown_module();
        assert_eq!(check_column(&mut ui, "an unknown module"), Some("unknown"));
    }
}

/// The example patches, with the unknown module, show every kind of
/// inspector, so [`every_inspector_node_is_named_placed_and_acts`] checks
/// each. Walks the patches only until every kind has shown.
#[test]
fn the_examples_show_every_kind_of_inspector() {
    let kinds = ["patch", "several", "port", "module", "slot", "sub-patch"];
    let mut seen = std::collections::BTreeSet::new();
    for patch in example_patches() {
        walk_selections(&patch, &|_| true, &mut |ui| {
            let _ = ui.redraw();
            seen.insert(kind_of(&ui.app().inspector_model()));
        });
        if kinds.iter().all(|kind| seen.contains(kind)) {
            break;
        }
    }
    for kind in kinds {
        assert!(seen.contains(kind), "no example showed the {kind} inspector: {seen:?}");
    }
}
