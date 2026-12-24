//! A file with a whole crossing grid exposed, in the app: it opens, plays,
//! and saves as it was read (sub-patches.md, Exposing a whole crossing
//! grid).

use super::app_tests::app_of;
use crate::App;
use loom_core::{ModuleId, param};
use loom_modules::route::MATRIX;
use loom_patch::ModulePath;

/// A sub-patch holding a Matrix whose grid it exposes as Routing, with one
/// of the grid's values set on the instance.
const GRID: &str = r#"Patch(
    version: 1,
    metadata: Metadata(name: "Grid"),
    subpatches: {
        "voice": SubPatch(
            metadata: Metadata(name: "Voice"),
            modules: [
                PatchModule(id: 3, kind: "loom.route.matrix@1", position: Some((0.0, 0.0))),
            ],
            exposed: [
                Exposed(name: "Routing", module: 3, grid: "crossings"),
            ],
        ),
    },
    modules: [
        PatchModule(id: 1, kind: "loom.struct.subpatch@1", params: {"Routing in1_to_out2": 0.5}, subpatch: Some("voice"), position: Some((0.0, 0.0))),
        PatchModule(id: 2, kind: "loom.clock.transport@1", position: Some((0.0, 400.0))),
    ],
)"#;

/// The Matrix inside the instance.
fn matrix(app: &App) -> ModuleId {
    let path = ModulePath::top(1);
    app.session.hierarchy.id_at(&path, 3).expect("the Matrix")
}

/// The file opens, the instance's value plays on the Matrix, the tile
/// draws no widget for the grid's members, and the file saves its one grid
/// entry back.
#[test]
fn a_file_with_a_grid_opens_plays_and_saves_its_entry() {
    let app = app_of(GRID);
    let graph = app.session.controller.graph();
    let node = graph.node(matrix(&app)).expect("the Matrix plays");
    assert_eq!(node.params[param!(MATRIX, "in1_to_out2").index()], 0.5);
    let snapshot = app.ui_snapshot();
    let tile = snapshot.tiles.iter().find(|tile| tile.id == 1).expect("the tile");
    assert!(
        tile.widgets.is_empty(),
        "no member is drawn: {:?}",
        tile.widgets.iter().map(|w| &w.label).collect::<Vec<_>>()
    );
    let saved = app.current_patch().to_ron().expect("the patch saves");
    assert_eq!(saved.matches(r#"grid: "crossings""#).count(), 1, "{saved}");
    assert!(!saved.contains(r#"param: "in1_to_out2""#), "{saved}");
}

/// On the sub-patch tile, the grid's members are its value rows, named by
/// the grid and the crossing. Their Unexpose is off, so no member goes
/// alone and leaves the grid with a hole (sub-patches.md, Exposing a whole
/// crossing grid).
#[test]
fn a_members_unexpose_is_off_and_leaves_the_grid_whole() {
    use crate::inspector::{Inspector, PART_OF_GRID, ids};
    let mut ui = crate::ui_test::Ui::with_app(app_of(GRID));
    ui.resize(1400.0, 6000.0);
    ui.send(crate::Message::Canvas(loom_canvas::CanvasEvent::Select(vec![1])));
    let _ = ui.redraw();
    let Inspector::SubPatch(rows) = ui.app().inspector_model() else {
        panic!("the sub-patch's inspector");
    };
    assert_eq!(rows.params.len(), 32);
    let row = rows
        .params
        .iter()
        .find(|row| row.label == "Routing: In 1 to out 2")
        .expect("the row");
    assert_eq!(row.own.off, Some(PART_OF_GRID));
    let before = ui.app().session.hierarchy.surface_items(&ModulePath::top(1)).len();
    let unexpose = ids::expose(&row.row.ui, true);
    ui.lay_out_panels();
    let _ = ui.click_at(&unexpose);
    let _ = ui.redraw();
    let after = ui.app().session.hierarchy.surface_items(&ModulePath::top(1)).len();
    assert_eq!(after, before, "the grid is whole");
}

/// Inside, a crossing the whole grid exposes shows its pin pressed and off,
/// with the reason.
#[test]
fn a_crossings_pin_inside_is_off_while_its_grid_is_exposed() {
    use crate::inspector::EXPOSED_WITH_GRID;
    let mut ui = crate::ui_test::Ui::with_app(app_of(GRID));
    ui.resize(1400.0, 6000.0);
    let matrix = matrix(ui.app());
    ui.app_mut().show_level(&ModulePath::top(1));
    ui.send(crate::Message::Canvas(loom_canvas::CanvasEvent::Select(vec![matrix.0])));
    let _ = ui.redraw();
    let rows = ui.app().inspector_model();
    let crate::inspector::Inspector::Module(module) = rows else {
        panic!("the Matrix's inspector");
    };
    let index = param!(MATRIX, "in1_to_out2").index();
    let row = module.params.iter().find(|p| p.index == index).expect("the row");
    let exposure = row.exposure.as_ref().expect("its pin");
    assert_eq!(exposure.name.as_deref(), Some("Routing in1_to_out2"), "pressed");
    assert_eq!(exposure.off, Some(EXPOSED_WITH_GRID));
}
