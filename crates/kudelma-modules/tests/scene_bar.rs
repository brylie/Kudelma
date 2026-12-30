//! Engine acceptance tests for the bar of the Scene module: a hand, MIDI, a
//! cable, and a letter move the same bar. Spec: `docs/design/scene.md`, The bar.

use super::scene::{BAR, CHOICE, LEVEL, Rig};
use kudelma_core::{
    MidiControl, MidiEvent, MidiMappingOptions, MidiMode, ModuleId, ParamKey, ProbeKind, SceneCurve, SceneDoing,
    SceneList, display, input, output, param,
};
use kudelma_modules::{lfo, math, ui};
use kudelma_patch::{FlatIds, Patch};

const FROM: ParamKey = param!(ui::SCENE, "from");
const POSITION: ParamKey = param!(ui::SCENE, "position");
const TO: ParamKey = param!(ui::SCENE, "to");
const CC: MidiControl = MidiControl {
    channel: 0,
    controller: 74,
};

impl Rig {
    /// A Rig whose changes begin at once and last a second.
    fn quick() -> Self {
        let mut rig = Self::new();
        rig.set(param!(ui::SCENE, "start_at"), 0.0);
        rig.set(param!(ui::SCENE, "unit"), 2.0);
        rig.set(param!(ui::SCENE, "morph"), 1.0);
        rig.play(256, 128);
        rig
    }

    /// The same with a third scene: level 0.4 and Off.
    fn with_three() -> Self {
        let mut rig = Self::quick();
        rig.change(|list| {
            list.names.push(String::new());
            list.controls[0].values.push(0.4.into());
            list.controls[1].values.push("Off".into());
        });
        rig
    }

    /// Changes what the Scene stores.
    fn change(&mut self, change: impl FnOnce(&mut SceneList)) {
        let c = &mut self.parts.controller;
        let mut list = c.graph().scenes(self.scene).unwrap().clone();
        change(&mut list);
        c.set_scenes(self.scene, list).unwrap();
        c.commit().unwrap();
        self.play(256, 128);
    }

    /// A hand moves the bar. Gives the level and the choice after it.
    fn hold(&mut self, place: f32) -> [f32; 2] {
        self.parts.controller.move_scene(self.scene, place).unwrap();
        self.after(256)
    }

    /// The level and the choice after `frames`.
    fn after(&mut self, frames: usize) -> [f32; 2] {
        let [level, choice, _] = self.play(frames, 128);
        [*level.last().unwrap(), *choice.last().unwrap()]
    }

    /// A parameter of the Scene as the graph has it.
    fn own(&mut self, key: ParamKey) -> f32 {
        let scene = self.scene;
        self.shown(scene, key.index())
    }

    /// What the module says that it does.
    fn doing(&self) -> SceneDoing {
        let key = display!(ui::SCENE, "doing");
        SceneDoing::ALL[self.parts.controller.display(self.scene, key.index()).unwrap() as usize]
    }

    /// Moves a cable's Constant to `value`.
    fn send(&mut self, from: ModuleId, value: f32) -> [f32; 2] {
        let key = param!(math::CONSTANT, "value");
        self.parts.controller.set(from, key, value).unwrap();
        self.after(BAR / 4)
    }
}

/// The largest step between two frames.
fn largest_step(level: &[f32]) -> f32 {
    level
        .windows(2)
        .map(|pair| (pair[1] - pair[0]).abs())
        .fold(0.0, f32::max)
}

/// One place of the bar is one mix, to the bit: in a morph, on the way back, by
/// hand, and by a cable. So a Slow start is a slow end on the way back.
#[test]
fn a_place_is_a_mix() {
    let curved = || {
        let mut rig = Rig::quick();
        rig.set(param!(ui::SCENE, "curve"), SceneCurve::SlowStart as usize as f32);
        rig
    };
    for back in [false, true] {
        let mut morph = curved();
        morph.press(1);
        if back {
            morph.after(BAR);
            morph.press(0);
        }
        let [heard, _] = morph.after(BAR / 8);
        let place = morph.own(POSITION);
        assert!(place > 0.1 && place < 0.9, "{place}");
        assert!(
            (heard - (0.2 + 0.6 * place * place)).abs() < 0.001,
            "{heard} at {place}"
        );
        assert_eq!(curved().hold(place)[0], heard, "by hand (back: {back})");
        let mut cable = curved();
        cable.cable(input!(ui::SCENE, "position"), place);
        assert_eq!(cable.after(BAR / 4)[0], heard, "by a cable (back: {back})");
        assert_eq!(cable.own(POSITION), place);
    }
}

