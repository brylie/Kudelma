//! Modules that never allocate on the audio thread, each in its busiest use.

use super::*;

/// `process` never allocates for any built-in DSP module, including modules
/// that no example patch uses (CONTRIBUTING.md, Rules for audio code).
///
/// Each module runs alone in its own engine, so a failure points at one
/// module. A fast LFO feeds every input, so gates cross their threshold and
/// audio inputs carry a tone. Every output has a probe, so the module is
/// scheduled (FR-GRAPH-09). Between buffers every parameter moves across its
/// range, so smoothing and the paths that react to a new value run too.
///
/// An allocation aborts the whole test binary, so no test result names the
/// module. Run with `LOOM_TRACE_NO_ALLOC=1` to print each module's ID before
/// it runs: the last ID printed is the one that allocated.
#[test]
fn every_module_never_allocates() {
    let trace = std::env::var_os("LOOM_TRACE_NO_ALLOC").is_some();
    // The Buffer Reader is added by its ID while it is a test module, with
    // the shared test audio in its slot (buffer-reader.md, rule 22).
    let reader = &loom_modules::sample::READER;
    let modules = loom_modules::ALL
        .iter()
        .copied()
        .chain(std::iter::once(reader))
        .filter(|descriptor| descriptor.role.factory().is_some());
    for descriptor in modules {
        // Not `eprintln!`: the test harness captures that, and an abort
        // throws captured output away.
        if trace {
            let _ = writeln!(std::io::stderr(), "every_module_never_allocates: {}", descriptor.id);
        }

        let mut parts = create_engine(registry_with_reader(), EngineConfig::with_sample_rate(SAMPLE_RATE));
        let controller = &mut parts.controller;
        // A patch has exactly one Transport, and the engine starts with it.
        let module = match controller.transport_module() {
            Some(transport) if descriptor.id == "loom.clock.transport" => transport,
            _ => controller.add_module(descriptor.id).unwrap(),
        };
        // The shared test audio in each audio slot; other slots keep their
        // defaults.
        for (index, data) in slot_data(descriptor).into_iter().enumerate() {
            if matches!(data, loom_core::SlotData::Buffer(_)) {
                controller.set_data(module, index, data).unwrap();
            }
        }
        let lfo = controller.add_module("loom.mod.lfo").unwrap();
        controller.set_param_named(lfo, "rate", 30.0).unwrap();
        let wave = controller.output_ref(lfo, "out").unwrap();
        for port in 0..descriptor.inputs.len() {
            controller.connect(wave, InputRef { module, port }).unwrap();
        }
        for port in 0..descriptor.outputs.len() {
            controller
                .add_probe(OutputRef { module, port }, ProbeKind::MeterAndScope)
                .unwrap();
        }
        controller.commit().unwrap();

        let mut left = vec![0.0; 1024];
        let mut right = vec![0.0; 1024];
        for i in 0..60usize {
            // Control thread: allocation allowed here.
            for (index, param) in descriptor.params.iter().enumerate() {
                let step = ((i + 3 * index) % 10) as f32 / 9.0;
                parts
                    .controller
                    .set_param(module, index, param.min + (param.max - param.min) * step)
                    .unwrap();
            }
            parts.controller.commit().unwrap();
            parts.telemetry.meters().for_each(drop);
            parts.telemetry.scope().for_each(drop);
            let frames = [1, 32, 128, 129, 1024][i % 5];

            // Audio thread: no allocation allowed.
            assert_no_alloc(|| {
                parts.engine.process(&mut left[..frames], &mut right[..frames]);
            });
        }
    }
}

