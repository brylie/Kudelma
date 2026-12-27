//! What Pan and Width publish for the stereo field face (module-faces.md,
//! The stereo field face).

use kudelma_core::{
    EngineConfig, EngineParts, InputKey, ModuleDescriptor, ModuleId, OutputKey, Registry, create_engine, display_index,
    input, output, param, param_index,
};
use kudelma_modules::{io, math, mix, register_all};
use std::sync::Arc;

/// An engine with every module.
fn engine() -> EngineParts {
    let mut registry = Registry::new();
    register_all(&mut registry).unwrap();
    create_engine(Arc::new(registry), EngineConfig::with_sample_rate(48_000.0))
}

/// A Constant at `value`.
fn constant(parts: &mut EngineParts, value: f32) -> ModuleId {
    let c = &mut parts.controller;
    let id = c.add_module(&math::CONSTANT).unwrap();
    c.set(id, param!(math::CONSTANT, "value"), value).unwrap();
    id
}

/// The module under test, with its input and its output.
type Tested = (&'static ModuleDescriptor, InputKey, OutputKey);

/// Pan, and Width.
const PAN: Tested = (&mix::PAN, input!(mix::PAN, "in"), output!(mix::PAN, "out"));
const WIDTH: Tested = (&mix::WIDTH, input!(mix::WIDTH, "in"), output!(mix::WIDTH, "out"));

/// The module `tested` into Audio Out, fed by a Stereo Join of `sides`, or by
/// one Constant when they are the same.
fn fed((d, input, output): Tested, sides: [f32; 2]) -> (EngineParts, ModuleId) {
    let mut parts = engine();
    let left = constant(&mut parts, sides[0]);
    let right = constant(&mut parts, sides[1]);
    let value = output!(math::CONSTANT, "out");
    let c = &mut parts.controller;
    let module = c.add_module(d).unwrap();
    if sides[0] == sides[1] {
        c.connect_ports(left, value, module, input).unwrap();
    } else {
        let join = c.add_module(&mix::JOIN).unwrap();
        c.connect_ports(left, value, join, input!(mix::JOIN, "left")).unwrap();
        c.connect_ports(right, value, join, input!(mix::JOIN, "right")).unwrap();
        c.connect_ports(join, output!(mix::JOIN, "out"), module, input).unwrap();
    }
    let out = c.add_module(&io::AUDIO_OUT).unwrap();
    c.connect_ports(module, output, out, input!(io::AUDIO_OUT, "in"))
        .unwrap();
    (parts, module)
}

/// Commits and plays until the smoothing and the cable fades have settled and
/// any peak on the way has fallen.
fn settle(parts: &mut EngineParts) {
    parts.controller.commit().unwrap();
    let (mut left, mut right) = ([0.0; 512], [0.0; 512]);
    for _ in 0..200 {
        parts.engine.process(&mut left, &mut right);
    }
}

/// Pan publishes the place in use, with the jack added and clamped, and the
/// peak of each side of its output.
#[test]
fn pan_publishes_its_place_and_its_sides() {
    let (mut parts, pan) = fed(PAN, [0.5, 0.5]);
    let jack = constant(&mut parts, 0.3);
    let c = &mut parts.controller;
    c.set_param(pan, param_index!(mix::PAN, "pan"), 0.2).unwrap();
    c.connect_ports(jack, output!(math::CONSTANT, "out"), pan, input!(mix::PAN, "pan"))
        .unwrap();
    settle(&mut parts);
    let read = |parts: &EngineParts, index| parts.controller.display(pan, index).unwrap();
    let angle = (0.5 + 1.0) * std::f32::consts::FRAC_PI_4;
    assert!((read(&parts, display_index!(mix::PAN, "now")) - 0.5).abs() < 1e-5);
    assert!((read(&parts, display_index!(mix::PAN, "left")) - 0.5 * angle.cos()).abs() < 1e-3);
    assert!((read(&parts, display_index!(mix::PAN, "right")) - 0.5 * angle.sin()).abs() < 1e-3);
    parts
        .controller
        .set(jack, param!(math::CONSTANT, "value"), 1.0)
        .unwrap();
    settle(&mut parts);
    assert_eq!(read(&parts, display_index!(mix::PAN, "now")), 1.0, "clamped");
}

/// Width publishes the peaks of its output's two parts. The side of a mono
/// cable, and of a stereo sound closed to 0%, is exactly 0, while its mid
/// part is not.
#[test]
fn width_publishes_the_mid_and_the_side() {
    let parts_at = |sides: [f32; 2], width: f32| {
        let (mut parts, id) = fed(WIDTH, sides);
        let param = param_index!(mix::WIDTH, "width");
        parts.controller.set_param(id, param, width).unwrap();
        settle(&mut parts);
        let read = |index| parts.controller.display(id, index).unwrap();
        [
            read(display_index!(mix::WIDTH, "mid")),
            read(display_index!(mix::WIDTH, "side")),
        ]
    };
    let [mid, side] = parts_at([0.6, 0.2], 1.5);
    assert!((mid - 0.4).abs() < 1e-3 && (side - 0.3).abs() < 1e-3, "{mid} {side}");
    let [mid, side] = parts_at([0.5, 0.5], 1.5);
    assert!((mid - 0.5).abs() < 1e-3, "{mid}");
    assert_eq!(side, 0.0, "a mono cable");
    // The width glides from 100%, so the side falls below what counts.
    let [mid, side] = parts_at([0.6, 0.2], 0.0);
    assert!((mid - 0.4).abs() < 1e-3 && side < 1e-2, "{mid} {side}");
}
