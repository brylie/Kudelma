//! An output that a control makes stereo (ADR-0114), as the engine sees it.
//! Spec: `docs/design/stereo.md`, An output that opens.

use crate::common::scenes::SCENE;
use crate::stereo_modules::{ADD, OPENS, OUT};
use kudelma_core::{
    Channels, Controller, EngineConfig, EngineParts, MidiControl, ModuleId, OutputRef, Registry, SceneControl,
    SceneList, create_engine, input, output, output_index, param_index,
};
use std::sync::Arc;

/// The control of the stand-in source, and the output it opens.
const OPEN: usize = param_index!(OPENS, "open");
const OPENS_OUT: usize = output_index!(OPENS, "out");

/// The stand-in source into an Add, then the output, with a Scene beside it.
fn patch() -> (EngineParts, ModuleId, ModuleId, ModuleId) {
    let mut registry = Registry::new();
    for descriptor in [&SCENE, &OPENS, &ADD, &OUT] {
        registry.register(descriptor).unwrap();
    }
    let mut parts = create_engine(Arc::new(registry), EngineConfig::default());
    let c = &mut parts.controller;
    let scene = c.add_module(&SCENE).unwrap();
    let source = c.add_module(&OPENS).unwrap();
    let add = c.add_module(&ADD).unwrap();
    let out = c.add_module(&OUT).unwrap();
    c.connect_ports(source, output!(OPENS, "out"), add, input!(ADD, "a"))
        .unwrap();
    c.connect_ports(add, output!(ADD, "out"), out, input!(OUT, "in"))
        .unwrap();
    c.commit().unwrap();
    (parts, scene, source, add)
}

/// A Scene that holds the control makes the output stereo from its commit on,
/// at 0 too. The output stays so when the Scene lets the control go.
#[test]
fn a_scene_opens_the_output() {
    let (mut parts, scene, source, add) = patch();
    let c = &mut parts.controller;
    let from = OutputRef {
        module: source,
        port: OPENS_OUT,
    };
    assert!(!c.last_report().stereo_outputs.contains(&from));
    let list = SceneList {
        controls: vec![SceneControl {
            target: source,
            param: OPEN,
            values: vec![0.0.into()],
            curve: None,
            now: None,
        }],
        ..SceneList::default()
    };
    c.set_scenes(scene, list).unwrap();
    c.commit().unwrap();
    assert!(c.last_report().stereo_outputs.contains(&from));
    assert!(c.last_report().runs_per_channel(add));
    let revision = c.revision();
    c.set_param(source, OPEN, 0.5).unwrap();
    assert_eq!(c.revision(), revision, "a turn of a ready knob compiles nothing");
    c.set_param(source, OPEN, 0.0).unwrap();
    c.set_scenes(scene, SceneList::default()).unwrap();
    c.commit().unwrap();
    assert!(c.last_report().stereo_outputs.contains(&from));
}

/// A control that follows another one opens its output when a MIDI mapping or a
/// Scene holds the one it follows, since either can then move both. With
/// neither, nothing can move it, and the output stays mono.
#[test]
fn a_follower_opens_the_output_when_its_source_can_move() {
    /// Leaves the parameter it follows to the hand.
    fn by_hand(_: &mut Controller, _: ModuleId, _: ModuleId) {}
    /// Maps it to a MIDI control.
    fn mapped(c: &mut Controller, _: ModuleId, first: ModuleId) {
        let control = MidiControl {
            channel: 0,
            controller: 20,
        };
        c.map_midi(control, first, OPEN).unwrap();
    }
    /// Gives it to the Scene.
    fn in_a_scene(c: &mut Controller, scene: ModuleId, first: ModuleId) {
        let list = SceneList {
            controls: vec![SceneControl {
                target: first,
                param: OPEN,
                values: vec![0.0.into()],
                curve: None,
                now: None,
            }],
            ..SceneList::default()
        };
        c.set_scenes(scene, list).unwrap();
    }
    type Hold = fn(&mut Controller, ModuleId, ModuleId);
    let holds: [(&str, Hold, bool); 3] = [
        ("by hand", by_hand, false),
        ("mapped", mapped, true),
        ("in a Scene", in_a_scene, true),
    ];
    for (name, hold, opens) in holds {
        let (mut parts, scene, source, add) = patch();
        let c = &mut parts.controller;
        let first = c.add_module(&OPENS).unwrap();
        c.set_midi_followers([((first, OPEN), vec![(source, OPEN)])]).unwrap();
        hold(c, scene, first);
        c.commit().unwrap();
        let from = OutputRef {
            module: source,
            port: OPENS_OUT,
        };
        assert_eq!(c.last_report().stereo_outputs.contains(&from), opens, "{name}");
        assert_eq!(c.last_report().runs_per_channel(add), opens, "{name}");
    }
}

/// A new engine for the same patch, as after a change of the audio output,
/// keeps an output open that the control opened and left (rule 29). A patch
/// that never opened stays closed.
#[test]
fn a_rebuilt_engine_keeps_an_open_output() {
    for turned in [true, false] {
        let (mut parts, _, source, add) = patch();
        let c = &mut parts.controller;
        if turned {
            c.set_param(source, OPEN, 0.5).unwrap();
            c.set_param(source, OPEN, 0.0).unwrap();
        }
        let from = OutputRef {
            module: source,
            port: OPENS_OUT,
        };
        let config = EngineConfig::with_sample_rate(44_100.0);
        let mut rebuilt = c.rebuild(config).unwrap();
        // Twice, as a second change of the output takes the first one's copy.
        for _ in 0..2 {
            let report = rebuilt.controller.last_report();
            assert_eq!(report.stereo_outputs.contains(&from), turned);
            assert_eq!(report.runs_per_channel(add), turned);
            rebuilt = rebuilt.controller.rebuild(EngineConfig::default()).unwrap();
        }
    }
}

/// With the control at its lowest, the report is that of the same patch with
/// an ordinary output: the same widths, copies, and order.
#[test]
fn a_closed_output_compiles_as_an_ordinary_one() {
    let (parts, ..) = patch();
    let report = parts.controller.last_report();
    assert!(report.stereo_outputs.is_empty() && report.per_channel.is_empty());
    assert!(report.widths.values().all(|width| width.sides == 1));
    assert_eq!(OPENS.outputs[OPENS_OUT].channels, Channels::StereoWhen("open"));
}
