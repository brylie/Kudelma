//! Engine acceptance tests for the Scene module. Spec: `docs/design/scene.md`.

use kudelma_core::{
    Channels, EngineConfig, EngineParts, MidiControl, MidiEvent, MidiMappingOptions, MidiMode, Module, ModuleConfig,
    ModuleDescriptor, ModuleId, ModuleRole, Panel, ParamOptions, ParamSpec, PortDefault, PortIo, PortSpec, ProbeKind,
    ProcessContext, SceneControl, SceneCurve, SceneList, SignalType, create_engine, input, output, param,
};
use kudelma_modules::{clock, math, register_all, transport, ui};
use std::sync::Arc;

/// Writes its two parameters, and the length of the block it is in.
struct Probe([f32; 2]);

impl Module for Probe {
    fn process(&mut self, _ctx: &ProcessContext<'_>, io: &mut PortIo<'_>) {
        let ([], [level, choice, block]) = io.split::<0, 3>();
        let frames = block.len() as f32;
        block.fill(frames);
        level.fill(self.0[0]);
        choice.fill(self.0[1]);
    }

    fn set_param(&mut self, index: usize, value: f32) {
        self.0[index] = value;
    }
}

/// Creates the probe.
fn probe(_config: &ModuleConfig) -> Box<dyn Module> {
    Box::new(Probe([0.0; 2]))
}

/// One output of the probe.
const fn output(name: &'static str) -> PortSpec {
    PortSpec {
        name,
        label: name,
        signal: SignalType::Modulation,
        description: "A test output.",
        default: PortDefault::Value(0.0),
        range: kudelma_core::PortRange::Span(0.0, 1.0),
        channels: Channels::PerChannel,
    }
}

/// One parameter of the probe.
const fn control(name: &'static str) -> ParamSpec {
    ParamSpec {
        name,
        label: name,
        description: "A test parameter.",
        min: 0.0,
        max: 1.0,
        default: 0.0,
        unit: "",
        options: ParamOptions::DEFAULT,
    }
}

pub(super) static PROBE: ModuleDescriptor = ModuleDescriptor {
    id: "test.scene_probe",
    version: 1,
    name: "test.scene_probe",
    category: "Test",
    family: kudelma_core::Family::Interface,
    description: "Writes its parameters.",
    inputs: &[],
    outputs: &[output("level"), output("choice"), output("block")],
    params: &[control("level"), control("choice").integer().choices(&["Off", "On"])],
    role: ModuleRole::Dsp(probe),
    panel: Panel::EMPTY,
    displays: &[],
    data: &[],
    roles: &[],
};

pub(super) const LEVEL: usize = 0;
pub(super) const CHOICE: usize = 1;
/// Frames in a bar at 120 BPM in 4/4, at 48 kHz.
pub(super) const BAR: usize = 96_000;

/// An engine with a Scene and a probe, whose outputs are recorded.
pub(super) struct Rig {
    pub(super) parts: EngineParts,
    pub(super) scene: ModuleId,
    pub(super) probe: ModuleId,
    /// The last value of a fourth probe, if a test adds one.
    pub(super) last_extra: f32,
}

impl Rig {
    /// Two scenes: level 0.2 and Off, then level 0.8 and On. The transport runs.
    pub(super) fn new() -> Self {
        let mut registry = kudelma_core::Registry::new();
        register_all(&mut registry).expect("built-ins");
        registry.register(&PROBE).expect("probe");
        let mut parts = create_engine(Arc::new(registry), EngineConfig::with_sample_rate(48_000.0));
        let c = &mut parts.controller;
        let probe = c.add_module(&PROBE).unwrap();
        let scene = c.add_module(&ui::SCENE).unwrap();
        c.set_param(probe, LEVEL, 0.2).unwrap();
        for port in PROBE.output_keys() {
            let output = c.output(probe, port).unwrap();
            c.add_probe(output, ProbeKind::Scope).unwrap();
        }
        c.set_scenes(
            scene,
            SceneList {
                names: vec![String::new(); 2],
                controls: vec![
                    SceneControl {
                        target: probe,
                        param: LEVEL,
                        values: vec![0.2.into(), 0.8.into()],
                        curve: None,
                        now: None,
                    },
                    SceneControl {
                        target: probe,
                        param: CHOICE,
                        values: vec!["Off".into(), "On".into()],
                        curve: None,
                        now: None,
                    },
                ],
            },
        )
        .unwrap();
        c.set_running(true).unwrap();
        c.commit().unwrap();
        Self {
            parts,
            scene,
            probe,
            last_extra: 0.0,
        }
    }

