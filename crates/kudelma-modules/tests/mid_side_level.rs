//! Mute's meter, and the meters of a stereo sound's two parts: two outputs as one reading, and
//! the parts of one stereo output (telemetry.md, How it works, step 3;
//! module-faces.md, The mid and side meter).

use kudelma_core::{
    EngineConfig, EngineParts, KudelmaError, MeterReading, ModuleId, ProbeId, ProbeKind, ProbeTarget, Registry,
    create_engine, input, output, output_index, param,
};
use kudelma_modules::{io, math, mix, register_all, route};
use std::sync::Arc;

/// An engine with every module.
fn engine() -> EngineParts {
    let mut registry = Registry::new();
    register_all(&mut registry).unwrap();
    create_engine(Arc::new(registry), EngineConfig::with_sample_rate(48_000.0))
}

/// The outputs of Mid/Side Split, as the meter reads them.
const PARTS: [usize; 2] = [
    output_index!(mix::MID_SIDE_SPLIT, "mid"),
    output_index!(mix::MID_SIDE_SPLIT, "side"),
];

/// Two steady values joined as mid and side, split again, and heard. Returns
/// the Mid/Side Join and the Mid/Side Split.
fn patch(mid: f32, side: f32) -> (EngineParts, ModuleId, ModuleId) {
    let mut parts = engine();
    let c = &mut parts.controller;
    let join = c.add_module(&mix::MID_SIDE_JOIN).unwrap();
    let inputs = [
        (input!(mix::MID_SIDE_JOIN, "mid"), mid),
        (input!(mix::MID_SIDE_JOIN, "side"), side),
    ];
    for (input, value) in inputs {
        let source = c.add_module(&math::CONSTANT).unwrap();
        c.set(source, param!(math::CONSTANT, "value"), value).unwrap();
        c.connect_ports(source, output!(math::CONSTANT, "out"), join, input)
            .unwrap();
    }
    let split = c.add_module(&mix::MID_SIDE_SPLIT).unwrap();
    let out = c.add_module(&io::AUDIO_OUT).unwrap();
    c.connect_ports(
        join,
        output!(mix::MID_SIDE_JOIN, "out"),
        split,
        input!(mix::MID_SIDE_SPLIT, "in"),
    )
    .unwrap();
    c.connect_ports(
        join,
        output!(mix::MID_SIDE_JOIN, "out"),
        out,
        input!(io::AUDIO_OUT, "in"),
    )
    .unwrap();
    (parts, join, split)
}

/// The targets of both modules' meters.
fn targets(join: ModuleId, split: ModuleId) -> [ProbeTarget; 2] {
    let out = kudelma_core::OutputRef {
        module: join,
        port: output_index!(mix::MID_SIDE_JOIN, "out"),
    };
    [ProbeTarget::MidSide(out), ProbeTarget::Both(split, PARTS)]
}

/// The last reading of `probe` after a few blocks.
fn last(parts: &mut EngineParts, probe: ProbeId) -> MeterReading {
    let (mut left, mut right) = ([0.0; 512], [0.0; 512]);
    let mut reading = None;
    for _ in 0..20 {
        parts.engine.process(&mut left, &mut right);
        reading = parts.telemetry.meters().filter(|r| r.probe == probe).last().or(reading);
    }
    reading.expect("a reading")
}

/// Both meters read the parts that went in: mid as the left side of the
/// reading and side as the right. A mono sound reads exactly no side.
#[test]
fn both_meters_read_mid_and_side() {
    for (mid, side) in [(0.5, 0.125), (0.5, 0.0), (0.0, 0.25)] {
        for which in 0..2 {
            let (mut parts, join, split) = patch(mid, side);
            let c = &mut parts.controller;
            let probe = c.add_probe(targets(join, split)[which], ProbeKind::Meter).unwrap();
            c.commit().unwrap();
            let reading = last(&mut parts, probe);
            assert!((reading.peak - mid).abs() < 1e-6, "{which}: {reading:?}");
            assert!((reading.rms - mid).abs() < 1e-4, "{which}: {reading:?}");
            let (peak, rms) = reading.right.expect("a side part");
            assert!((peak - side).abs() < 1e-6, "{which}: {reading:?}");
            assert!((rms - side).abs() < 1e-4, "{which}: {reading:?}");
            if side == 0.0 {
                assert_eq!((peak, rms), (0.0, 0.0), "mono has no side part");
            }
        }
    }
}

/// The meters change no sample of the output, are refused as scopes, and go
/// with their module.
#[test]
fn the_part_meters_only_read() {
    let render = |probed: bool| {
        let (mut parts, join, split) = patch(0.3, 0.1);
        if probed {
            for target in targets(join, split) {
                parts.controller.add_probe(target, ProbeKind::Meter).unwrap();
            }
        }
        parts.controller.commit().unwrap();
        let (mut left, mut right) = (vec![0.0; 4_096], vec![0.0; 4_096]);
        parts.engine.process(&mut left, &mut right);
        (left, right)
    };
    assert_eq!(render(true), render(false), "bit for bit the same");

    let (mut parts, join, split) = patch(0.3, 0.1);
    let c = &mut parts.controller;
    for target in targets(join, split) {
        let refused = c.add_probe(target, ProbeKind::MeterAndScope);
        assert!(
            matches!(refused, Err(KudelmaError::PartsAreMeterOnly(_))),
            "{refused:?}"
        );
        let probe = c.add_probe(target, ProbeKind::Meter).unwrap();
        c.remove_module(target.module().unwrap()).unwrap();
        assert_eq!(c.probe(probe), None, "removed with its module");
    }
    let missing = c.add_probe(ProbeTarget::Both(split, [0, 9]), ProbeKind::Meter);
    assert!(missing.is_err(), "no such output");
}

/// Mute's meter reads its output, so it falls to nothing once the module is
/// muted (module-faces.md, Mute's meter).
#[test]
fn a_muted_sound_reads_nothing() {
    for (mute, expected) in [(0.0, 0.5), (1.0, 0.0)] {
        let mut parts = engine();
        let c = &mut parts.controller;
        let source = c.add_module(&math::CONSTANT).unwrap();
        c.set(source, param!(math::CONSTANT, "value"), 0.5).unwrap();
        let module = c.add_module(&route::MUTE).unwrap();
        c.set(module, param!(route::MUTE, "mute"), mute).unwrap();
        c.connect_ports(
            source,
            output!(math::CONSTANT, "out"),
            module,
            input!(route::MUTE, "in"),
        )
        .unwrap();
        let out = kudelma_core::OutputRef {
            module,
            port: output_index!(route::MUTE, "out"),
        };
        let probe = c.add_probe(ProbeTarget::from(out), ProbeKind::Meter).unwrap();
        c.commit().unwrap();
        let reading = last(&mut parts, probe);
        assert!((reading.peak - expected).abs() < 1e-6, "{mute}: {reading:?}");
    }
}
