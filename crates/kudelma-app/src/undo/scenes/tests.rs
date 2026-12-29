//! Tests of Scenes in undo and redo (`docs/design/scene.md`).

use crate::undo::{Snapshot, Step, apply, check, diff};
use kudelma_core::{Controller, EngineConfig, EngineParts, ModuleId, SceneControl, SceneList, create_engine, param};
use kudelma_modules::{math, ui};
use kudelma_patch::Hierarchy;
use std::collections::{BTreeMap, BTreeSet};

/// A Scene of two scenes, 0.2 and 0.8, on a Constant. Scene A is there.
fn rig() -> (EngineParts, ModuleId, ModuleId) {
    let mut parts = create_engine(kudelma_modules::registry(), EngineConfig::default());
    let c = &mut parts.controller;
    let target = c.add_module(&math::CONSTANT).unwrap();
    let scene = c.add_module(&ui::SCENE).unwrap();
    c.set(target, param!(math::CONSTANT, "value"), 0.2).unwrap();
    // One second, from now on.
    c.set(scene, param!(ui::SCENE, "morph"), 1.0).unwrap();
    c.set(scene, param!(ui::SCENE, "unit"), 2.0).unwrap();
    c.set(scene, param!(ui::SCENE, "start_at"), 0.0).unwrap();
    c.set_scenes(scene, list(target)).unwrap();
    c.commit().unwrap();
    (parts, scene, target)
}

/// The list of [`rig`].
fn list(target: ModuleId) -> SceneList {
    SceneList {
        names: vec![String::new(), "Loud".to_string()],
        controls: vec![SceneControl {
            target,
            param: param!(math::CONSTANT, "value").index(),
            values: vec![0.2.into(), 0.8.into()],
            curve: None,
            now: None,
        }],
    }
}

/// The patch now.
fn snap(c: &Controller) -> Snapshot {
    Snapshot::take(c, &BTreeMap::new())
}

/// Runs a step one way, as the app does.
fn run(step: &Step, forward: bool, c: &mut Controller) {
    check(step, forward, c, &Hierarchy::flat()).unwrap();
    apply(step, forward, c, &mut BTreeMap::new()).unwrap();
    c.commit().unwrap();
}

/// Plays about `seconds`, and copies what the engine set.
fn play(parts: &mut EngineParts, seconds: f32) {
    let (mut left, mut right) = ([0.0; 480], [0.0; 480]);
    for _ in 0..(seconds * 100.0) as usize {
        parts.engine.process(&mut left, &mut right);
    }
    parts.controller.sync_midi();
}

/// The values of the control and of the letter.
fn values(c: &Controller, scene: ModuleId, target: ModuleId) -> (f32, f32) {
    let value = |id, param: kudelma_core::ParamKey| c.graph().node(id).unwrap().params[param.index()];
    (
        value(target, param!(math::CONSTANT, "value")),
        value(scene, param!(ui::SCENE, "scene")),
    )
}

/// Undo of a press ends the morph and puts back the values and the letter.
/// Redo sets the letter and the stored values at once.
#[test]
fn a_press_is_one_step() {
    let (mut parts, scene, target) = rig();
    play(&mut parts, 0.1);
    let before = snap(&parts.controller);
    let after = snap(&parts.controller).with_scene(parts.controller.graph(), scene, 1);
    let touched = BTreeSet::from([
        (target.0, param!(math::CONSTANT, "value").index()),
        (scene.0, param!(ui::SCENE, "scene").index()),
    ]);
    let mut step = diff(&before, &after, &touched).unwrap();
    step.mark_scene(&before, &after, scene, None);
    parts.controller.ask_scene(scene, 1).unwrap();
    play(&mut parts, 0.5);
    let (half, letter) = values(&parts.controller, scene, target);
    assert!(half > 0.4 && half < 0.6, "{half}");
    assert_eq!(letter, 0.0);

    run(&step, false, &mut parts.controller);
    play(&mut parts, 0.02);
    assert_eq!(
        values(&parts.controller, scene, target),
        (0.2, 0.0),
        "at once, not as a morph"
    );
    play(&mut parts, 1.5);
    assert_eq!(values(&parts.controller, scene, target), (0.2, 0.0), "the morph ended");
    run(&step, true, &mut parts.controller);
    play(&mut parts, 0.02);
    assert_eq!(values(&parts.controller, scene, target), (0.8, 1.0));
}