/// A letter pressed with the bar between two scenes, one of the two or a third,
/// begins with no jump and ends on the scene.
#[test]
fn a_letter_between_two_scenes_makes_no_jump() {
    for (scene, end) in [(0, [0.2, 0.0]), (1, [0.8, 1.0]), (2, [0.4, 0.0])] {
        let mut rig = Rig::with_three();
        assert!((rig.hold(0.75)[0] - 0.65).abs() < 1e-5);
        rig.press(scene);
        let [level, choice, _] = rig.play(BAR, 128);
        assert!(largest_step(&level) < 0.002, "{scene}: {}", largest_step(&level));
        assert_eq!([*level.last().unwrap(), *choice.last().unwrap()], end, "{scene}");
        assert_eq!(rig.own(param!(ui::SCENE, "scene")), scene as f32);
    }
}

/// A third letter holds what was heard at the end that is left, and so does a
/// scene with a turned control. The way back to it brings that back, a choice
/// too.
#[test]
fn the_way_back_brings_back_what_was_heard() {
    let mut rig = Rig::quick();
    let probe = rig.probe;
    rig.parts.controller.set_param(probe, LEVEL, 0.35).unwrap();
    rig.parts.controller.set_param(probe, CHOICE, 1.0).unwrap();
    rig.after(256);
    rig.press(1);
    assert_eq!(rig.after(BAR), [0.8, 1.0]);
    assert_eq!((rig.own(FROM), rig.own(TO)), (0.0, 2.0), "from Now to B");
    assert_eq!(rig.hold(0.0), [0.35, 1.0]);

    let mut rig = Rig::with_three();
    rig.hold(0.5);
    rig.press(2);
    assert_eq!(rig.after(BAR), [0.4, 0.0]);
    assert_eq!(rig.hold(0.0)[0], 0.5);
    assert_eq!((rig.own(FROM), rig.own(TO)), (0.0, 3.0), "from Now to C");
}

/// A hand moves the controls at once, with the transport stopped too. A choice
/// changes at the other end and not before.
#[test]
fn a_choice_changes_at_the_other_end() {
    let mut rig = Rig::quick();
    rig.parts.controller.set_running(false).unwrap();
    for (place, heard) in [
        (0.5, [0.5, 0.0]),
        (0.98, [0.788, 0.0]),
        (1.0, [0.8, 1.0]),
        (0.02, [0.212, 1.0]),
        (0.0, [0.2, 0.0]),
    ] {
        let [level, choice] = rig.hold(place);
        assert!((level - heard[0]).abs() < 1e-5, "{level} at {place}");
        assert_eq!(choice, heard[1], "at {place}");
    }
}

/// A hand on the bar ends a morph, and the bar stays where it is let go.
#[test]
fn a_hand_takes_the_bar_over() {
    let mut rig = Rig::quick();
    rig.press(1);
    rig.after(BAR / 8);
    assert_eq!(rig.doing(), SceneDoing::Morphs);
    let [level, _] = rig.hold(0.5);
    assert!((level - 0.5).abs() < 1e-5, "{level}");
    assert_eq!(rig.doing(), SceneDoing::Held);
    assert_eq!(rig.after(BAR), [level, 0.0]);
    assert_eq!(rig.own(param!(ui::SCENE, "scene")), 0.0, "A is still there");
}

/// A control turned between the ends stays, and joins again when the bar brings
/// its value past it.
#[test]
fn a_turned_control_joins_again() {
    let mut rig = Rig::quick();
    let probe = rig.probe;
    rig.hold(0.25);
    rig.parts.controller.set_param(probe, LEVEL, 0.6).unwrap();
    rig.after(256);
    assert_eq!(rig.hold(0.5)[0], 0.6);
    assert_eq!(rig.hold(0.25)[0], 0.6, "not on the way back");
    let [level, _] = rig.hold(0.75);
    assert!((level - 0.65).abs() < 1e-5, "it passed 0.6: {level}");
}

/// With a cable, a letter at an end changes the far scene and nothing is heard.
/// Between the ends it waits until the bar comes to one.
#[test]
fn a_letter_with_a_cable_goes_to_the_far_end() {
    let mut rig = Rig::with_three();
    let cable = rig.cable(input!(ui::SCENE, "position"), 0.0);
    rig.after(256);
    rig.press(2);
    assert_eq!(rig.after(BAR), [0.2, 0.0]);
    assert_eq!((rig.own(FROM), rig.own(TO)), (1.0, 3.0), "from A to C");
    rig.send(cable, 0.5);
    rig.press(1);
    let [level, _] = rig.after(BAR);
    assert!((level - 0.3).abs() < 1e-5, "{level}");
    assert_eq!((rig.doing(), rig.own(TO)), (SceneDoing::WaitsForEnd, 3.0));
    assert_eq!(rig.send(cable, 1.0), [0.4, 0.0]);
    assert_eq!((rig.own(FROM), rig.own(TO)), (2.0, 3.0), "from B to C");
    assert_eq!(rig.send(cable, 0.0), [0.8, 1.0]);
    // A hand cannot move a bar that a cable holds.
    assert_eq!(rig.hold(0.5), [0.8, 1.0]);
    assert_eq!(rig.own(POSITION), 0.0);
}