    /// Plays `frames` in calls of `block`, and returns each frame of the
    /// level, of the choice, and of the block length.
    pub(super) fn play(&mut self, frames: usize, block: usize) -> [Vec<f32>; 3] {
        let mut out = [Vec::new(), Vec::new(), Vec::new()];
        let mut left = vec![0.0; block];
        let mut right = vec![0.0; block];
        let mut played = 0;
        while played < frames {
            let n = block.min(frames - played);
            self.parts.engine.process(&mut left[..n], &mut right[..n]);
            played += n;
            for chunk in self.parts.telemetry.scope() {
                // Probes are numbered from 1 in the order they were added.
                match out.get_mut(chunk.probe.0 as usize - 1) {
                    Some(out) => out.extend_from_slice(chunk.samples()),
                    None => self.last_extra = *chunk.samples().last().unwrap(),
                }
            }
        }
        out
    }

    /// Sets a parameter of the Scene, by key.
    pub(super) fn set(&mut self, key: kudelma_core::ParamKey, value: f32) {
        self.parts.controller.set(self.scene, key, value).unwrap();
    }

    /// Presses the letter of `scene`.
    pub(super) fn press(&mut self, scene: usize) {
        self.parts.controller.ask_scene(self.scene, scene).unwrap();
    }

    /// The value in the graph after what the engine set is copied to it.
    pub(super) fn shown(&mut self, module: ModuleId, param: usize) -> f32 {
        self.parts.controller.sync_midi();
        self.parts.controller.graph().node(module).unwrap().params[param]
    }

    /// Cables a Constant that sends `sent` into an input of the Scene, and
    /// returns it.
    pub(super) fn cable(&mut self, input: kudelma_core::InputKey, sent: f32) -> ModuleId {
        let c = &mut self.parts.controller;
        let value = c.add_module(&math::CONSTANT).unwrap();
        c.set(value, param!(math::CONSTANT, "value"), sent).unwrap();
        c.connect_ports(value, output!(math::CONSTANT, "out"), self.scene, input)
            .unwrap();
        c.commit().unwrap();
        value
    }
}

/// A press waits for the bar, then each control is half way after 2 of 4 bars,
/// and has the stored value to the bit after 4. A choice changes at the end.
#[test]
fn a_morph_of_four_bars_is_half_way_after_two() {
    let mut rig = Rig::new();
    rig.play(1000, 128);
    rig.press(1);
    let [level, choice, _] = rig.play(BAR * 5, 128);
    // The recording starts at frame 1000.
    let at = |frame: usize| frame - 1000;
    assert_eq!(level[at(BAR) - 40], 0.2, "it waits for the bar");
    assert!((level[at(BAR * 3)] - 0.5).abs() < 0.001, "{}", level[at(BAR * 3)]);
    assert_eq!(choice[at(BAR * 5) - 40], 0.0, "a choice does not change on the way");
    assert_eq!(level[at(BAR * 5)], 0.8);
    assert_eq!(choice[at(BAR * 5)], 1.0);
    let (scene, probe) = (rig.scene, rig.probe);
    assert_eq!(rig.shown(probe, LEVEL), 0.8);
    assert_eq!(rig.shown(probe, CHOICE), 1.0);
    assert_eq!(rig.shown(scene, param!(ui::SCENE, "scene").index()), 1.0);
}

/// The level at each quarter of a morph of 4 bars that starts at the first bar
/// line, and its last value. `own` is the control's curve. `during` runs half
/// way.
fn curved(curve: SceneCurve, own: Option<SceneCurve>, during: impl FnOnce(&mut Rig)) -> [f32; 4] {
    let mut rig = Rig::new();
    rig.set(param!(ui::SCENE, "curve"), curve as usize as f32);
    let c = &mut rig.parts.controller;
    let mut list = c.graph().scenes(rig.scene).unwrap().clone();
    list.controls[0].curve = own;
    c.set_scenes(rig.scene, list).unwrap();
    c.commit().unwrap();
    rig.play(1000, 128);
    rig.press(1);
    let mut level = rig.play(BAR * 3 - 1000 + 256, 128)[0].clone();
    during(&mut rig);
    level.extend(rig.play(BAR * 2, 128)[0].iter());
    [2, 3, 4, 5].map(|bar| level[BAR * bar - 1000])
}