/// The worst burst for a Gate Shaper: far more edges than it has room for, with
/// a falling delay, so for the first ~0.36 s each gate goes to the front of a
/// full queue and the last one is dropped; after that the delay falls more
/// slowly than time passes, and the gates go to the back. In From input mode,
/// each fall of the input gives a waiting gate its length.
#[test]
fn a_gate_shaper_burst_never_allocates() {
    let mut parts = create_engine(loom_modules::registry(), EngineConfig::with_sample_rate(SAMPLE_RATE));
    let c = &mut parts.controller;
    let pitch = c.add_module("loom.phase.generator").unwrap();
    c.set_param_named(pitch, "octave", 5.5).unwrap();
    let edges = c.add_module("loom.osc.sine").unwrap();
    c.connect_named(pitch, "phase", edges, "phase").unwrap();
    let lfo = c.add_module("loom.mod.lfo").unwrap();
    c.set_param_named(lfo, "shape", 3.0).unwrap();
    let shaper = c.add_module("loom.gate.shaper").unwrap();
    c.connect_named(edges, "out", shaper, "gate").unwrap();
    c.set_param_named(shaper, "length_mode", 2.0).unwrap();
    c.set_param_named(shaper, "delay", 2.0).unwrap();
    c.add_assignment_named(lfo, "out", shaper, "delay", 0.5).unwrap();
    let gate = c.output_ref(shaper, "gate").unwrap();
    c.add_probe(gate, ProbeKind::Meter).unwrap();
    c.commit().unwrap();
    let (mut left, mut right) = ([0.0; 512], [0.0; 512]);
    let (mut kept, mut dropped) = (0, 0);
    // The delay is on the time mapping, with the knob at 2 s, the top of its
    // travel. The ramp starts at 0, so the delay falls from 2 s to about
    // 45 ms in the first half second, and a gate that rises later starts
    // earlier, until about 0.36 s. Only 512 gates fit, the ones that start
    // first, and all of them start before 0.65 s. The ones before them,
    // which would start after that, are dropped. The test catches a queue
    // of 8192, whose gates play there; a queue of 2048 still drops them all
    // before 0.65 s, so it would pass. Then the delay jumps to 2 s and stays
    // there, so no later gate starts before 1 s.
    for block in 0..(2.0 * SAMPLE_RATE) as usize / 512 {
        assert_no_alloc(|| parts.engine.process(&mut left, &mut right));
        let high = parts.telemetry.meters().any(|reading| reading.peak > 0.0);
        let seconds = (block * 512) as f32 / SAMPLE_RATE;
        if (0.5..0.6).contains(&seconds) {
            kept += usize::from(high);
        } else if (0.65..0.95).contains(&seconds) {
            dropped += usize::from(high);
        }
    }
    assert!(kept > 0, "no gate played");
    assert_eq!(dropped, 0, "the queue was never full");
}

/// Checks that `loom.fx.delay-line` and `loom.filter.all-pass` never allocate on the
/// audio thread while their `time` and `gain` parameters and `time` input
/// cables change during playback.
#[test]
fn delay_and_allpass_never_allocate_while_sweeping_parameters_and_inputs() {
    let mut parts = load("sine.ron");
    let c = &mut parts.controller;
    let voice = c
        .graph()
        .nodes()
        .find(|(_, node)| node.descriptor.id == "loom.level.amplifier")
        .map(|(id, _)| id)
        .expect("sine.ron has a VCA");
    let out = c
        .graph()
        .nodes()
        .find(|(_, node)| node.descriptor.id == "loom.io.audio-out")
        .map(|(id, _)| id)
        .expect("sine.ron has an audio-out");
    let lfo_phase = c.add_module("loom.phase.generator").unwrap();
    let lfo = c.add_module("loom.osc.sine").unwrap();
    let lfo_scale = c.add_module("loom.level.factor-offset").unwrap();
    let delay = c.add_module("loom.fx.delay-line").unwrap();
    let allpass = c.add_module("loom.filter.all-pass").unwrap();
    c.set_param_named(lfo_scale, "factor", 0.005).unwrap();
    c.connect_named(lfo_phase, "phase", lfo, "phase").unwrap();
    c.connect_named(lfo, "out", lfo_scale, "in").unwrap();
    // Feed the sine voice through the delay line and all-pass in series, with
    // audio-rate time modulation on both.
    c.connect_named(voice, "out", delay, "in").unwrap();
    c.connect_named(lfo_scale, "out", delay, "time").unwrap();
    c.connect_named(delay, "out", allpass, "in").unwrap();
    c.connect_named(lfo_scale, "out", allpass, "time").unwrap();
    c.connect_named(allpass, "out", out, "in").unwrap();
    c.commit().unwrap();

    let mut left = vec![0.0; 1024];
    let mut right = vec![0.0; 1024];
    parts.midi.send(MidiEvent::note_on(0, 0, 60, 100));
    for i in 0..200usize {
        // Control thread: sweep delay time across the full 0.1 ms .. 2.0 s range
        // and all-pass feedback across -0.95 .. 0.95.
        let delay_time = 0.0001 + (i as f32 / 199.0) * 1.9999;
        let ap_time = 0.0001 + ((199 - i) as f32 / 199.0) * 0.1999;
        let ap_feedback = -0.95 + (i as f32 / 199.0) * 1.9;
        parts.controller.set_param_named(delay, "time", delay_time).unwrap();
        parts.controller.set_param_named(allpass, "time", ap_time).unwrap();
        parts
            .controller
            .set_param_named(allpass, "feedback", ap_feedback)
            .unwrap();
        parts.controller.commit().unwrap();

        let frames = [1, 32, 77, 128, 1024][i % 5];
        assert_no_alloc(|| {
            parts.engine.process(&mut left[..frames], &mut right[..frames]);
        });
    }
}

