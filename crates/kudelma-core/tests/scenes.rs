//! The engine's part of a Scene (ADR-0113). Spec: `docs/design/scene.md`, In
//! the engine. A stand-in asks for the changes, so the tests are of the engine,
//! the compiler, and the controller alone.

use crate::common;

use common::scenes::*;
use common::*;
use kudelma_core::{
    EngineParts, KudelmaError, MidiControl, MidiEncoding, MidiEvent, MidiMappingOptions, MidiMode, ModuleId, SceneList,
    input, output, output_index,
};

/// A MIDI control for the mapped tests.
const CC: MidiControl = MidiControl {
    channel: 0,
    controller: 74,
};

/// An engine, its Scene and target, and what the target plays.
struct Rig {
    parts: EngineParts,
    scene: ModuleId,
    target: ModuleId,
    capture: Capture,
}

impl Rig {
    /// The Scene of [`scene_engine`], with every output of its target recorded.
    fn new() -> Self {
        let (mut parts, scene, target) = scene_engine();
        let capture = Capture::new(&mut parts, &[0, 1, 2].map(|port| (target, port)));
        parts.controller.commit().unwrap();
        Self {
            parts,
            scene,
            target,
            capture,
        }
    }

    /// Plays `frames` in calls of `block`. Gives the new frames of the level,
    /// the choice, and the block length.
    fn play(&mut self, frames: usize, block: usize) -> [Vec<f32>; 3] {
        let from = self.capture.get(0).len();
        render(&mut self.parts, &mut self.capture, frames, block, |_, _| {});
        [0, 1, 2].map(|output| self.capture.get(output)[from..].to_vec())
    }

    /// The last level after `frames`.
    fn level_after(&mut self, frames: usize) -> f32 {
        *self.play(frames, 128)[0].last().unwrap()
    }

    /// Asks for `scene`, as a press on its letter does.
    fn ask(&mut self, scene: usize) {
        self.parts.controller.ask_scene(self.scene, scene).unwrap();
    }

    /// Sends `value` from the MIDI control, and gives the level after it.
    fn turn(&mut self, value: u8) -> f32 {
        assert!(self.parts.midi.send(MidiEvent::control_change(0, 0, 74, value)));
        self.level_after(256)
    }

    /// The value in the graph, once what the engine set is copied to it.
    fn shown(&mut self, module: ModuleId, param: usize) -> f32 {
        self.parts.controller.sync_midi();
        self.parts.controller.graph().node(module).unwrap().params[param]
    }
}

/// Half of a change is half of the knob's travel. At the end each control has
/// the stored value to the bit, and a choice changes only then. The graph has
/// the same values, and the letter of the scene that is there.
#[test]
fn a_change_goes_in_a_straight_line_and_ends_exactly() {
    let mut rig = Rig::new();
    rig.ask(1);
    let [level, choice, _] = rig.play(CHANGE + 64, 128);
    assert!((level[CHANGE / 2] - 0.5).abs() < 0.01, "{}", level[CHANGE / 2]);
    assert_eq!(choice[CHANGE - 1], 0.0, "not on the way");
    assert_eq!((level[CHANGE + 32], choice[CHANGE + 32]), (0.8, 1.0));
    let (scene, target) = (rig.scene, rig.target);
    assert_eq!(rig.shown(target, LEVEL), 0.8);
    assert_eq!(rig.shown(target, CHOICE), 1.0);
    assert_eq!(rig.shown(scene, 0), 1.0);
}

/// The output is the same to the bit at any block size, with a request from a
/// cable. No cable leaves the Scene: it is heard through the controls it sets, so
/// the compiler does not leave it out.
#[test]
fn the_block_size_changes_nothing() {
    let play = |block: usize| {
        let mut rig = Rig::new();
        let c = &mut rig.parts.controller;
        let source = c.add_module(&FOLLOWER).unwrap();
        c.connect_ports(source, output!(FOLLOWER, "play"), rig.scene, input!(SCENE, "next"))
            .unwrap();
        c.commit().unwrap();
        let [level, choice, _] = rig.play(CHANGE + 1000, block);
        [level, choice]
    };
    let long = play(512);
    assert_eq!(long[0].last(), Some(&0.8), "the scene arrived");
    for block in [1, 77] {
        assert!(play(block) == long, "block {block} differs");
    }
}

/// A Scene at rest and a patch without one split no block. A change splits them
/// at the grid.
#[test]
fn only_a_change_splits_a_block() {
    let mut rig = Rig::new();
    let blocks_of = |rig: &mut Rig, frames: f32| rig.play(1024, 128)[2].iter().all(|&n| n == frames);
    assert!(blocks_of(&mut rig, 128.0), "at rest");
    rig.ask(1);
    rig.play(128, 128);
    assert!(blocks_of(&mut rig, 32.0), "during a change");
    let scene = rig.scene;
    rig.parts.controller.remove_module(scene).unwrap();
    rig.parts.controller.commit().unwrap();
    rig.play(128, 128);
    assert!(blocks_of(&mut rig, 128.0), "with no Scene");
}