/// The Scene's curve bends the way of a control, and a curve of its own comes
/// first. Every curve ends on the stored value to the bit.
#[test]
fn a_curve_bends_the_way() {
    let part = |part: f32| 0.2 + 0.6 * part;
    let near = |found: [f32; 4], parts: [f32; 3]| {
        for (found, part) in found.into_iter().zip(parts.map(part)) {
            assert!((found - part).abs() < 0.001, "{found} is not {part}");
        }
        assert_eq!(found[3], 0.8);
    };
    let still = |_: &mut Rig| {};
    use SceneCurve::{Even, SlowBoth, SlowEnd, SlowStart};
    near(curved(Even, None, still), [0.25, 0.5, 0.75]);
    near(curved(SlowStart, None, still), [0.0625, 0.25, 0.5625]);
    near(curved(SlowEnd, None, still), [0.4375, 0.75, 0.9375]);
    near(curved(SlowBoth, None, still), [0.15625, 0.5, 0.84375]);
    near(curved(SlowStart, Some(SlowEnd), still), [0.4375, 0.75, 0.9375]);
    near(curved(SlowStart, Some(Even), still), [0.25, 0.5, 0.75]);
}

/// A new curve during a morph, of the Scene or of the control, counts from the
/// next change. The morph goes on to the bit, so nothing jumps.
#[test]
fn a_new_curve_waits_for_the_next_change() {
    let before = curved(SceneCurve::SlowStart, None, |_| {});
    let of_the_scene = curved(SceneCurve::SlowStart, None, |rig| {
        rig.set(param!(ui::SCENE, "curve"), 2.0);
    });
    assert_eq!(of_the_scene, before);
    let of_the_control = curved(SceneCurve::SlowStart, None, |rig| {
        let c = &mut rig.parts.controller;
        let mut list = c.graph().scenes(rig.scene).unwrap().clone();
        list.controls[0].curve = Some(SceneCurve::SlowEnd);
        c.set_scenes(rig.scene, list).unwrap();
        c.commit().unwrap();
    });
    assert_eq!(of_the_control, before);
}

/// The output is the same to the bit at any block size, with a request from a
/// cable, a morph, and a cut at the bar.
#[test]
fn the_block_size_changes_nothing() {
    let play = |block: usize| {
        let mut rig = Rig::new();
        rig.set(param!(ui::SCENE, "morph"), 1.0);
        rig.set(param!(ui::SCENE, "unit"), 0.0);
        rig.set(param!(ui::SCENE, "start_at"), 1.0);
        let c = &mut rig.parts.controller;
        let ticks = c.add_module(&clock::CLOCK).unwrap();
        c.connect_ports(
            ticks,
            output!(clock::CLOCK, "trigger"),
            rig.scene,
            input!(ui::SCENE, "next"),
        )
        .unwrap();
        c.commit().unwrap();
        let [level, choice, _] = rig.play(BAR, block);
        [level, choice]
    };
    let long = play(512);
    let morphs = |v: &f32| *v > 0.4 && *v < 0.6;
    assert!(long[0].iter().any(morphs), "it was on the way");
    assert!(long[0].contains(&0.8) && long[1].contains(&1.0), "a scene arrived");
    for block in [1, 77] {
        let short = play(block);
        assert!(short == long, "block {block} differs");
    }
}

/// A trigger that rises on the bar line starts the scene there. With no morph,
/// the values are there one grid step after the line.
#[test]
fn a_trigger_on_the_line_is_in_time() {
    let mut rig = Rig::new();
    rig.set(param!(ui::SCENE, "morph"), 0.0);
    let gate = rig.cable(input!(ui::SCENE, "next"), 0.0);
    rig.play(BAR, 100);
    rig.parts
        .controller
        .set(gate, param!(math::CONSTANT, "value"), 1.0)
        .unwrap();
    let [level, ..] = rig.play(BAR / 2, 100);
    let change = level.iter().position(|&v| v == 0.8).expect("the scene came");
    assert!(change <= 64, "it came {change} frames after the line");
}