/// The stereo Delay never allocates while its mode, time, time mode, note,
/// and every knob change, and while the tempo moves a time in Notes
/// (delay-effect.md, acceptance). The shared sweep above never moves the
/// tempo.
#[test]
fn the_delay_never_allocates_while_the_tempo_moves() {
    let mut parts = load("sine.ron");
    let c = &mut parts.controller;
    let voice = c
        .graph()
        .nodes()
        .find(|(_, node)| node.descriptor.id == "loom.level.amplifier")
        .map(|(id, _)| id)
        .expect("sine.ron has a VCA");
    let out = c
        .graph()
        .nodes()
        .find(|(_, node)| node.descriptor.id == "loom.io.audio-out")
        .map(|(id, _)| id)
        .expect("sine.ron has an audio-out");
    let delay = c.add_module("loom.fx.delay").unwrap();
    c.connect_named(voice, "out", delay, "in").unwrap();
    c.connect_named(delay, "out", out, "in").unwrap();
    c.set_param_named(delay, "feedback", 0.9).unwrap();
    c.commit().unwrap();

    let mut left = vec![0.0; 1024];
    let mut right = vec![0.0; 1024];
    parts.midi.send(MidiEvent::note_on(0, 0, 60, 100));
    for i in 0..180usize {
        // Control thread: allocation allowed here.
        let c = &mut parts.controller;
        // Every mode, by its number, so a new mode is cycled too.
        c.set_param_named(delay, "mode", (i / 30) as f32).unwrap();
        c.set_param_named(delay, "time_mode", (i / 30 % 2) as f32).unwrap();
        c.set_param_named(delay, "note", (i % 17) as f32).unwrap();
        c.set_param_named(delay, "change", (i / 15 % 2) as f32).unwrap();
        c.set_param_named(delay, "interval", (i / 7 % 3) as f32).unwrap();
        c.set_param_named(delay, "taps", 1.0 + (i % 4) as f32).unwrap();
        c.set_param_named(delay, "time", 0.001 + (i % 9) as f32 * 0.9).unwrap();
        c.set_param_named(delay, "tone", (i % 5) as f32 * 0.5 - 1.0).unwrap();
        c.set_param_named(delay, "wobble", (i % 3) as f32 * 0.5).unwrap();
        c.set_param_named(delay, "diffusion", (i % 4) as f32 * 0.33).unwrap();
        c.set_param_named(delay, "spread", (i % 6) as f32 * 0.2).unwrap();
        c.set_param_named(delay, "mix", (i % 7) as f32 / 6.0).unwrap();
        c.set_tempo(20.0 + (i % 11) as f64 * 25.0).unwrap();
        c.commit().unwrap();

        let frames = [1, 32, 77, 128, 1024][i % 5];
        assert_no_alloc(|| {
            parts.engine.process(&mut left[..frames], &mut right[..frames]);
        });
    }
}

/// The Reverb never allocates while its mode, size, and every knob change,
/// and an LFO moves the mode within blocks, so the lengths glide, the early
/// taps, Cloud's all-passes in the lines, Shimmer's path and its intervals,
/// and the network and Spring crossfade, and the absorption is worked out
/// again, at many block sizes (reverb.md, rule 22).
#[test]
fn the_reverb_never_allocates_while_its_knobs_move() {
    let mut parts = load("sine.ron");
    let c = &mut parts.controller;
    let voice = c
        .graph()
        .nodes()
        .find(|(_, node)| node.descriptor.id == "loom.level.amplifier")
        .map(|(id, _)| id)
        .expect("sine.ron has a VCA");
    let out = c
        .graph()
        .nodes()
        .find(|(_, node)| node.descriptor.id == "loom.io.audio-out")
        .map(|(id, _)| id)
        .expect("sine.ron has an audio-out");
    let reverb = c.add_module("loom.fx.reverb").unwrap();
    c.connect_named(voice, "out", reverb, "in").unwrap();
    c.connect_named(reverb, "out", out, "in").unwrap();
    // An LFO on the mode as well, so the mode also moves inside a block.
    let lfo = c.add_module("loom.mod.lfo").unwrap();
    c.set_param_named(lfo, "rate", 7.0).unwrap();
    c.add_assignment_named(lfo, "out", reverb, "mode", 1.0).unwrap();
    c.commit().unwrap();

    let mut left = vec![0.0; 1024];
    let mut right = vec![0.0; 1024];
    parts.midi.send(MidiEvent::note_on(0, 0, 60, 100));
    for i in 0..180usize {
        // Control thread: allocation allowed here.
        let c = &mut parts.controller;
        // Every mode, by its number, changing every few blocks.
        c.set_param_named(reverb, "mode", (i / 5 % 6) as f32).unwrap();
        c.set_param_named(reverb, "interval", (i / 3 % 3) as f32).unwrap();
        c.set_param_named(reverb, "shimmer", (i % 4) as f32 * 0.33).unwrap();
        c.set_param_named(reverb, "size", (i % 11) as f32 * 0.1).unwrap();
        c.set_param_named(reverb, "decay", 0.1 + (i % 7) as f32 * 9.0).unwrap();
        c.set_param_named(reverb, "pre_delay", (i % 6) as f32 * 0.05).unwrap();
        c.set_param_named(reverb, "diffusion", (i % 4) as f32 * 0.33).unwrap();
        c.set_param_named(reverb, "damping", (i % 5) as f32 * 0.25).unwrap();
        c.set_param_named(reverb, "modulation", (i % 3) as f32 * 0.5).unwrap();
        c.set_param_named(reverb, "mix", (i % 7) as f32 / 6.0).unwrap();
        // Output is a factor: -12 dB to +12 dB in 6 dB steps.
        let output = 10f32.powf(((i % 5) as f32 * 6.0 - 12.0) / 20.0);
        c.set_param_named(reverb, "output", output).unwrap();
        c.commit().unwrap();

        let frames = [1, 32, 77, 128, 1024][i % 5];
        assert_no_alloc(|| {
            parts.engine.process(&mut left[..frames], &mut right[..frames]);
        });
    }
}

