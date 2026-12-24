//! Exposing, unexposing and renaming a whole crossing grid, with the
//! takeover of crossings exposed one by one (sub-patches.md, Exposing a
//! whole crossing grid).

use super::*;
use crate::{ExposedControl, ItemRef};

/// A sub-patch whose Matrix has two crossings exposed one by one, one of
/// them with a narrower range, and the front panel exposing that one again
/// as Wide.
const SINGLES: &str = r#"Patch(
    version: 1,
    metadata: Metadata(name: "Singles"),
    modules: [
        PatchModule(id: 2, kind: "core.struct.subpatch@1", params: {"In 1 to out 2": 0.25}, subpatch: Some("voice")),
    ],
    exposed: [
        Exposed(name: "Wide", module: 2, param: "In 1 to out 2"),
    ],
    subpatches: {
        "voice": SubPatch(
            metadata: Metadata(name: "Voice"),
            modules: [
                PatchModule(id: 3, kind: "core.route.matrix@1"),
            ],
            exposed: [
                Exposed(name: "In 1 to out 2", module: 3, param: "in1_to_out2", range: Some((0.0, 0.5))),
                Exposed(name: "Mute 3", module: 3, param: "mute_in3_to_out3"),
            ],
        ),
    },
)"#;

/// The Voice level of [`SINGLES`].
fn voice() -> ModulePath {
    ModulePath::top(2)
}

/// The Matrix's `in1_to_out2` as it plays.
fn level_of(controller: &Controller, hierarchy: &Hierarchy) -> f32 {
    let node = controller.graph().node(matrix(hierarchy)).unwrap();
    node.params[param!(MATRIX, "in1_to_out2").index()]
}

/// [`SINGLES`] with the Matrix's grid exposed on Voice, synced.
fn exposed() -> (Controller, Hierarchy, ExposedControl) {
    let (mut controller, mut hierarchy) = load_text(SINGLES);
    let done = (hierarchy.expose_control(controller.graph(), &voice(), 3, "crossings")).expect("the grid exposes");
    hierarchy.sync(&mut controller).expect("the sync");
    (controller, hierarchy, done)
}

/// Exposing the grid takes over the crossings exposed one by one: their
/// items go, the grid has all 32 parts, the value that plays stays, the
/// front panel's Wide now reaches the grid's part, and the narrower range
/// is dropped and named. Saved and opened again, it is the same.
#[test]
fn exposing_a_grid_takes_over_its_single_crossings() {
    let (controller, hierarchy, done) = exposed();
    assert_eq!(done.taken, ["In 1 to out 2", "Mute 3"]);
    assert_eq!(done.ranges_dropped, ["In 1 to out 2"]);
    let items = hierarchy.surface_items(&voice());
    assert_eq!(items.len(), 32, "the grid's parts only");
    assert!(items.iter().all(|e| e.grid.is_some()), "no single crossing is left");
    assert!(items.iter().all(|e| e.range.is_none()), "every part has the full range");
    assert_eq!(level_of(&controller, &hierarchy), 0.25, "the value that plays stays");
    let part = format!("{} in1_to_out2", done.name);
    let saved = written(&hierarchy, &controller, &Metadata::default());
    assert_eq!(saved.subpatches["voice"].exposed.len(), 1, "one entry for the grid");
    assert_eq!(saved.exposed[0].item, ItemRef::param(&part), "Wide follows to the part");
    let values = &saved.modules[0].params;
    assert_eq!(values[&part], SavedValue::Number(0.25));
    let (again, reopened) = load(&saved);
    assert_eq!(level_of(&again, &reopened), 0.25);
    assert_eq!(text(&written(&reopened, &again, &Metadata::default())), text(&saved));
}

/// Exposing a grid that is exposed already changes nothing and gives its
/// name.
#[test]
fn exposing_a_grid_twice_changes_nothing() {
    let (controller, mut hierarchy, done) = exposed();
    let before = hierarchy.surface_items(&voice()).to_vec();
    let again = hierarchy
        .expose_control(controller.graph(), &voice(), 3, "crossings")
        .unwrap();
    assert_eq!(again.name, done.name);
    assert!(again.taken.is_empty());
    assert_eq!(hierarchy.surface_items(&voice()), before);
}

