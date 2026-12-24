//! A whole crossing grid on a surface: one entry in the file, its values by
//! the grid's name, and the reader's refusals (sub-patches.md, Exposing a
//! whole crossing grid).

use super::*;
use loom_core::{SavedValue, param};
use loom_modules::route::MATRIX;

/// A sub-patch holding a Matrix whose grid it exposes as Routing, with two
/// of the grid's values set on the instance.
const GRID: &str = r#"Patch(
    version: 1,
    metadata: Metadata(name: "Grid"),
    modules: [
        PatchModule(id: 2, kind: "loom.struct.subpatch@1", params: {"Routing in1_to_out2": 0.5, "Routing mute_in3_to_out3": "On"}, subpatch: Some("voice")),
    ],
    subpatches: {
        "voice": SubPatch(
            metadata: Metadata(name: "Voice"),
            modules: [
                PatchModule(id: 3, kind: "loom.route.matrix@1"),
            ],
            exposed: [
                Exposed(name: "Routing", module: 3, grid: "crossings"),
            ],
        ),
    },
)"#;

/// The Matrix inside [`GRID`]'s instance: its flat id.
fn matrix(hierarchy: &Hierarchy) -> ModuleId {
    hierarchy.id_at(&ModulePath::top(2), 3).expect("the Matrix")
}

/// A file with a grid entry loads, the instance's values reach the
/// Matrix's own parameters and play, and it saves as it was read: one grid
/// entry, and the values by the grid's name.
#[test]
fn a_grid_entry_loads_plays_and_saves_unchanged() {
    let file = Patch::from_ron(GRID).unwrap();
    let (controller, hierarchy) = load(&file);
    let node = controller.graph().node(matrix(&hierarchy)).unwrap();
    assert_eq!(node.params[param!(MATRIX, "in1_to_out2").index()], 0.5);
    assert_eq!(node.params[param!(MATRIX, "mute_in3_to_out3").index()], 1.0);
    let saved = written(&hierarchy, &controller, &file.metadata);
    assert_eq!(saved.subpatches["voice"].exposed, file.subpatches["voice"].exposed);
    let values = &saved.modules.iter().find(|m| m.id == 2).unwrap().params;
    assert_eq!(values.len(), 32, "every value, by the grid's name");
    assert_eq!(values["Routing in1_to_out2"], SavedValue::Number(0.5));
    assert_eq!(values["Routing mute_in3_to_out3"], SavedValue::Choice("On".to_string()));
    // Saved again, it is the same file.
    let (again, rehierarchy) = load(&saved);
    assert_eq!(text(&written(&rehierarchy, &again, &file.metadata)), text(&saved));
}

/// The hierarchy opens the grid into one member for each of the Matrix's
/// parameters, named by the grid's name, each tagged with its grid.
#[test]
fn the_hierarchy_opens_the_grid_into_its_members() {
    let (_, hierarchy) = load_text(GRID);
    let items = hierarchy.surface_items(&ModulePath::top(2));
    assert_eq!(items.len(), 32, "16 levels and 16 mutes");
    let first = &items[0];
    assert_eq!(first.name, "Routing in1_to_out1");
    assert_eq!(first.param(), Some("in1_to_out1"));
    let grid = first.grid.as_ref().expect("a member of the grid");
    assert_eq!((grid.name.as_str(), grid.key.as_str()), ("Routing", "crossings"));
}

/// The grid exposed again on the surface outside, as Mixer: its values are
/// "Mixer" and the Matrix's own parameter, never the inner grid's name too,
/// and they reach the Matrix through both surfaces.
#[test]
fn a_grid_exposed_again_outside_keeps_the_modules_names() {
    let outer = GRID
        .replace(
            r#"PatchModule(id: 2, kind: "loom.struct.subpatch@1", params: {"Routing in1_to_out2": 0.5, "Routing mute_in3_to_out3": "On"}, subpatch: Some("voice")),"#,
            r#"PatchModule(id: 1, kind: "loom.struct.subpatch@1", params: {"Mixer in1_to_out2": 0.25}, subpatch: Some("rack")),"#,
        )
        .replace(
            r#"    subpatches: {"#,
            r#"    subpatches: {
        "rack": SubPatch(
            metadata: Metadata(name: "Rack"),
            modules: [
                PatchModule(id: 2, kind: "loom.struct.subpatch@1", subpatch: Some("voice")),
            ],
            exposed: [
                Exposed(name: "Mixer", module: 2, grid: "Routing"),
            ],
        ),"#,
        );
    let file = Patch::from_ron(&outer).unwrap();
    let (controller, hierarchy) = load(&file);
    let inner = ModulePath::top(1).child(2);
    let matrix = hierarchy.id_at(&inner, 3).expect("the Matrix");
    let node = controller.graph().node(matrix).unwrap();
    assert_eq!(node.params[param!(MATRIX, "in1_to_out2").index()], 0.25);
    let items = hierarchy.surface_items(&ModulePath::top(1));
    assert_eq!(items.len(), 32);
    let member = items
        .iter()
        .find(|e| e.name == "Mixer in1_to_out2")
        .expect("the member");
    assert_eq!(member.param(), Some("Routing in1_to_out2"));
    let saved = written(&hierarchy, &controller, &file.metadata);
    assert_eq!(saved.subpatches["rack"].exposed, file.subpatches["rack"].exposed);
    assert_eq!(saved.subpatches["voice"].exposed, file.subpatches["voice"].exposed);
    let (again, rehierarchy) = load(&saved);
    assert_eq!(text(&written(&rehierarchy, &again, &file.metadata)), text(&saved));
}