/// Voice assigner at 8 voices and `unison` 2, fed by an 8-voice Note input,
/// with more notes than voices so stealing runs, and a count edit from 8 to
/// 4, never allocates on the audio thread. The shared suite runs it only at
/// its default of one voice.
#[test]
fn voice_assigner_never_allocates_at_eight_voices() {
    let mut parts = create_engine(loom_modules::registry(), EngineConfig::default());
    let c = &mut parts.controller;
    let note = c.add_module("loom.io.midi-note").unwrap();
    c.set_param_named(note, "voices", 8.0).unwrap();
    c.set_param_named(note, "mode", 0.0).unwrap();
    let assign = c.add_module("loom.voice.assign").unwrap();
    c.set_param_named(assign, "voices", 8.0).unwrap();
    c.set_param_named(assign, "mode", 0.0).unwrap();
    c.set_param_named(assign, "unison", 2.0).unwrap();
    let saw = c.add_module("loom.osc.saw").unwrap();
    let merge = c.add_module("loom.voice.merge").unwrap();
    let out = c.add_module("loom.io.audio-out").unwrap();
    for port in ["pitch", "gate", "velocity", "pressure", "timbre"] {
        c.connect_named(note, port, assign, port).unwrap();
    }
    c.connect_named(assign, "pitch", saw, "pitch").unwrap();
    c.connect_named(saw, "out", merge, "in").unwrap();
    c.connect_named(assign, "gate", merge, "gate").unwrap();
    c.connect_named(merge, "out", out, "in").unwrap();
    c.commit().unwrap();
    let mut left = vec![0.0; 512];
    let mut right = vec![0.0; 512];
    for i in 0..40usize {
        if i == 20 {
            parts.controller.set_param_named(assign, "voices", 4.0).unwrap();
            parts.controller.commit().unwrap();
        }
        let key = 48 + (i % 12) as u8;
        parts.midi.send(MidiEvent::note_on(0, 0, key, 100));
        if i % 3 == 0 {
            parts.midi.send(MidiEvent::note_off(7, 0, key.wrapping_sub(5)));
        }
        let frames = [1, 77, 128, 512][i % 4];
        assert_no_alloc(|| parts.engine.process(&mut left[..frames], &mut right[..frames]));
    }
}