/// A control turned during a change, on screen or by MIDI, stays where it is
/// put, and the other one arrives. The next scene takes it back.
#[test]
fn a_turned_control_leaves_the_change() {
    for midi in [false, true] {
        let mut rig = Rig::new();
        let target = rig.target;
        rig.parts.controller.map_midi(CC, target, LEVEL).unwrap();
        rig.parts.controller.commit().unwrap();
        rig.ask(1);
        rig.play(CHANGE / 2, 128);
        if midi {
            rig.turn(0);
        } else {
            rig.parts.controller.set_param(target, LEVEL, 0.0).unwrap();
        }
        let [level, choice, _] = rig.play(CHANGE, 128);
        assert!(level[128..].iter().all(|&v| v == 0.0), "it stays (MIDI: {midi})");
        assert_eq!(choice.last(), Some(&1.0));
        assert_eq!(rig.shown(target, LEVEL), 0.0);
        rig.ask(0);
        assert_eq!(rig.level_after(CHANGE + 128), 0.2);
    }
}

/// Host automation takes one control out of a scene change. The next
/// relative MIDI step starts at the host value, even after the scene ends.
#[test]
fn host_automation_during_a_scene_sets_the_start_for_relative_midi() {
    let mut rig = Rig::new();
    let options = MidiMappingOptions {
        mode: MidiMode::Relative(MidiEncoding::Offset64),
        ..MidiMappingOptions::default()
    };
    let target = rig.target;
    rig.parts.controller.map_midi_with(CC, target, LEVEL, options).unwrap();
    rig.parts.controller.commit().unwrap();
    let level = rig.parts.host_control(target, LEVEL).unwrap();
    assert!(rig.parts.host_control(target, CHOICE).is_none());

    rig.ask(1);
    assert!((rig.level_after(CHANGE / 2) - 0.5).abs() < 0.01);
    assert!(rig.parts.engine.set_host_control(&level, 0.25));
    let [played, choice, _] = rig.play(CHANGE, 77);
    assert!(played.iter().all(|&value| value == 0.25));
    assert_eq!(choice.last(), Some(&1.0));
    assert_eq!(rig.turn(65), 0.25 + 1.0 / 128.0);
}

/// Of two Scenes with one control, the one that started last has it. The other
/// lets it go and moves the rest of its controls.
#[test]
fn the_scene_that_started_last_has_the_control() {
    let mut rig = Rig::new();
    let c = &mut rig.parts.controller;
    let second = c.add_module(&SCENE).unwrap();
    let mut list = two_scenes(rig.target);
    list.controls.truncate(1);
    list.controls[0].values = vec![0.0.into(), 0.4.into()];
    c.set_scenes(second, list).unwrap();
    c.commit().unwrap();
    rig.ask(1);
    rig.play(CHANGE / 2, 128);
    rig.parts.controller.ask_scene(second, 1).unwrap();
    // The first one arrives half way through the second.
    let [level, choice, _] = rig.play(CHANGE / 2 + 256, 128);
    let last = *level.last().unwrap();
    assert!(last > 0.4 && last < 0.5, "on its way from 0.5 to 0.4: {last}");
    assert_eq!(choice.last(), Some(&1.0), "the first Scene keeps the choice");
    assert_eq!(rig.level_after(CHANGE), 0.4);
}

/// The letter set by an edit, as undo does, ends the change. The controls stay
/// where they are.
#[test]
fn an_edit_of_the_letter_ends_the_change() {
    let mut rig = Rig::new();
    rig.ask(1);
    rig.play(CHANGE / 2, 128);
    let scene = rig.scene;
    rig.parts.controller.set_param(scene, 0, 0.0).unwrap();
    let [level, ..] = rig.play(CHANGE, 128);
    assert!(level[32] > 0.2 && level[32] < 0.8);
    assert!(level[32..].iter().all(|&v| v == level[32]));
    assert_eq!(rig.shown(scene, 0), 0.0);
}

/// A new schedule during a change keeps the change, to the bit, also when the
/// graph has not heard of the values yet.
#[test]
fn an_edit_of_the_patch_keeps_the_change() {
    let level = |edit: bool| {
        let mut rig = Rig::new();
        rig.ask(1);
        for _ in 0..8 {
            rig.play(CHANGE / 7, 128);
            if edit {
                rig.parts.controller.add_module(&FOLLOWER).unwrap();
                rig.parts.controller.commit().unwrap();
            }
        }
        rig.play(256, 128);
        rig.capture.get(0).to_vec()
    };
    let still = level(false);
    assert_eq!(still.last(), Some(&0.8));
    assert!(level(true) == still);
}

