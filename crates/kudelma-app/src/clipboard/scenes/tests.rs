//! Tests of Scenes in copy, paste, and duplicate (`docs/design/scene.md`).

use crate::clipboard::Group;
use kudelma_core::{Controller, EngineConfig, ModuleId, SceneControl, SceneCurve, SceneList, create_engine, param};
use kudelma_modules::{math, ui};
use kudelma_patch::{Hierarchy, ModulePath};
use std::collections::{BTreeMap, BTreeSet};

/// A Scene that holds the value of two Constants. Returns it and them.
fn rig() -> (Controller, ModuleId, [ModuleId; 2]) {
    let mut c = create_engine(kudelma_modules::registry(), EngineConfig::default()).controller;
    let targets = [(); 2].map(|()| c.add_module(&math::CONSTANT).unwrap());
    let scene = c.add_module(&ui::SCENE).unwrap();
    let controls = targets.map(|target| SceneControl {
        target,
        param: param!(math::CONSTANT, "value").index(),
        values: vec![0.25.into(), 0.5.into()],
        curve: Some(SceneCurve::SlowEnd),
        now: None,
    });
    let list = SceneList {
        names: vec!["Verse".to_string(), String::new()],
        controls: controls.to_vec(),
    };
    c.set_scenes(scene, list).unwrap();
    c.commit().unwrap();
    (c, scene, targets)
}

/// Copies the Scene with the first Constant. With `incoming` it is a
/// duplicate, without it goes through the clipboard's text. Returns the
/// controls of the copy, and the copy of the Constant.
fn copied(incoming: bool) -> (Vec<ModuleId>, ModuleId, [ModuleId; 2]) {
    let (mut c, scene, targets) = rig();
    let mut hierarchy = Hierarchy::flat();
    hierarchy.adopt(c.graph());
    let mut group = Group::from_selection(
        c.graph(),
        c.registry(),
        &hierarchy,
        &ModulePath::root(),
        &BTreeMap::new(),
        &BTreeSet::from([scene.0, targets[0].0]),
        incoming,
    );
    if !incoming {
        group = Group::from_text(&group.to_text(None), c.registry(), None).unwrap();
    }
    let added = group
        .add(
            &mut c,
            &mut hierarchy,
            &ModulePath::root(),
            &mut BTreeMap::new(),
            &mut BTreeMap::new(),
            (0.0, 0.0),
        )
        .unwrap();
    let find = |kind: &str| {
        let is = |id: &&u32| c.graph().node(ModuleId(**id)).unwrap().descriptor.id == kind;
        ModuleId(*added.ids.iter().find(is).unwrap())
    };
    let list = c.graph().scenes(find(ui::SCENE.id)).unwrap();
    assert_eq!(list.names, ["Verse", ""]);
    let first = list.controls[0].values.clone();
    assert_eq!(first, [0.25.into(), 0.5.into()]);
    let curves: Vec<_> = list.controls.iter().map(|control| control.curve).collect();
    assert!(
        curves.iter().all(|&curve| curve == Some(SceneCurve::SlowEnd)),
        "{curves:?}"
    );
    let held = list.controls.iter().map(|control| control.target).collect();
    (held, find(math::CONSTANT.id), targets)
}

/// The control that was copied goes to the copy, and the other is left out.
#[test]
fn a_pasted_scene_holds_the_copied_controls() {
    let (held, copy, _) = copied(false);
    assert_eq!(held, [copy]);
}

/// Duplicate keeps the control outside the selection too.
#[test]
fn a_duplicated_scene_keeps_the_other_controls() {
    let (held, copy, targets) = copied(true);
    assert_eq!(held, [copy, targets[1]]);
}