/// Divide counting its guard events and its clips never allocates: one
/// Divide's B sits at 0, so its guard holds, and another divides a value
/// held at the largest `f32` by 0.5, so its result clips (module-faces.md,
/// How the counts are kept).
#[test]
fn divide_counting_never_allocates() {
    let mut parts = create_engine(loom_modules::registry(), EngineConfig::with_sample_rate(SAMPLE_RATE));
    let c = &mut parts.controller;
    // x = 10 * (x + 1) each sample: held at the largest f32 within a block.
    let shift = c.add_module("loom.level.factor-offset").unwrap();
    let scale = c.add_module("loom.level.factor-offset").unwrap();
    c.set_param_named(shift, "offset", 1.0).unwrap();
    c.set_range(scale, 0, loom_core::ParamRange::new(-10.0, 10.0)).unwrap();
    c.set_param_named(scale, "factor", 10.0).unwrap();
    c.connect_named(shift, "out", scale, "in").unwrap();
    c.connect_named(scale, "out", shift, "in").unwrap();
    let half = c.add_module("loom.math.constant").unwrap();
    c.set_param_named(half, "value", 0.5).unwrap();
    let zero = c.add_module("loom.math.constant").unwrap();
    let clipping = c.add_module("loom.math.divide").unwrap();
    c.connect_named(scale, "out", clipping, "a").unwrap();
    c.connect_named(half, "out", clipping, "b").unwrap();
    let guarding = c.add_module("loom.math.divide").unwrap();
    c.connect_named(half, "out", guarding, "a").unwrap();
    c.connect_named(zero, "out", guarding, "b").unwrap();
    for module in [clipping, guarding] {
        c.add_probe(OutputRef { module, port: 0 }, ProbeKind::Meter).unwrap();
    }
    c.commit().unwrap();
    let mut left = vec![0.0; 256];
    let mut right = vec![0.0; 256];
    for i in 0..40usize {
        parts.telemetry.meters().for_each(drop);
        let frames = [1, 77, 256][i % 3];
        assert_no_alloc(|| parts.engine.process(&mut left[..frames], &mut right[..frames]));
    }
    let reader = parts.controller.display_reader();
    let count = |module, index| {
        let source = parts.controller.display_source(module, index).unwrap();
        reader.read(source)
    };
    assert_eq!(count(guarding, 0), 1.0, "one guard event");
    assert_eq!(count(clipping, 1), 1.0, "one clip");
}

/// Swapping data in, dropping the last control-side handle to it, and removing
/// the module never free on the audio thread: the engine's copy of the old
/// audio is the last one, and it goes back to the control thread.
#[test]
fn module_data_never_allocates() {
    use loom_core::{Buffer, SlotData};
    let mut registry = loom_core::Registry::new();
    loom_modules::register_all(&mut registry).unwrap();
    loom_modules::test_modules::register(&mut registry).unwrap();
    let mut parts = create_engine(std::sync::Arc::new(registry), EngineConfig::default());
    let c = &mut parts.controller;
    let reader = c.add_module("test.data").unwrap();
    let voices = c.add_module("test.voices").unwrap();
    let out = c.add_module("loom.io.audio-out").unwrap();
    c.set_param_named(voices, "voices", 8.0).unwrap();
    c.connect_named(voices, "out", reader, "position").unwrap();
    c.connect_named(reader, "out", out, "in").unwrap();
    c.commit().unwrap();
    let mut left = [0.0; 512];
    let mut right = [0.0; 512];
    let mut run = |parts: &mut loom_core::EngineParts| {
        assert_no_alloc(|| parts.engine.process(&mut left, &mut right));
    };
    run(&mut parts);
    for _ in 0..4 {
        // The graph holds the only handle outside the engine, and drops it
        // at the next change.
        for (index, channels) in [(0, 2), (2, 1)] {
            let audio = Buffer::new(vec![vec![0.5; 100]; channels], 48_000.0);
            let data = SlotData::Buffer(std::sync::Arc::new(audio));
            parts.controller.set_data(reader, index, data).unwrap();
        }
        run(&mut parts);
    }
    parts.controller.set_data(reader, 0, SlotData::Empty).unwrap();
    run(&mut parts);
    parts.controller.remove_module(reader).unwrap();
    parts.controller.commit().unwrap();
    run(&mut parts);
    run(&mut parts);
    parts.controller.collect_garbage();
}

/// Reading a wavetable, swapping in new tables and their levels, and removing
/// the module never allocate or free on the audio thread: each old table goes
/// back to the control thread with its levels.
#[test]
fn wavetable_levels_never_allocate() {
    use loom_core::{Buffer, SlotData};
    let mut registry = loom_core::Registry::new();
    loom_modules::register_all(&mut registry).unwrap();
    loom_modules::test_modules::register(&mut registry).unwrap();
    let mut parts = create_engine(std::sync::Arc::new(registry), EngineConfig::default());
    let c = &mut parts.controller;
    let reader = c.add_module("test.data").unwrap();
    let voices = c.add_module("test.voices").unwrap();
    let out = c.add_module("loom.io.audio-out").unwrap();
    c.set_param_named(voices, "voices", 8.0).unwrap();
    c.connect_named(voices, "out", reader, "position").unwrap();
    c.connect_named(reader, "table", out, "in").unwrap();
    c.commit().unwrap();
    c.build_levels_now().unwrap();
    let slot = loom_modules::test_modules::DATA.data_index("wavetable").unwrap();
    let mut left = [0.0; 512];
    let mut right = [0.0; 512];
    let mut run = |parts: &mut loom_core::EngineParts| {
        assert_no_alloc(|| parts.engine.process(&mut left, &mut right));
    };
    run(&mut parts);
    for frames in [1, 3, 2] {
        let audio = Buffer::new(vec![vec![0.5; frames * 2_048]], 48_000.0);
        let data = SlotData::Buffer(std::sync::Arc::new(audio));
        parts.controller.set_data(reader, slot, data).unwrap();
        run(&mut parts);
        parts.controller.build_levels_now().unwrap();
        run(&mut parts);
    }
    parts.controller.remove_module(reader).unwrap();
    parts.controller.commit().unwrap();
    run(&mut parts);
    run(&mut parts);
    parts.controller.collect_garbage();
}

