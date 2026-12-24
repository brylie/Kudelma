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