/// A cut at the bar is there on the first frame of the bar, and at most 31
/// frames before it.
#[test]
fn a_cut_is_there_for_the_first_note_of_the_bar() {
    let mut rig = Rig::new();
    // A tempo whose bar lines fall between two grid points.
    rig.parts.controller.set_tempo(121.0).unwrap();
    rig.set(param!(ui::SCENE, "morph"), 0.0);
    rig.play(1000, 128);
    rig.press(1);
    let line = (4.0 * 60.0 / 121.0 * 48_000.0_f64).ceil() as usize - 1000;
    let [level, ..] = rig.play(BAR, 128);
    assert_eq!(level[line], 0.8);
    assert_eq!(level[line - 33], 0.2);
}

/// A control turned on screen or by MIDI during a morph stays, and the other
/// arrives.
#[test]
fn a_turned_control_leaves_the_morph() {
    const CC: MidiControl = MidiControl {
        channel: 0,
        controller: 74,
    };
    for midi in [false, true] {
        let mut rig = Rig::new();
        let probe = rig.probe;
        if midi {
            rig.parts.controller.map_midi(CC, probe, LEVEL).unwrap();
            rig.parts.controller.commit().unwrap();
        }
        rig.play(1000, 128);
        rig.press(1);
        rig.play(BAR * 2, 128);
        if midi {
            assert!(rig.parts.midi.send(MidiEvent::control_change(0, 0, 74, 0)));
        } else {
            rig.parts.controller.set_param(probe, LEVEL, 0.0).unwrap();
        }
        let [level, choice, _] = rig.play(BAR * 3, 128);
        assert!(level[200..].iter().all(|&v| v == 0.0), "it stays (MIDI: {midi})");
        assert_eq!(choice.last(), Some(&1.0));
        assert_eq!(rig.shown(probe, LEVEL), 0.0);
    }
}

/// A cable added during a morph swaps the schedule, and the morph is the same
/// to the bit as without the edit.
#[test]
fn a_cable_added_keeps_the_morph() {
    let morph = |edit: bool| {
        let mut rig = Rig::new();
        rig.play(1000, 128);
        rig.press(1);
        let mut level = rig.play(BAR * 2, 128)[0].clone();
        for _ in 0..4 {
            if edit {
                let c = &mut rig.parts.controller;
                let from = c.add_module(&math::CONSTANT).unwrap();
                let to = c.add_module(&math::ADD).unwrap();
                c.connect_ports(from, output!(math::CONSTANT, "out"), to, input!(math::ADD, "a"))
                    .unwrap();
                c.commit().unwrap();
            }
            level.extend_from_slice(&rig.play(BAR / 2, 128)[0]);
        }
        level.extend_from_slice(&rig.play(BAR, 128)[0]);
        level
    };
    let still = morph(false);
    assert_eq!(still.last(), Some(&0.8));
    assert!(morph(true) == still);
}

/// A Scene at rest, and one that waits for its line, split no block. A morph
/// splits them at the grid.
#[test]
fn a_scene_at_rest_costs_no_split() {
    let mut rig = Rig::new();
    assert!(rig.play(1024, 128)[2].iter().all(|&n| n == 128.0));
    rig.press(1);
    // The first block after a press ends at the grid, where the module reads it.
    rig.play(128, 128);
    assert!(rig.play(1024, 128)[2].iter().all(|&n| n == 128.0));
    rig.play(BAR, 128);
    assert!(rig.play(1024, 128)[2].iter().all(|&n| n == 32.0));
    // With the Scene gone, even in its morph, nothing splits a block.
    let scene = rig.scene;
    rig.parts.controller.remove_module(scene).unwrap();
    rig.parts.controller.commit().unwrap();
    rig.play(1024, 128);
    assert!(rig.play(1024, 128)[2].iter().all(|&n| n == 128.0));
}

/// The knob, the file, and the engine agree after a morph, for a screen that
/// reads each block and for one that reads nothing until the end.
#[test]
fn a_slow_screen_loses_no_value() {
    for slow in [false, true] {
        let mut rig = Rig::new();
        let probe = rig.probe;
        rig.play(1000, 128);
        rig.press(1);
        let mut heard = 0.0;
        for _ in 0..(BAR * 6 / 512) {
            heard = *rig.play(512, 128)[0].last().unwrap();
            if !slow {
                rig.shown(probe, LEVEL);
            }
        }
        assert_eq!(heard, 0.8, "the engine (slow: {slow})");
        assert_eq!(rig.shown(probe, LEVEL), 0.8, "the knob (slow: {slow})");
        assert_eq!(rig.shown(probe, CHOICE), 1.0);
        assert_eq!(rig.shown(rig.scene, param!(ui::SCENE, "scene").index()), 1.0);
        let file = kudelma_patch::Patch::from_graph("Slow", rig.parts.controller.graph());
        let saved = file.modules.iter().find(|module| module.id == probe.0).unwrap();
        assert_eq!(saved.params["level"], 0.8.into(), "the file (slow: {slow})");
    }
}