/// As [`module_data_never_allocates`], for curves and patterns, with a chord
/// whose name this build does not know.
#[test]
fn curves_and_patterns_never_allocate() {
    use loom_core::{Chord, ChordRoot, ChordShape, Curve, CurvePoint, Lane, Pattern, SlotData, Step};
    use std::sync::Arc;
    let mut registry = loom_core::Registry::new();
    loom_modules::register_all(&mut registry).unwrap();
    loom_modules::test_modules::register(&mut registry).unwrap();
    let mut parts = create_engine(Arc::new(registry), EngineConfig::default());
    let c = &mut parts.controller;
    let sequence = c.add_module("test.sequence").unwrap();
    let voices = c.add_module("test.voices").unwrap();
    let out = c.add_module("loom.io.audio-out").unwrap();
    c.set_param_named(voices, "voices", 8.0).unwrap();
    c.connect_named(voices, "out", sequence, "position").unwrap();
    let mix = c.add_module("loom.mix.mixer").unwrap();
    for (port, input) in [("out", "in1"), ("steps", "in2"), ("chord", "in3"), ("notes", "in4")] {
        c.connect_named(sequence, port, mix, input).unwrap();
    }
    c.connect_named(mix, "out", out, "in").unwrap();
    c.commit().unwrap();
    let mut left = [0.0; 512];
    let mut right = [0.0; 512];
    let mut run = |parts: &mut loom_core::EngineParts| {
        assert_no_alloc(|| parts.engine.process(&mut left, &mut right));
    };
    run(&mut parts);
    let set = |parts: &mut loom_core::EngineParts, slot: &str, value: SlotData| {
        let index = loom_modules::test_modules::SEQUENCE.data_index(slot).unwrap();
        parts.controller.set_data(sequence, index, value).unwrap();
    };
    for round in 1..5 {
        // The graph holds the only handle outside the engine, and drops it
        // at the next change.
        let value = round as f32 / 8.0;
        let points = vec![CurvePoint::new(0.0, value), CurvePoint::new(1.0, value)];
        let (curve, _) = Curve::new(points, [("hold".to_string(), 1)]);
        set(&mut parts, "curve", SlotData::Curve(Arc::new(curve)));
        let steps = vec![
            Step {
                on: true,
                value,
                ..Step::DEFAULT
            };
            16
        ];
        let chord = Chord {
            root: ChordRoot::Unknown(0),
            shape: ChordShape::Unknown(1),
            inversion: None,
            octave_spread: None,
        };
        let lanes = vec![
            Lane::Steps(steps),
            Lane::Steps(Vec::new()),
            Lane::Steps(Vec::new()),
            Lane::Chords(vec![Some(chord.into()); 16]),
        ];
        let (pattern, _) = Pattern::new(lanes, vec!["H".into(), "power".into()]);
        set(&mut parts, "pattern", SlotData::Pattern(Arc::new(pattern)));
        set(&mut parts, "clip", SlotData::Notes(Arc::new(full_clip(0.0, value))));
        run(&mut parts);
    }
    for slot in ["curve", "shape", "pattern", "scale", "clip"] {
        set(&mut parts, slot, SlotData::Empty);
    }
    run(&mut parts);
    parts.controller.remove_module(sequence).unwrap();
    parts.controller.commit().unwrap();
    run(&mut parts);
    run(&mut parts);
    parts.controller.collect_garbage();
}

