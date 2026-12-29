//! The oscillators' benchmarks: the Additive, and the Oscillator with its
//! unison. The groups are described at the top of `engine.rs`, which runs
//! them.

use super::*;

/// How the Additive plays in [`additive_alone`]: at its default settings and
/// drawing apart from these.
#[derive(Clone, Copy)]
struct AdditiveCase {
    /// How many partials play.
    partials: f32,
    /// How many voices, from a MIDI Note's pitch when more than one.
    voices: u8,
    /// A Phase Generator at its default rate on `sync`, so hard sync plays.
    synced: bool,
    /// An LFO on Slope, so the levels never rest.
    moving: bool,
    /// Drift.
    drift: f32,
}

/// One Additive that plays as `case` says, to the audio output.
fn additive_alone(case: AdditiveCase) -> EngineParts {
    let mut parts = create_engine(kudelma_modules::registry(), EngineConfig::default());
    let c = &mut parts.controller;
    let additive = c.add_module(&osc::ADDITIVE).unwrap();
    c.set(additive, param!(osc::ADDITIVE, "partials"), case.partials)
        .unwrap();
    c.set(additive, param!(osc::ADDITIVE, "drift"), case.drift).unwrap();
    if case.voices > 1 {
        let note = c.add_module(&midi::NOTE_IN).unwrap();
        c.set(note, param!(midi::NOTE_IN, "voices"), f32::from(case.voices))
            .unwrap();
        let (from, to) = (output!(midi::NOTE_IN, "pitch"), input!(osc::ADDITIVE, "pitch"));
        c.connect_ports(note, from, additive, to).unwrap();
    }
    if case.synced {
        let master = c.add_module(&phase::PHASE).unwrap();
        c.set(master, param!(phase::PHASE, "octave"), -1.0).unwrap();
        let (from, to) = (output!(phase::PHASE, "phase"), input!(osc::ADDITIVE, "sync"));
        c.connect_ports(master, from, additive, to).unwrap();
    }
    if case.moving {
        let lfo = c.add_module(&lfo::LFO).unwrap();
        let (from, to) = (output!(lfo::LFO, "out"), param!(osc::ADDITIVE, "slope"));
        c.assign(lfo, from, additive, to, 0.25).unwrap();
    }
    let out = c.add_module(&io::AUDIO_OUT).unwrap();
    let (from, to) = (output!(osc::ADDITIVE, "out"), input!(io::AUDIO_OUT, "in"));
    c.connect_ports(additive, from, out, to).unwrap();
    c.commit().unwrap();
    let tone = c.output(additive, output!(osc::ADDITIVE, "out")).unwrap();
    let report = c.last_report();
    assert_eq!(
        report.width(tone).voices,
        usize::from(case.voices),
        "the voices that play"
    );
    parts
}

/// Benchmarks the Additive at 16 partials and at its default, 64: as a
/// new one plays, synced, with Slope moving, and with no Drift, and with eight
/// voices, so its cost stays near what sound-sources.md
/// states.
pub(super) fn additive(c: &mut Criterion) {
    let mut left = vec![0.0f32; BLOCK];
    let mut right = vec![0.0f32; BLOCK];
    let mut group = c.benchmark_group("additive");
    group.throughput(Throughput::Elements(BLOCK as u64));
    let free = AdditiveCase {
        partials: 64.0,
        voices: 1,
        synced: false,
        moving: false,
        drift: 0.3,
    };
    let few = AdditiveCase { partials: 16.0, ..free };
    let moving = AdditiveCase { moving: true, ..free };
    for (label, case) in [
        ("16 partials, free", few),
        ("64 partials, free", free),
        ("16 partials, synced", AdditiveCase { synced: true, ..few }),
        ("64 partials, synced", AdditiveCase { synced: true, ..free }),
        ("64 partials, slope moving", moving),
        ("64 partials, no drift", AdditiveCase { drift: 0.0, ..free }),
        ("eight voices of 64 partials, free", AdditiveCase { voices: 8, ..free }),
        (
            "eight voices of 64 partials, slope moving",
            AdditiveCase { voices: 8, ..moving },
        ),
    ] {
        let mut parts = additive_alone(case);
        group.bench_function(label, |b| {
            b.iter(|| {
                parts.engine.process(&mut left, &mut right);
                black_box(&left);
            })
        });
    }
    group.finish();
}

/// Eight notes of one Oscillator, each with `copies` copies of `shape`, to the
/// audio output.
fn unison_alone(shape: f32, copies: f32) -> (EngineParts, ModuleId) {
    let mut parts = create_engine(kudelma_modules::registry(), EngineConfig::default());
    let c = &mut parts.controller;
    let note = c.add_module(&midi::NOTE_IN).unwrap();
    c.set(note, param!(midi::NOTE_IN, "voices"), 8.0).unwrap();
    let oscillator = c.add_module(&osc::OSCILLATOR).unwrap();
    c.set(oscillator, param!(osc::OSCILLATOR, "shape"), shape).unwrap();
    c.set(oscillator, param!(osc::OSCILLATOR, "unison"), copies).unwrap();
    let (from, to) = (output!(midi::NOTE_IN, "pitch"), input!(osc::OSCILLATOR, "pitch"));
    c.connect_ports(note, from, oscillator, to).unwrap();
    let out = c.add_module(&io::AUDIO_OUT).unwrap();
    let (from, to) = (output!(osc::OSCILLATOR, "out"), input!(io::AUDIO_OUT, "in"));
    c.connect_ports(oscillator, from, out, to).unwrap();
    c.commit().unwrap();
    (parts, oscillator)
}

/// Eight notes of 7 copies on Saw, with the output mono, opened by a MIDI
/// mapping with Stereo at 0, or with Stereo at 1.
fn unison_stereo(opened: bool, stereo: f32) -> EngineParts {
    let (mut parts, oscillator) = unison_alone(2.0, 7.0);
    let c = &mut parts.controller;
    let knob = param!(osc::OSCILLATOR, "stereo");
    if opened {
        let control = MidiControl {
            channel: 0,
            controller: 20,
        };
        c.map_midi(control, oscillator, knob.index()).unwrap();
    }
    c.set(oscillator, knob, stereo).unwrap();
    c.commit().unwrap();
    assert_eq!(c.last_report().stereo_outputs.is_empty(), !opened);
    parts
}

/// Benchmarks eight notes of the Oscillator with 1 copy, with 3.4, and with
/// 8, on Sine and on Saw, and with 7 copies in stereo: what Unison and Stereo
/// cost (oscillators.md, Unison).
pub(super) fn unison(c: &mut Criterion) {
    let mut left = vec![0.0f32; BLOCK];
    let mut right = vec![0.0f32; BLOCK];
    let mut group = c.benchmark_group("unison");
    group.throughput(Throughput::Elements(BLOCK as u64));
    for (name, shape) in [("sine", 0.0), ("saw", 2.0)] {
        for copies in [1.0, 3.4, 8.0] {
            let (mut parts, _) = unison_alone(shape, copies);
            group.bench_function(BenchmarkId::new(name, copies), |b| {
                b.iter(|| {
                    parts.engine.process(&mut left, &mut right);
                    black_box(&left);
                })
            });
        }
    }
    for (name, opened, stereo) in [("mono", false, 0.0), ("opened", true, 0.0), ("stereo", true, 1.0)] {
        let mut parts = unison_stereo(opened, stereo);
        group.bench_function(BenchmarkId::new(name, 7), |b| {
            b.iter(|| {
                parts.engine.process(&mut left, &mut right);
                black_box(&left);
            })
        });
    }
    group.finish();
}