/// The output is the same to the bit at any block size, with a wave in the
/// Position input, and with one that modulates Position.
#[test]
fn the_block_size_changes_nothing_with_a_wave() {
    let play = |block: usize, cabled: bool| {
        let mut rig = Rig::new();
        let c = &mut rig.parts.controller;
        let wave = c.add_module(&lfo::LFO).unwrap();
        c.set(wave, param!(lfo::LFO, "rate"), 3.0).unwrap();
        let out = output!(lfo::LFO, "out");
        if cabled {
            c.connect_ports(wave, out, rig.scene, input!(ui::SCENE, "position"))
                .unwrap();
        } else {
            c.assign(wave, out, rig.scene, POSITION, 1.0).unwrap();
        }
        c.commit().unwrap();
        let [level, choice, _] = rig.play(BAR / 2, block);
        [level, choice]
    };
    for cabled in [true, false] {
        let long = play(512, cabled);
        assert!(long[0].iter().any(|&v| v > 0.4 && v < 0.6), "cable: {cabled}");
        assert!(long[1].contains(&1.0), "it came to the other end (cable: {cabled})");
        for block in [1, 77] {
            assert!(play(block, cabled) == long, "block {block}, cable: {cabled}");
        }
    }
}

/// MIDI on Position moves the bar. After a letter has moved it, an Absolute
/// fader jumps to its place, and a Pickup waits until it passes the bar.
#[test]
fn midi_moves_the_bar() {
    for mode in [MidiMode::Absolute, MidiMode::Pickup] {
        let mut rig = Rig::quick();
        let scene = rig.scene;
        let options = MidiMappingOptions {
            mode,
            ..MidiMappingOptions::default()
        };
        let c = &mut rig.parts.controller;
        c.map_midi_with(CC, scene, POSITION.index(), options).unwrap();
        c.commit().unwrap();
        let turn = |rig: &mut Rig, value: u8| {
            assert!(rig.parts.midi.send(MidiEvent::control_change(0, 0, 74, value)));
            rig.after(256);
            rig.own(POSITION)
        };
        turn(&mut rig, 0);
        assert_eq!(turn(&mut rig, 127), 1.0);
        assert_eq!(rig.after(256), [0.8, 1.0]);
        rig.press(0);
        assert_eq!(rig.after(BAR), [0.2, 0.0]);
        let pickup = mode == MidiMode::Pickup;
        assert_eq!(turn(&mut rig, 100), if pickup { 0.0 } else { 100.0 / 127.0 });
        assert_eq!(turn(&mut rig, 0), 0.0);
        assert_eq!(turn(&mut rig, 64), 64.0 / 127.0);
    }
}

/// An edit of the patch between two scenes, and a new schedule, move nothing.
/// The bar goes on from there.
#[test]
fn an_edit_between_the_ends_moves_nothing() {
    let mut rig = Rig::with_three();
    rig.hold(0.5);
    rig.press(2);
    rig.after(BAR);
    let [held, _] = rig.hold(0.25);
    for _ in 0..3 {
        rig.parts.controller.add_module(&math::CONSTANT).unwrap();
        rig.parts.controller.commit().unwrap();
        assert_eq!(rig.after(256), [held, 0.0]);
    }
    assert_eq!(rig.hold(0.0)[0], 0.5, "Now is still what it was");
}

/// A patch saved between two scenes, with an end at "Now", opens with the same
/// values and the same way back.
#[test]
fn a_patch_opens_between_two_scenes() {
    let mut rig = Rig::with_three();
    rig.hold(0.5);
    rig.press(2);
    rig.after(BAR);
    let heard = rig.hold(0.25);
    rig.parts.controller.sync_midi();
    let text = Patch::from_graph("Between", rig.parts.controller.graph())
        .to_ron()
        .unwrap();
    let mut again = Rig::new();
    let (scene, probe) = (again.scene, again.probe);
    let c = &mut again.parts.controller;
    for module in [scene, probe] {
        c.remove_module(module).unwrap();
    }
    let mut ids = FlatIds::new();
    Patch::from_ron(&text)
        .unwrap()
        .load_with_ids(c, &mut ids)
        .expect("the patch loads");
    let level = c.output(probe, output!(super::scene::PROBE, "level")).unwrap();
    c.add_probe(level, ProbeKind::Scope).unwrap();
    c.commit().unwrap();
    again.play(BAR, 128);
    assert_eq!([again.last_extra, again.shown(probe, CHOICE)], heard);
    assert_eq!((again.own(FROM), again.own(POSITION), again.own(TO)), (0.0, 0.25, 3.0));
    again.parts.controller.move_scene(scene, 0.0).unwrap();
    again.play(256, 128);
    assert_eq!(again.last_extra, 0.5);
}