/// Exposing the grid again on the front panel, where Wide exposes one of
/// its crossings, takes Wide over the same way, level by level.
#[test]
fn exposing_a_grid_again_outside_takes_over_there_too() {
    let (mut controller, mut hierarchy, done) = exposed();
    let outer = hierarchy
        .expose_control(controller.graph(), &ModulePath::root(), 2, &done.name)
        .unwrap();
    hierarchy.sync(&mut controller).expect("the sync");
    assert_eq!(outer.taken, ["Wide"]);
    let top = hierarchy.surface_items(&ModulePath::root());
    assert_eq!(top.len(), 32);
    assert!(top.iter().all(|e| e.grid.as_ref().is_some_and(|g| g.key == done.name)));
    assert_eq!(level_of(&controller, &hierarchy), 0.25);
}

/// Unexpose takes every part off at once, and off the front panel, which
/// exposed one of them again; the value that plays stays.
#[test]
fn unexposing_a_grid_takes_every_part_off_at_every_level() {
    let (mut controller, mut hierarchy, done) = exposed();
    assert!(hierarchy.unexpose_control(&voice(), &done.name));
    hierarchy.sync(&mut controller).expect("the sync");
    assert!(hierarchy.surface_items(&voice()).is_empty());
    assert!(
        hierarchy.surface_items(&ModulePath::root()).is_empty(),
        "Wide went with it"
    );
    assert_eq!(level_of(&controller, &hierarchy), 0.25);
    assert!(
        !hierarchy.unexpose_control(&voice(), &done.name),
        "nothing is left to take off"
    );
}

/// Rename gives every part the new name, and the front panel follows; a
/// name another item has, or one a part would take, is refused.
#[test]
fn renaming_a_grid_renames_every_part_and_what_follows() {
    let (mut controller, mut hierarchy, done) = exposed();
    let renamed = hierarchy.rename_control(&voice(), &done.name, "  Mix ").unwrap();
    assert_eq!(renamed.as_deref(), Some("Mix"));
    hierarchy.sync(&mut controller).expect("the sync");
    let items = hierarchy.surface_items(&voice());
    assert!(
        items
            .iter()
            .all(|e| e.name.starts_with("Mix ") && e.grid.as_ref().unwrap().name == "Mix")
    );
    assert_eq!(
        hierarchy.surface_items(&ModulePath::root())[0].item,
        ItemRef::param("Mix in1_to_out2")
    );
    assert_eq!(level_of(&controller, &hierarchy), 0.25);
    let saved = written(&hierarchy, &controller, &Metadata::default());
    assert_eq!(saved.modules[0].params["Mix in1_to_out2"], SavedValue::Number(0.25));
    assert_eq!(hierarchy.rename_control(&voice(), "Mix", "Mix"), Ok(None));
    assert_eq!(
        hierarchy.rename_control(&voice(), "Gone", "Other"),
        Err(RenameRefusal::Gone)
    );
    assert!(matches!(
        hierarchy.rename_control(&voice(), "Mix", " "),
        Err(RenameRefusal::Empty(_))
    ));
}

/// A rename to a name that a part would make, which another item has, is
/// refused and changes nothing; the grid of a module this build does not
/// have is not exposed.
#[test]
fn a_taken_name_and_a_missing_module_are_refused() {
    let with_filter = SINGLES
        .replace(
            r#"                PatchModule(id: 3, kind: "core.route.matrix@1"),"#,
            r#"                PatchModule(id: 3, kind: "core.route.matrix@1"),
                PatchModule(id: 4, kind: "core.filter.multimode@2"),"#,
        )
        .replace(
            r#"Exposed(name: "Mute 3", module: 3, param: "mute_in3_to_out3"),"#,
            r#"Exposed(name: "Mute 3", module: 3, param: "mute_in3_to_out3"),
                Exposed(name: "Mix in1_to_out1", module: 4, param: "cutoff"),"#,
        );
    let (mut controller, mut hierarchy) = load_text(&with_filter);
    let done = hierarchy
        .expose_control(controller.graph(), &voice(), 3, "crossings")
        .unwrap();
    hierarchy.sync(&mut controller).expect("the sync");
    let before = hierarchy.surface_items(&voice()).to_vec();
    let refused = hierarchy.rename_control(&voice(), &done.name, "Mix");
    assert_eq!(refused, Err(RenameRefusal::Taken("Mix in1_to_out1".to_string())));
    assert_eq!(hierarchy.surface_items(&voice()), before, "nothing changed");
    let missing = SINGLES.replace(&MATRIX.kind(), "acme.future.router@1");
    let (controller, mut hierarchy) = load_text(&missing);
    let refused = hierarchy.expose_control(controller.graph(), &voice(), 3, "crossings");
    assert!(refused.unwrap_err().contains("is not in this build"));
}