/// A screen that reads nothing until the end has the last value too.
#[test]
fn a_slow_screen_loses_no_value() {
    for slow in [false, true] {
        let mut rig = Rig::new();
        let target = rig.target;
        rig.ask(1);
        for _ in 0..(CHANGE / 128 + 2) {
            rig.play(128, 128);
            if !slow {
                rig.shown(target, LEVEL);
            }
        }
        assert_eq!(rig.shown(target, LEVEL), 0.8, "slow: {slow}");
        assert_eq!(rig.shown(target, CHOICE), 1.0, "slow: {slow}");
    }
}

/// After a scene, an Absolute mapping jumps to the hardware at its next move,
/// and a Pickup waits until the hardware passes the value.
#[test]
fn a_mapped_control_follows_the_last_change() {
    for mode in [MidiMode::Absolute, MidiMode::Pickup] {
        let pickup = mode == MidiMode::Pickup;
        let mut rig = Rig::new();
        let options = MidiMappingOptions {
            mode,
            ..MidiMappingOptions::default()
        };
        let target = rig.target;
        rig.parts.controller.map_midi_with(CC, target, LEVEL, options).unwrap();
        rig.parts.controller.commit().unwrap();
        rig.turn(0);
        assert_eq!(rig.turn(127), 1.0, "it passed the value");
        rig.ask(0);
        assert_eq!(rig.level_after(CHANGE + 128), 0.2);
        assert_eq!(rig.turn(100), if pickup { 0.2 } else { 100.0 / 127.0 });
        assert_eq!(rig.turn(10), 10.0 / 127.0);
        assert_eq!(rig.shown(target, LEVEL), 10.0 / 127.0);
    }
}

/// A MIDI control on the letter sweeps the scenes that exist, and the graph has
/// the scene that is there, not the one asked for.
#[test]
fn midi_on_the_letter_asks_for_a_scene() {
    let mut rig = Rig::new();
    let scene = rig.scene;
    rig.parts.controller.map_midi(CC, scene, 0).unwrap();
    rig.parts.controller.commit().unwrap();
    rig.play(256, 128);
    rig.turn(127);
    assert_eq!(rig.shown(scene, 0), 0.0, "it is on its way");
    assert_eq!(rig.level_after(CHANGE), 0.8);
    assert_eq!(rig.shown(scene, 0), 1.0);
}

/// In a stacked sub-patch the controls of every copy, and the Scenes of the
/// other copies, follow copy 0.
#[test]
fn the_copies_of_a_stack_follow_the_first() {
    let mut rig = Rig::new();
    let (scene, target) = (rig.scene, rig.target);
    let c = &mut rig.parts.controller;
    let (other_scene, other_target) = (c.add_module(&SCENE).unwrap(), c.add_module(&TARGET).unwrap());
    c.set_midi_followers([
        ((scene, 0), vec![(other_scene, 0)]),
        ((target, LEVEL), vec![(other_target, LEVEL)]),
        ((target, CHOICE), vec![(other_target, CHOICE)]),
    ])
    .unwrap();
    let shows = (other_scene, output_index!(SCENE, "scene"));
    rig.capture = Capture::new(&mut rig.parts, &[(other_target, LEVEL), (other_target, CHOICE), shows]);
    rig.parts.controller.commit().unwrap();
    rig.ask(1);
    let [level, choice, there] = rig.play(CHANGE + 256, 128);
    let last = |samples: &[f32]| *samples.last().unwrap();
    assert_eq!((last(&level), last(&choice), last(&there)), (0.8, 1.0, 1.0));
    assert_eq!(rig.shown(other_target, LEVEL), 0.8);
    assert_eq!(rig.shown(other_scene, 0), 1.0);
}

/// A list holds what a Scene can set and nothing else, and a removed module
/// takes its controls out of it.
#[test]
fn the_controller_checks_the_list() {
    let mut rig = Rig::new();
    let (scene, target) = (rig.scene, rig.target);
    let c = &mut rig.parts.controller;
    assert!(matches!(
        c.set_scenes(target, SceneList::default()),
        Err(KudelmaError::NotAScene(_))
    ));
    assert!(matches!(c.ask_scene(target, 0), Err(KudelmaError::NotAScene(_))));
    assert!(c.check_scene_control(scene, 0).is_err(), "no Scene starts another");
    let mut list = two_scenes(target);
    list.controls[1].values[0] = "Perhaps".into();
    assert!(c.set_scenes(scene, list).is_err(), "the control has no such choice");
    c.remove_module(target).unwrap();
    c.commit().unwrap();
    assert!(c.graph().scenes(scene).unwrap().controls.is_empty());
    rig.parts.engine.process(&mut [0.0; 64], &mut [0.0; 64]);
}
