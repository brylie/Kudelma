//! A Scene allocates nothing on the audio thread (`docs/design/scene.md`).

use super::*;
use kudelma_core::{MidiControl, SceneControl, SceneCurve, SceneList};
use kudelma_modules::ui;

/// A press, a morph, a swap during it, a MIDI change, an edit, and the arrival.
#[test]
fn a_scene_never_allocates() {
    let mut parts = create_engine(kudelma_modules::registry(), EngineConfig::default());
    let c = &mut parts.controller;
    let level = param!(math::CONSTANT, "value").index();
    let targets = [(); 3].map(|()| c.add_module(&math::CONSTANT).unwrap());
    let scene = c.add_module(&ui::SCENE).unwrap();
    c.set(scene, param!(ui::SCENE, "morph"), 0.05).unwrap();
    c.set(scene, param!(ui::SCENE, "unit"), 2.0).unwrap();
    c.set(scene, param!(ui::SCENE, "start_at"), 0.0).unwrap();
    let control = |target| SceneControl {
        target,
        param: level,
        values: vec![0.0.into(), 0.5.into()],
        curve: Some(SceneCurve::SlowBoth),
        now: None,
    };
    let list = SceneList {
        names: vec![String::new(); 2],
        controls: targets.into_iter().map(control).collect(),
    };
    c.set_scenes(scene, list).unwrap();
    let cc = MidiControl {
        channel: 0,
        controller: 74,
    };
    c.map_midi(cc, targets[0], level).unwrap();
    c.commit().unwrap();
    let (mut left, mut right) = ([0.0; 512], [0.0; 512]);
    on_audio_thread(|| parts.engine.process(&mut left, &mut right));
    parts.controller.ask_scene(scene, 1).unwrap();
    on_audio_thread(|| parts.engine.process(&mut left, &mut right));
    parts.controller.add_module(&math::CONSTANT).unwrap();
    parts.controller.commit().unwrap();
    on_audio_thread(|| parts.engine.process(&mut left, &mut right));
    assert!(parts.midi.send(MidiEvent::control_change(0, 0, 74, 100)));
    parts.controller.set_param(targets[1], level, 0.1).unwrap();
    for _ in 0..10 {
        on_audio_thread(|| parts.engine.process(&mut left, &mut right));
    }
    parts.controller.sync_midi();
    let value = |id| parts.controller.graph().node(id).unwrap().params[level];
    assert_eq!(value(targets[1]), 0.1);
    assert_eq!(value(targets[2]), 0.5);
}

/// A bar that a hand moves, and then a cable, with a letter that waits, a third
/// scene that makes an end "Now", and a swap between the ends.
#[test]
fn the_bar_of_a_scene_never_allocates() {
    let mut parts = create_engine(kudelma_modules::registry(), EngineConfig::default());
    let c = &mut parts.controller;
    let level = param!(math::CONSTANT, "value").index();
    let [target, source] = [(); 2].map(|()| c.add_module(&math::CONSTANT).unwrap());
    let scene = c.add_module(&ui::SCENE).unwrap();
    c.set(scene, param!(ui::SCENE, "start_at"), 0.0).unwrap();
    let control = SceneControl {
        target,
        param: level,
        values: vec![0.0.into(), 0.5.into(), 0.75.into()],
        curve: None,
        now: None,
    };
    let list = SceneList {
        names: vec![String::new(); 3],
        controls: vec![control],
    };
    c.set_scenes(scene, list).unwrap();
    c.commit().unwrap();
    let (mut left, mut right) = ([0.0; 512], [0.0; 512]);
    on_audio_thread(|| parts.engine.process(&mut left, &mut right));
    parts.controller.move_scene(scene, 0.5).unwrap();
    on_audio_thread(|| parts.engine.process(&mut left, &mut right));
    parts.controller.ask_scene(scene, 2).unwrap();
    on_audio_thread(|| parts.engine.process(&mut left, &mut right));
    parts.controller.sync_midi();
    assert_eq!(
        parts.controller.graph().scenes(scene).unwrap().controls[0].now,
        Some(0.25.into())
    );
    let c = &mut parts.controller;
    c.set(source, param!(math::CONSTANT, "value"), 0.5).unwrap();
    let position = input!(ui::SCENE, "position");
    c.connect_ports(source, output!(math::CONSTANT, "out"), scene, position)
        .unwrap();
    c.commit().unwrap();
    for asked in [1, 0, 2] {
        parts.controller.ask_scene(scene, asked).unwrap();
        on_audio_thread(|| parts.engine.process(&mut left, &mut right));
    }
    parts.controller.sync_midi();
    let place = param!(ui::SCENE, "position").index();
    assert_eq!(parts.controller.graph().node(scene).unwrap().params[place], 0.5);
}