/// A cable in Position counts from its first block, so a trigger in that block
/// brings the far scene, at any block size.
#[test]
fn a_trigger_with_a_new_cable_is_heard() {
    for block in [1, 77, 512] {
        let mut rig = Rig::with_three();
        let c = &mut rig.parts.controller;
        for (sent, to) in [
            (0.0, input!(ui::SCENE, "position")),
            (1.0, input!(ui::SCENE, "previous")),
        ] {
            let from = c.add_module(&math::CONSTANT).unwrap();
            c.set(from, param!(math::CONSTANT, "value"), sent).unwrap();
            c.connect_ports(from, output!(math::CONSTANT, "out"), rig.scene, to)
                .unwrap();
        }
        c.commit().unwrap();
        rig.play(1024, block);
        assert_eq!([rig.own(FROM), rig.own(TO)], [1.0, 3.0], "{block}");
    }
}

/// A Pickup on an end that takes no scene now, because the bar is at it, waits
/// from there on. So it brings no scene in with a jump once the bar has left.
#[test]
fn a_pickup_on_an_end_that_stays_waits() {
    let mut rig = Rig::with_three();
    let scene = rig.scene;
    let options = MidiMappingOptions {
        mode: MidiMode::Pickup,
        ..MidiMappingOptions::default()
    };
    let c = &mut rig.parts.controller;
    c.map_midi_with(CC, scene, FROM.index(), options).unwrap();
    c.commit().unwrap();
    let turn = |rig: &mut Rig, value: u8| {
        assert!(rig.parts.midi.send(MidiEvent::control_change(0, 0, 74, value)));
        rig.after(256);
        rig.own(FROM)
    };
    let hardware = |end: f32| (end / 8.0 * 127.0).round() as u8;
    // It catches A, and goes on, which From does not follow.
    assert_eq!(turn(&mut rig, hardware(1.0)), 1.0);
    assert_eq!(turn(&mut rig, hardware(4.0)), 1.0);
    rig.hold(1.0);
    assert_eq!(turn(&mut rig, hardware(3.0)), 1.0, "it waits");
    assert_eq!(turn(&mut rig, hardware(1.0)), 1.0, "it catches");
    // A sweep goes past B, which stands at the other end.
    assert_eq!(turn(&mut rig, hardware(2.0)), 1.0);
    assert_eq!(turn(&mut rig, hardware(3.0)), 3.0);
}

/// A cable holds the bar against the hardware. When it is pulled out, a Pickup
/// whose hardware went away in the meantime waits, so the bar does not jump: the
/// new schedule finds that the bar is not where the hardware left it.
#[test]
fn a_pickup_that_moved_under_a_cable_waits() {
    let mut rig = Rig::quick();
    let scene = rig.scene;
    let options = MidiMappingOptions {
        mode: MidiMode::Pickup,
        ..MidiMappingOptions::default()
    };
    let c = &mut rig.parts.controller;
    c.map_midi_with(CC, scene, POSITION.index(), options).unwrap();
    c.commit().unwrap();
    let turn = |rig: &mut Rig, value: u8| {
        assert!(rig.parts.midi.send(MidiEvent::control_change(0, 0, 74, value)));
        rig.after(256);
        rig.own(POSITION)
    };
    turn(&mut rig, 0);
    let place = turn(&mut rig, 64);
    assert!((place - 64.0 / 127.0).abs() < 1e-6, "it follows: {place}");
    let cable = rig.cable(input!(ui::SCENE, "position"), place);
    rig.after(BAR / 4);
    assert_eq!(turn(&mut rig, 120), place, "the cable holds the bar");
    let c = &mut rig.parts.controller;
    c.remove_module(cable).unwrap();
    c.commit().unwrap();
    rig.after(BAR / 4);
    assert_eq!(rig.own(POSITION), place, "it stays without the cable");
    assert_eq!(turn(&mut rig, 110), place, "it waits");
    assert!((turn(&mut rig, 60) - 60.0 / 127.0).abs() < 1e-6, "it catches");
}