/// Values that a Scene sets are never part of another step.
#[test]
fn an_edit_during_a_morph_records_only_itself() {
    let (mut parts, scene, target) = rig();
    let other = parts.controller.add_module(&math::CONSTANT).unwrap();
    parts.controller.commit().unwrap();
    parts.controller.ask_scene(scene, 1).unwrap();
    play(&mut parts, 0.3);
    let before = snap(&parts.controller);
    play(&mut parts, 0.3);
    assert!(diff(&before, &snap(&parts.controller), &BTreeSet::new()).is_none());
    parts
        .controller
        .set(other, param!(math::CONSTANT, "value"), 0.7)
        .unwrap();
    let step = diff(
        &before,
        &snap(&parts.controller),
        &BTreeSet::from([(other.0, param!(math::CONSTANT, "value").index())]),
    )
    .unwrap();
    assert_eq!(step.touched_modules().collect::<Vec<_>>(), [other.0]);
    let now = values(&parts.controller, scene, target);
    run(&step, false, &mut parts.controller);
    assert_eq!(values(&parts.controller, scene, target), now);
}

/// A deleted module takes its controls out in the same step, and undo brings
/// them back with their values. So does a deleted Scene.
#[test]
fn undo_brings_back_what_a_delete_took() {
    let (mut parts, scene, target) = rig();
    let c = &mut parts.controller;
    for deleted in [target, scene] {
        let before = snap(c);
        c.remove_module(deleted).unwrap();
        c.commit().unwrap();
        assert!(c.graph().scenes(scene).is_none_or(|list| list.controls.is_empty()));
        let step = diff(&before, &snap(c), &BTreeSet::new()).unwrap();
        run(&step, false, c);
        assert_eq!(c.graph().scenes(scene), Some(&list(target)));
        run(&step, true, c);
        assert!(c.graph().scenes(scene).is_none_or(|list| list.controls.is_empty()));
        run(&step, false, c);
    }
}

/// The first control of a new Scene is a step that undo takes back whole.
#[test]
fn a_changed_list_is_a_step() {
    let (mut parts, scene, target) = rig();
    let c = &mut parts.controller;
    c.set_scenes(scene, SceneList::default()).unwrap();
    let before = snap(c);
    c.set_scenes(scene, list(target)).unwrap();
    let step = diff(&before, &snap(c), &BTreeSet::new()).unwrap();
    assert_eq!(step.name(), "change Scene");
    run(&step, false, c);
    assert_eq!(c.graph().scenes(scene), Some(&SceneList::default()));
    run(&step, true, c);
    assert_eq!(c.graph().scenes(scene), Some(&list(target)));
}

/// A press on the scene that is there brings a changed control back. Undo of it
/// ends the morph too, though the letter is the same before and after.
#[test]
fn undo_ends_a_morph_to_the_scene_that_is_there() {
    let (mut parts, scene, target) = rig();
    parts
        .controller
        .set(target, param!(math::CONSTANT, "value"), 0.6)
        .unwrap();
    play(&mut parts, 0.1);
    let before = snap(&parts.controller);
    let after = snap(&parts.controller).with_scene(parts.controller.graph(), scene, 0);
    let touched = BTreeSet::from([(target.0, param!(math::CONSTANT, "value").index())]);
    let mut step = diff(&before, &after, &touched).unwrap();
    step.mark_scene(&before, &after, scene, None);
    parts.controller.ask_scene(scene, 0).unwrap();
    play(&mut parts, 0.5);
    let coming = |parts: &EngineParts| {
        let key = kudelma_core::display!(ui::SCENE, "coming");
        parts.controller.display(scene, key.index()).unwrap()
    };
    assert_eq!(coming(&parts), 1.0, "scene A comes");
    run(&step, false, &mut parts.controller);
    play(&mut parts, 0.02);
    assert_eq!(coming(&parts), 0.0, "and nothing comes after undo");
    play(&mut parts, 1.5);
    assert_eq!(values(&parts.controller, scene, target), (0.6, 0.0));
    run(&step, true, &mut parts.controller);
    play(&mut parts, 0.02);
    assert_eq!(values(&parts.controller, scene, target), (0.2, 0.0));
}