/// A control with a MIDI mapping and a place in a Scene follows the last
/// change. After the scene, an Absolute mapping jumps to the hardware, and a
/// Pickup waits until the hardware passes the value.
#[test]
fn a_mapped_control_in_a_scene_follows_the_last_change() {
    const CC: MidiControl = MidiControl {
        channel: 0,
        controller: 74,
    };
    for mode in [MidiMode::Absolute, MidiMode::Pickup] {
        let mut rig = Rig::new();
        let probe = rig.probe;
        let options = MidiMappingOptions {
            mode,
            ..MidiMappingOptions::default()
        };
        let c = &mut rig.parts.controller;
        c.map_midi_with(CC, probe, LEVEL, options).unwrap();
        c.commit().unwrap();
        let turn = |rig: &mut Rig, value: u8| {
            assert!(rig.parts.midi.send(MidiEvent::control_change(0, 0, 74, value)));
            *rig.play(1024, 128)[0].last().unwrap()
        };
        rig.play(1000, 128);
        rig.press(1);
        rig.play(BAR * 2, 128);
        // Between 0.2 and 0.5, so far on the way.
        let during = turn(&mut rig, 0);
        let pickup = mode == MidiMode::Pickup;
        assert_eq!(during == 0.0, !pickup, "a Pickup that waits sets nothing");
        // It passes the value, so the Pickup follows too.
        assert_eq!(turn(&mut rig, 127), 1.0);
        assert_eq!(*rig.play(BAR * 4, 128)[0].last().unwrap(), 1.0, "it left the morph");
        // The next scene takes it back.
        rig.press(0);
        assert_eq!(*rig.play(BAR * 5, 128)[0].last().unwrap(), 0.2);
        let after = turn(&mut rig, 100);
        assert_eq!(after, if pickup { 0.2 } else { 100.0 / 127.0 });
        assert_eq!(turn(&mut rig, 10), 10.0 / 127.0);
        assert_eq!(rig.shown(probe, LEVEL), 10.0 / 127.0);
    }
}

/// Values that a Scene set between the compile and the swap are not put back.
#[test]
fn a_late_swap_does_not_put_values_back() {
    let mut rig = Rig::new();
    rig.play(1000, 128);
    rig.press(1);
    let [level, ..] = rig.play(BAR * 2, 128);
    // No sync since the morph began: the graph still has the first value.
    rig.parts.controller.add_module(&math::CONSTANT).unwrap();
    rig.parts.controller.commit().unwrap();
    let [after, ..] = rig.play(1000, 128);
    assert!(after[0] >= *level.last().unwrap());
}

/// When the transport stops during a morph in bars, the morph waits, and it
/// goes on when the transport does.
#[test]
fn a_morph_waits_for_a_stopped_transport() {
    let mut rig = Rig::new();
    rig.play(1000, 128);
    rig.press(1);
    rig.play(BAR * 2, 128);
    rig.parts.controller.set_running(false).unwrap();
    let [still, ..] = rig.play(BAR, 128);
    assert!(still[64..].iter().all(|&v| v == still[64]), "it waits");
    assert!(still[64] > 0.2 && still[64] < 0.8);
    rig.parts.controller.set_running(true).unwrap();
    let [level, ..] = rig.play(BAR * 3, 128);
    assert!(level[0] >= still[64]);
    assert_eq!(level.last(), Some(&0.8));
}

/// While the transport is stopped, a scene in bars is a cut, at once.
#[test]
fn a_stopped_transport_gives_a_cut() {
    let mut rig = Rig::new();
    rig.parts.controller.set_running(false).unwrap();
    rig.play(1000, 128);
    rig.press(1);
    let [level, ..] = rig.play(1000, 128);
    assert_eq!(level[32], 0.8);
}