/// A grid on a module this build does not have keeps its entry and the
/// instance's values as the file has them (unknown-modules.md).
#[test]
fn a_grid_on_a_placeholder_is_kept_as_written() {
    let file = Patch::from_ron(&GRID.replace(&MATRIX.kind(), "acme.future.router@1")).unwrap();
    let (controller, hierarchy) = load(&file);
    let saved = written(&hierarchy, &controller, &file.metadata);
    assert_eq!(saved.subpatches, file.subpatches, "the definition is as it was");
    let values = &saved.modules.iter().find(|m| m.id == 2).unwrap().params;
    assert_eq!(values, &file.modules[0].params, "the values are the instance's");
}

/// The error a file with `voice`'s exposed list as `exposed` gives.
fn refusal(exposed: &str) -> String {
    let text = GRID.replace(
        r#"                Exposed(name: "Routing", module: 3, grid: "crossings"),"#,
        exposed,
    );
    let EngineParts { mut controller, .. } = create_engine(loom_modules::registry(), EngineConfig::default());
    let patch = match Patch::from_ron(&text) {
        Ok(patch) => patch,
        Err(error) => return error.to_string(),
    };
    let error = patch.load_with_ids(&mut controller, &mut FlatIds::new());
    error.expect_err("the file is refused").to_string()
}

/// The reader refuses a bad grid entry and names it: a grid with another
/// key, a range on a grid, a grid the module does not have, a grid that
/// overlaps a single entry or itself, and a name that is taken.
#[test]
fn the_reader_refuses_a_bad_grid_entry() {
    let both = refusal(r#"Exposed(name: "Routing", module: 3, param: "in1_to_out1", grid: "crossings"),"#);
    assert!(
        both.contains("has more than one of `param`, `display`, `output`, and `grid`"),
        "{both}"
    );
    let range = refusal(r#"Exposed(name: "Routing", module: 3, grid: "crossings", range: Some((0.0, 0.5))),"#);
    assert!(
        range.contains("exposed item `Routing` is a grid, and only a parameter has a range"),
        "{range}"
    );
    let unknown = refusal(r#"Exposed(name: "Routing", module: 3, grid: "levels"),"#);
    assert!(
        unknown.contains("names grid `levels`, which module 3 (Matrix) does not have"),
        "{unknown}"
    );
    let overlap = refusal(
        r#"Exposed(name: "Routing", module: 3, grid: "crossings"),
                Exposed(name: "In 1 to out 2", module: 3, param: "in1_to_out2"),"#,
    );
    assert_eq!(
        overlap,
        "in sub-patch \"Voice\": exposed items `Routing` and `In 1 to out 2` both expose `in1_to_out2` of module 3 (Matrix)"
    );
    let twice = refusal(
        r#"Exposed(name: "Routing", module: 3, grid: "crossings"),
                Exposed(name: "Again", module: 3, grid: "crossings"),"#,
    );
    assert!(
        twice.contains("exposed items `Routing` and `Again` both expose"),
        "{twice}"
    );
    let taken = refusal(
        r#"Exposed(name: "Routing", module: 3, grid: "crossings"),
                Exposed(name: "Routing in1_to_out1", module: 3, display: "rotation"),"#,
    );
    assert!(
        taken.contains("makes the name `Routing in1_to_out1`, which another item has"),
        "{taken}"
    );
}

/// Two single entries for one parameter stay allowed, as before.
#[test]
fn two_single_entries_for_one_parameter_still_load() {
    let text = GRID
        .replace(
            r#"                Exposed(name: "Routing", module: 3, grid: "crossings"),"#,
            r#"                Exposed(name: "A", module: 3, param: "in1_to_out2"),
                Exposed(name: "B", module: 3, param: "in1_to_out2"),"#,
        )
        .replace(
            r#"params: {"Routing in1_to_out2": 0.5, "Routing mute_in3_to_out3": "On"}, "#,
            "",
        );
    let _ = load_text(&text);
}

/// A part of the grid is never renamed or given a range alone: its name
/// is the grid's, and every cell uses its parameter's full range.
#[test]
fn a_part_of_the_grid_is_not_renamed_or_ranged_alone() {
    let (controller, mut hierarchy) = load_text(GRID);
    let level = ModulePath::top(2);
    let renamed = hierarchy.rename_exposed(
        controller.graph(),
        controller.registry(),
        &level,
        "Routing in1_to_out2",
        "Wide",
    );
    assert_eq!(renamed, Err(RenameRefusal::GridMember));
    let ranged = hierarchy.set_exposed_range(controller.graph(), &level, "Routing in1_to_out2", Some(0.0), Some(0.5));
    assert_eq!(ranged.err(), Some(RangeRefusal::NoRange));
    assert_eq!(hierarchy.surface_items(&level).len(), 32);
}
