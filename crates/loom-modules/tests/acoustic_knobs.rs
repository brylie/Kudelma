//! The knobs of the acoustic modules, turned while something else moves them too.

use loom_core::{
    Controller, EngineConfig, EngineParts, ModuleDescriptor, ModuleId, OutputSafety, create_engine, input, output,
    param,
};
use loom_modules::{acoustic, io, register_all, test_modules};
use std::sync::Arc;

/// Samples from the start of the note to the turn, and from there to the end.
const BEFORE: usize = 12_000;
const AFTER: usize = 4800;

/// A source that stands still at `level`.
fn steady(controller: &mut Controller, level: f32) -> ModuleId {
    let source = controller.add_module(&test_modules::LINEAR).unwrap();
    controller
        .set(source, param!(test_modules::LINEAR, "level"), level)
        .unwrap();
    source
}

/// Plays `frames` samples and gives the left side.
fn render(parts: &mut EngineParts, frames: usize) -> Vec<f32> {
    let (mut left, mut right) = (vec![0.0; frames], vec![0.0; frames]);
    for (left, right) in left.chunks_mut(64).zip(right.chunks_mut(64)) {
        parts.engine.process(left, right);
    }
    left
}

/// The largest bend between three samples: a click is a sharp one.
fn bend(sound: &[f32]) -> f32 {
    sound
        .windows(3)
        .map(|x| (x[0] - 2.0 * x[1] + x[2]).abs())
        .fold(0.0, f32::max)
}

/// The largest bend after the knob at `index` goes from `from` to `to` in a held note
/// of `descriptor`, while the knob is modulated too.
fn turned(descriptor: &'static ModuleDescriptor, index: usize, from: f32, to: f32) -> f32 {
    let mut registry = loom_core::Registry::new();
    register_all(&mut registry).expect("built-ins");
    test_modules::register(&mut registry).expect("test modules");
    let config = EngineConfig {
        output_safety: OutputSafety::Off,
        ..EngineConfig::with_sample_rate(48_000.0)
    };
    let mut parts = create_engine(Arc::new(registry), config);
    let knob = descriptor.param_keys().nth(index).expect("a parameter");
    #[expect(clippy::disallowed_methods, reason = "the module is one of a list")]
    let (gate, out) = (descriptor.input_key("gate"), descriptor.output_key("out"));
    let controller = &mut parts.controller;
    let module = controller.add_module(descriptor).unwrap();
    controller.set(module, knob, from).unwrap();
    let (up, still) = (steady(controller, 1.0), steady(controller, 0.0));
    let level = output!(test_modules::LINEAR, "out");
    controller.connect_ports(up, level, module, gate).unwrap();
    controller.assign(still, level, module, knob, 0.1).unwrap();
    let audio = controller.add_module(&io::AUDIO_OUT).unwrap();
    controller
        .connect_ports(module, out, audio, input!(io::AUDIO_OUT, "in"))
        .unwrap();
    controller.commit().unwrap();
    let _ = render(&mut parts, BEFORE);
    parts.controller.set(module, knob, to).unwrap();
    bend(&render(&mut parts, AFTER))
}

/// A modulated knob that is turned as far as it goes makes no click, on each module
/// that has a tone to hear it in. The shaker and the snare's wires are noise.
#[test]
fn a_modulated_knob_makes_no_click() {
    let mut seen = 0;
    for descriptor in [
        &acoustic::BARS_AND_BELLS,
        &acoustic::PLUCKED_STRING,
        &acoustic::DRUM,
        &acoustic::BOWED_STRING,
        &acoustic::STRING_SECTION,
    ] {
        for (index, spec) in descriptor.params.iter().enumerate() {
            if spec.options.smooth_seconds == 0.0 {
                continue;
            }
            seen += 1;
            for (from, to) in [(spec.default, spec.min), (spec.default, spec.max)] {
                let still = turned(descriptor, index, from, from).max(turned(descriptor, index, to, to));
                let moved = turned(descriptor, index, from, to);
                assert!(
                    moved < 1.5 * still + 1e-3,
                    "{} {} to {to}: {moved}, not {still}",
                    descriptor.id,
                    spec.name
                );
            }
        }
    }
    assert!(seen > 15, "only {seen} knobs glide");
}
