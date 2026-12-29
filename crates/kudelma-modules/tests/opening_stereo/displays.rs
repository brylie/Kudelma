//! What the displays show of a cable that only a control makes stereo
//! (stereo.md, rules 22 and 32).

use crate::common::SAMPLE_RATE;
use kudelma_core::{
    EngineConfig, EngineParts, MeterReading, MidiControl, ModuleId, ProbeKind, create_engine, input, output, param,
    param_index,
};
use kudelma_modules::{display, osc::OSCILLATOR};

/// The block, of 64 frames, before which the edit is made.
const OPENS_AT: usize = 50;

/// What a meter, a scope, a spectrum, and an XY scope with a cable in `x`
/// alone read, each on its own module.
#[derive(Default)]
struct Shown {
    meter: Vec<MeterReading>,
    traces: [Vec<f32>; 3],
    pairs: Vec<[f32; 2]>,
}

/// An Oscillator with 7 copies into all four displays, with Stereo at 0.
/// `edit` runs in the middle.
fn watch(edit: impl FnOnce(&mut EngineParts, ModuleId)) -> Shown {
    let config = EngineConfig {
        scope_capacity: 16_384,
        ..EngineConfig::with_sample_rate(SAMPLE_RATE)
    };
    let mut parts = create_engine(kudelma_modules::registry(), config);
    let c = &mut parts.controller;
    let source = c.add_module(&OSCILLATOR).unwrap();
    c.set(source, param!(OSCILLATOR, "unison"), 7.0).unwrap();
    let mut probes = Vec::new();
    for (module, input, output) in [
        (
            &display::METER,
            input!(display::METER, "in"),
            output!(display::METER, "out"),
        ),
        (
            &display::SCOPE,
            input!(display::SCOPE, "in"),
            output!(display::SCOPE, "out"),
        ),
        (
            &display::SPECTRUM,
            input!(display::SPECTRUM, "in"),
            output!(display::SPECTRUM, "out"),
        ),
    ] {
        let id = c.add_module(module).unwrap();
        c.connect_ports(source, output!(OSCILLATOR, "out"), id, input).unwrap();
        let out = c.output(id, output).unwrap();
        probes.push(c.add_probe(out, ProbeKind::MeterAndScope).unwrap());
    }
    let xy = c.add_module(&display::XY).unwrap();
    c.connect_ports(source, output!(OSCILLATOR, "out"), xy, input!(display::XY, "x"))
        .unwrap();
    let (x, y) = (
        c.output(xy, output!(display::XY, "x")).unwrap(),
        c.output(xy, output!(display::XY, "y")).unwrap(),
    );
    let y_in = c.input(xy, input!(display::XY, "y")).unwrap();
    c.add_probe_pair(x, y, Some(y_in)).unwrap();
    c.commit().unwrap();

    let mut shown = Shown::default();
    let mut edit = Some(edit);
    for block in 0..150 {
        if block == OPENS_AT {
            edit.take().unwrap()(&mut parts, source);
        }
        parts.engine.process(&mut [0.0; 64], &mut [0.0; 64]);
        parts.controller.collect_garbage();
        shown
            .meter
            .extend(parts.telemetry.meters().filter(|reading| reading.probe == probes[0]));
        for chunk in parts.telemetry.scope() {
            let trace = probes.iter().position(|&probe| probe == chunk.probe).unwrap();
            shown.traces[trace].extend_from_slice(chunk.samples());
        }
        for chunk in parts.telemetry.pairs() {
            shown.pairs.extend(chunk.pairs());
        }
    }
    shown
}

/// Opens the Oscillator's output with a MIDI mapping, which leaves Stereo at 0.
fn open(parts: &mut EngineParts, source: ModuleId) {
    let c = &mut parts.controller;
    let control = MidiControl {
        channel: 0,
        controller: 20,
    };
    c.map_midi(control, source, param_index!(OSCILLATOR, "stereo")).unwrap();
    c.commit().unwrap();
    let from = c.output(source, output!(OSCILLATOR, "out")).unwrap();
    assert!(c.last_report().stereo_outputs.contains(&from));
}

/// The output opens with Stereo at 0. The scope, the spectrum, and the XY
/// scope draw what they drew, to the bit. The meter shows both sides (rule
/// 22), each at the level it had.
#[test]
fn the_displays_show_an_opened_cable_as_a_mono_one() {
    let (mono, opened) = (watch(|_, _| {}), watch(open));
    assert!(mono.pairs.iter().any(|&[x, _]| x.abs() > 0.1));
    assert!(mono.pairs.iter().all(|&[_, y]| y == 0.0));
    for (name, mono, opened) in [
        ("meter", &mono.traces[0], &opened.traces[0]),
        ("scope", &mono.traces[1], &opened.traces[1]),
        ("spectrum", &mono.traces[2], &opened.traces[2]),
    ] {
        assert!(!mono.is_empty() && mono == opened, "{name}");
    }
    assert_eq!(mono.meter.len(), opened.meter.len());
    for (mono, opened) in mono.meter.iter().zip(&opened.meter) {
        assert_eq!((mono.peak, mono.rms, mono.last), (opened.peak, opened.rms, opened.last));
        assert_eq!(mono.right, None);
        // The output opens before the 50th block. Until then there is no
        // right side to show.
        let is_open = opened.frame >= OPENS_AT as u64 * 64;
        assert_eq!(opened.right, is_open.then_some((mono.peak, mono.rms)));
    }
    let last = opened.meter.last().unwrap();
    assert!(last.right.is_some(), "no reading after it opened");
    assert_eq!(mono.pairs.len(), opened.pairs.len(), "XY scope");
    let differs = mono.pairs.iter().zip(&opened.pairs).position(|(a, b)| a != b);
    assert_eq!(differs, None, "XY scope");
}