/// A key change on a bar trigger, a follower and two pitch quantisers reading
/// the new scale on the same sample, and a data edit that swaps the patch's
/// scale tables never allocate on the audio thread (scale-and-tuning.md,
/// acceptance criterion 9).
#[test]
fn switching_scales_never_allocates() {
    let mut registry = loom_core::Registry::new();
    loom_modules::register_all(&mut registry).unwrap();
    loom_modules::test_modules::register(&mut registry).unwrap();
    let mut parts = create_engine(
        std::sync::Arc::new(registry),
        EngineConfig::with_sample_rate(SAMPLE_RATE),
    );
    let c = &mut parts.controller;
    c.set_time_signature(TimeSignature::new(1, 4)).unwrap();
    c.set_tempo(300.0).unwrap();
    c.set_running(true).unwrap();
    let scale = c.add_module("loom.pitch.scale").unwrap();
    let bar = c.add_module("loom.phase.trigger").unwrap();
    let follower = c.add_module("test.follow").unwrap();
    let out = c.add_module("loom.io.audio-out").unwrap();
    c.set_param_named(scale, "scales", 8.0).unwrap();
    c.set_param_named(scale, "root2", 7.0).unwrap();
    c.connect_named(bar, "trigger", scale, "clock").unwrap();
    // A quantiser following the patch scale, and one on its own scale in On
    // trigger mode, both snapping the follower's root.
    let quantiser = c.add_module("loom.pitch.quantise").unwrap();
    let own = c.add_module("loom.pitch.quantise").unwrap();
    c.set_param_named(own, "scale", 1.0).unwrap();
    c.set_param_named(own, "mode", 1.0).unwrap();
    c.connect_named(follower, "root", quantiser, "in").unwrap();
    c.connect_named(follower, "root", own, "in").unwrap();
    c.connect_named(bar, "trigger", own, "trigger").unwrap();
    c.connect_named(quantiser, "out", out, "in").unwrap();
    c.add_probe(
        OutputRef {
            module: own,
            port: loom_modules::pitch::QUANTISE.output_index("out").unwrap(),
        },
        ProbeKind::Meter,
    )
    .unwrap();
    c.add_probe(
        OutputRef {
            module: scale,
            port: loom_modules::pitch::SCALE.output_index("scale").unwrap(),
        },
        ProbeKind::Scope,
    )
    .unwrap();
    c.commit().unwrap();
    let mut left = [0.0; 512];
    let mut right = [0.0; 512];
    for _ in 0..64 {
        assert_no_alloc(|| parts.engine.process(&mut left, &mut right));
        parts.controller.collect_garbage();
    }
    let index = loom_modules::pitch::SCALE.data_index("scales").unwrap();
    let steps = (0..12)
        .map(|class| loom_core::Step {
            on: [0, 2, 4, 5, 7, 9, 11].contains(&class),
            ..loom_core::Step::DEFAULT
        })
        .collect();
    let (pattern, _) = loom_core::Pattern::new(vec![loom_core::Lane::Steps(steps)], Vec::new());
    parts
        .controller
        .set_data(scale, index, loom_core::SlotData::Pattern(std::sync::Arc::new(pattern)))
        .unwrap();
    for _ in 0..64 {
        assert_no_alloc(|| parts.engine.process(&mut left, &mut right));
        parts.controller.collect_garbage();
    }
}

/// Chord with a filled lane, stepping 64 times a bar while a Scale and
/// Tuning module switches key on every bar, never allocates on the audio
/// thread: not on a chord change, not on a scale-step chord, not on a Rest,
/// and not when the lane is edited while it plays (p2-modules.md, Chord,
/// criterion on allocation).
#[test]
fn chord_changes_never_allocate() {
    use loom_core::{Chord, ChordEntry, ChordRoot, ChordShape, Lane, NoteName, Pattern, SlotData};
    use std::sync::Arc;
    let chord = |root: ChordRoot, shape: &str, inversion: Option<u8>| {
        ChordEntry::Chord(Chord {
            root,
            shape: ChordShape::parse(shape).unwrap(),
            inversion,
            octave_spread: Some(1),
        })
    };
    let name = |text: &str| ChordRoot::Name(NoteName::parse(text).unwrap());
    let lane = |round: u8| {
        let steps = vec![
            Some(chord(name("C"), "major", Some(2))),
            Some(chord(name("A"), "minor", None)),
            Some(chord(ChordRoot::Degree(5 + round % 3), "scale7", None)),
            Some(ChordEntry::Rest),
            None,
            Some(chord(name("G"), "7", Some(round % 4))),
        ];
        SlotData::Pattern(Arc::new(Pattern::new(vec![Lane::Chords(steps)], Vec::new()).0))
    };
    let mut parts = create_engine(loom_modules::registry(), EngineConfig::with_sample_rate(SAMPLE_RATE));
    let c = &mut parts.controller;
    c.set_time_signature(TimeSignature::new(1, 4)).unwrap();
    c.set_tempo(300.0).unwrap();
    c.set_running(true).unwrap();
    let scale = c.add_module("loom.pitch.scale").unwrap();
    c.set_param_named(scale, "scales", 3.0).unwrap();
    let bar = c.add_module("loom.phase.trigger").unwrap();
    c.connect_named(bar, "trigger", scale, "clock").unwrap();
    let player = c.add_module("loom.note.chord").unwrap();
    c.set_param_named(player, "division", 64.0).unwrap();
    c.set_param_named(player, "steps", 6.0).unwrap();
    c.set_param_named(player, "voices", 3.0).unwrap();
    let index = loom_modules::note::CHORD.data_index("chords").unwrap();
    c.set_data(player, index, lane(0)).unwrap();
    let merge = c.add_module("loom.voice.merge").unwrap();
    let out = c.add_module("loom.io.audio-out").unwrap();
    c.connect_named(player, "pitch", merge, "in").unwrap();
    c.connect_named(player, "gate", merge, "gate").unwrap();
    c.connect_named(merge, "out", out, "in").unwrap();
    c.commit().unwrap();
    let mut left = vec![0.0; 512];
    let mut right = vec![0.0; 512];
    for i in 0..48usize {
        if i % 8 == 4 {
            // Control thread: an edit while the lane plays.
            parts.controller.set_data(player, index, lane(i as u8)).unwrap();
        }
        parts.controller.collect_garbage();
        let frames = [1, 77, 128, 512][i % 4];
        assert_no_alloc(|| parts.engine.process(&mut left[..frames], &mut right[..frames]));
    }
}

