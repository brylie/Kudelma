//! An output that a control makes stereo (ADR-0114), as the engine sees it.
//! Spec: `docs/design/stereo.md`, An output that opens.

use crate::common::scenes::SCENE;
use crate::stereo_modules::{ADD, OPENS, OUT};
use kudelma_core::{
    Channels, EngineConfig, EngineParts, ModuleId, OutputRef, Registry, SceneControl, SceneList, create_engine, input,
    output,
};
use std::sync::Arc;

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
        port: 0,
    };
    assert!(!c.last_report().stereo_outputs.contains(&from));
    let list = SceneList {
        controls: vec![SceneControl {
            target: source,
            param: 0,
            values: vec![0.0.into()],
        }],
        ..SceneList::default()
    };
    c.set_scenes(scene, list).unwrap();
    c.commit().unwrap();
    assert!(c.last_report().stereo_outputs.contains(&from));
    assert!(c.last_report().runs_per_channel(add));
    let revision = c.revision();
    c.set_param(source, 0, 0.5).unwrap();
    assert_eq!(c.revision(), revision, "a turn of a ready knob compiles nothing");
    c.set_param(source, 0, 0.0).unwrap();
    c.set_scenes(scene, SceneList::default()).unwrap();
    c.commit().unwrap();
    assert!(c.last_report().stereo_outputs.contains(&from));
}

/// With the control at its lowest, the report is that of the same patch with
/// an ordinary output: the same widths, copies, and order.
#[test]
fn a_closed_output_compiles_as_an_ordinary_one() {
    let (parts, ..) = patch();
    let report = parts.controller.last_report();
    assert!(report.stereo_outputs.is_empty() && report.per_channel.is_empty());
    assert!(report.widths.values().all(|width| width.sides == 1));
    assert_eq!(OPENS.outputs[0].channels, Channels::StereoWhen("open"));
}