/// A cable into Select that already has a value when the patch opens changes
/// nothing. After that, a new step asks for its scene.
#[test]
fn select_asks_when_its_step_changes() {
    let mut rig = Rig::new();
    rig.set(param!(ui::SCENE, "morph"), 0.0);
    rig.set(param!(ui::SCENE, "start_at"), 0.0);
    let value = rig.cable(input!(ui::SCENE, "select"), 0.75);
    let key = param!(math::CONSTANT, "value");
    assert!(rig.play(1000, 128)[0].iter().all(|&v| v == 0.2), "it opens as saved");
    rig.parts.controller.set(value, key, 0.1).unwrap();
    rig.play(1000, 128);
    rig.parts.controller.set(value, key, 0.9).unwrap();
    assert_eq!(rig.play(1000, 128)[0].last(), Some(&0.8));
}

/// An edge into Next or Previous asks for the scene on that side, and each
/// arrival fires Done and moves the Scene output.
#[test]
fn next_and_previous_step_through_the_scenes() {
    for input in [input!(ui::SCENE, "next"), input!(ui::SCENE, "previous")] {
        let mut rig = Rig::new();
        rig.set(param!(ui::SCENE, "morph"), 0.0);
        rig.set(param!(ui::SCENE, "start_at"), 0.0);
        let gate = rig.cable(input, 0.0);
        let c = &mut rig.parts.controller;
        // The fourth and the fifth probe.
        for port in [output!(ui::SCENE, "done"), output!(ui::SCENE, "scene")] {
            let out = c.output(rig.scene, port).unwrap();
            c.add_probe(out, ProbeKind::Scope).unwrap();
        }
        c.commit().unwrap();
        // Each frame of the Scene's two outputs.
        let play = |rig: &mut Rig, frames: usize| {
            let mut heard = [Vec::new(), Vec::new()];
            let (mut left, mut right) = ([0.0; 100], [0.0; 100]);
            for _ in 0..frames / 100 {
                rig.parts.engine.process(&mut left, &mut right);
                for chunk in rig.parts.telemetry.scope() {
                    if let Some(out) = (chunk.probe.0 as usize).checked_sub(4) {
                        heard[out].extend_from_slice(chunk.samples());
                    }
                }
            }
            heard
        };
        let [done, scene] = play(&mut rig, 1000);
        assert!(done.iter().all(|&v| v == 0.0) && scene.last() == Some(&0.25));
        let high = param!(math::CONSTANT, "value");
        rig.parts.controller.set(gate, high, 1.0).unwrap();
        let [done, scene] = play(&mut rig, 1000);
        assert!(done.contains(&1.0), "{}", input.name());
        assert_eq!(scene.last(), Some(&0.75), "{}", input.name());
    }
}

/// A MIDI control on the letter sweeps the scenes that exist, and the letter in
/// the graph is the scene that is there, not the one asked for.
#[test]
fn midi_on_the_letter_asks_for_a_scene() {
    const CC: MidiControl = MidiControl {
        channel: 0,
        controller: 20,
    };
    let mut rig = Rig::new();
    let letter = param!(ui::SCENE, "scene").index();
    let scene = rig.scene;
    rig.parts.controller.map_midi(CC, scene, letter).unwrap();
    rig.parts.controller.commit().unwrap();
    rig.play(1000, 128);
    assert!(rig.parts.midi.send(MidiEvent::control_change(0, 0, 20, 127)));
    rig.play(1000, 128);
    assert_eq!(rig.shown(scene, letter), 0.0, "it is on its way");
    rig.play(BAR * 5, 128);
    assert_eq!(rig.shown(scene, letter), 1.0);
    let probe = rig.probe;
    assert_eq!(rig.shown(probe, LEVEL), 0.8);
}

/// A removed module takes its controls out of the list, and a Scene refuses
/// its own controls and those of the Transport.
#[test]
fn the_list_follows_the_modules() {
    let mut rig = Rig::new();
    let (scene, probe) = (rig.scene, rig.probe);
    let morph = param!(ui::SCENE, "morph").index();
    let c = &mut rig.parts.controller;
    assert!(c.check_scene_control(scene, morph).is_err());
    let song = c.add_module(&transport::TRANSPORT).unwrap();
    let tempo = param!(transport::TRANSPORT, "tempo").index();
    assert!(c.check_scene_control(song, tempo).is_err());
    rig.parts.controller.remove_module(probe).unwrap();
    rig.parts.controller.commit().unwrap();
    assert!(rig.parts.controller.graph().scenes(scene).unwrap().controls.is_empty());
    rig.parts.engine.process(&mut [0.0; 64], &mut [0.0; 64]);
}