/// The four note sources with many keys and full lists never allocate on the
/// audio thread: a 16-voice Note input holds up to 16 keys at once and moves
/// through 48 pitches, with a burst of 16 keys on one frame every 50 calls,
/// so the Arpeggiator sorts a full set over four octaves, Strum spreads
/// 16-note chords, Note repeat fills its list with Echo copies,
/// and Note hold fills its 32-note list with ten-second notes.
#[test]
fn note_sources_never_allocate_with_full_lists() {
    let mut parts = create_engine(loom_modules::registry(), EngineConfig::with_sample_rate(SAMPLE_RATE));
    let c = &mut parts.controller;
    let note = c.add_module("loom.io.midi-note").unwrap();
    c.set_param_named(note, "voices", 16.0).unwrap();
    let arp = c.add_module("loom.note.arpeggiator").unwrap();
    c.set_param_named(arp, "octaves", 4.0).unwrap();
    c.set_param_named(arp, "pattern", 2.0).unwrap();
    let strum = c.add_module("loom.note.strum").unwrap();
    c.set_param_named(strum, "voices", 16.0).unwrap();
    c.set_param_named(strum, "direction", 3.0).unwrap();
    let repeat = c.add_module("loom.note.repeat").unwrap();
    c.set_param_named(repeat, "voices", 16.0).unwrap();
    c.set_param_named(repeat, "repeats", 16.0).unwrap();
    c.set_param_named(repeat, "time", 0.001).unwrap();
    let hold = c.add_module("loom.note.hold").unwrap();
    c.set_param_named(hold, "voices", 16.0).unwrap();
    c.set_param_named(hold, "length_mode", 1.0).unwrap();
    c.set_param_named(hold, "length", 10.0).unwrap();
    for source in [arp, strum, repeat, hold] {
        for port in ["pitch", "gate", "velocity", "pressure", "timbre"] {
            // The Arpeggiator has no pressure or timbre input.
            if source == arp && matches!(port, "pressure" | "timbre") {
                continue;
            }
            c.connect_named(note, port, source, port).expect("a note input");
        }
        for port in ["pitch", "gate"] {
            let output = c.output_ref(source, port).unwrap();
            c.add_probe(output, ProbeKind::MeterAndScope).unwrap();
        }
    }
    c.set_running(true).unwrap();
    c.commit().unwrap();
    let mut left = vec![0.0; 512];
    let mut right = vec![0.0; 512];
    for i in 0..400usize {
        // Control thread: allocation allowed here.
        if i % 50 == 24 {
            // Every key up, so the burst on the next call starts from none.
            for key in 36..84u8 {
                parts.midi.send(MidiEvent::note_off(0, 0, key));
            }
        } else if i % 50 == 25 {
            // A burst: 16 keys down on one frame, so Strum spreads a 16-note
            // chord.
            for key in 0..16u8 {
                parts.midi.send(MidiEvent::note_on(0, 0, 40 + 2 * key, 100));
            }
        } else {
            let key = 36 + (i % 48) as u8;
            parts.midi.send(MidiEvent::note_on(0, 0, key, 40 + (i % 80) as u8));
            if i >= 16 {
                parts.midi.send(MidiEvent::note_off(0, 0, 36 + ((i - 16) % 48) as u8));
            }
        }
        parts.telemetry.meters().for_each(drop);
        parts.telemetry.scope().for_each(drop);
        let frames = [1, 77, 128, 512][i % 4];
        // Audio thread: no allocation allowed.
        assert_no_alloc(|| parts.engine.process(&mut left[..frames], &mut right[..frames]));
    }
}