/// In a stacked sub-patch the controls of every copy, and the Scenes of the
/// other copies, follow copy 0.
#[test]
fn the_copies_of_a_stack_follow_the_first() {
    let mut rig = Rig::new();
    let (scene, probe) = (rig.scene, rig.probe);
    let c = &mut rig.parts.controller;
    let other_probe = c.add_module(&PROBE).unwrap();
    let other_scene = c.add_module(&ui::SCENE).unwrap();
    let letter = param!(ui::SCENE, "scene").index();
    c.set_midi_followers([
        ((scene, letter), vec![(other_scene, letter)]),
        ((probe, LEVEL), vec![(other_probe, LEVEL)]),
        ((probe, CHOICE), vec![(other_probe, CHOICE)]),
    ])
    .unwrap();
    let send = output!(ui::SCENE, "scene");
    let out = c.output(other_scene, send).unwrap();
    c.add_probe(out, ProbeKind::Scope).unwrap();
    c.commit().unwrap();
    rig.play(1000, 128);
    rig.press(1);
    rig.play(BAR * 5, 128);
    assert_eq!(rig.shown(other_probe, LEVEL), 0.8);
    assert_eq!(rig.shown(other_probe, CHOICE), 1.0);
    assert_eq!(rig.shown(other_scene, letter), 1.0);
    assert_eq!(rig.last_extra, 0.75, "its output says the same");
}

/// A jump in the song on a grid frame keeps the part of the morph that is done
/// (rule 5): the control goes on from where it was.
#[test]
fn a_jump_in_the_song_keeps_the_part_that_is_done() {
    let mut rig = Rig::new();
    rig.play(1024, 128);
    rig.press(1);
    let [before, ..] = rig.play(BAR * 3 - 1024, 128);
    let half = *before.last().unwrap();
    assert!((half - 0.5).abs() < 0.001, "{half}");
    rig.parts.controller.reset_transport().unwrap();
    let [after, ..] = rig.play(BAR * 2 + 128, 128);
    assert!((after[0] - half).abs() < 0.001, "{} after {half}", after[0]);
    assert!((after[BAR] - 0.65).abs() < 0.001, "{}", after[BAR]);
    assert_eq!(after.last(), Some(&0.8));
}

/// The Scene of another copy says how far the change is, as copy 0 does, and
/// nothing once it is over.
#[test]
fn a_copy_shows_how_far_the_change_is() {
    let mut rig = Rig::new();
    let scene = rig.scene;
    let c = &mut rig.parts.controller;
    let other = c.add_module(&ui::SCENE).unwrap();
    let letter = param!(ui::SCENE, "scene").index();
    c.set_midi_followers([((scene, letter), vec![(other, letter)])])
        .unwrap();
    c.commit().unwrap();
    let travel = |rig: &Rig, id| {
        let key = kudelma_core::display!(ui::SCENE, "travel");
        rig.parts.controller.display(id, key.index()).unwrap()
    };
    rig.play(1024, 128);
    rig.press(1);
    rig.play(BAR * 3 - 1024, 128);
    assert!((travel(&rig, other) - 0.5).abs() < 0.01, "{}", travel(&rig, other));
    rig.play(BAR * 3, 128);
    assert_eq!(travel(&rig, other), travel(&rig, scene));
}

/// Next and Previous on one sample count one after the other, so with a scene
/// asked for and taken back nothing changes.
#[test]
fn next_and_previous_together_change_nothing() {
    let mut rig = Rig::new();
    rig.set(param!(ui::SCENE, "morph"), 0.0);
    rig.set(param!(ui::SCENE, "start_at"), 0.0);
    let gate = rig.cable(input!(ui::SCENE, "next"), 0.0);
    let c = &mut rig.parts.controller;
    let previous = input!(ui::SCENE, "previous");
    c.connect_ports(gate, output!(math::CONSTANT, "out"), rig.scene, previous)
        .unwrap();
    c.commit().unwrap();
    rig.play(1000, 100);
    rig.parts
        .controller
        .set(gate, param!(math::CONSTANT, "value"), 1.0)
        .unwrap();
    rig.play(1000, 100);
    let scene = rig.scene;
    assert_eq!(rig.shown(scene, param!(ui::SCENE, "scene").index()), 0.0);
}
