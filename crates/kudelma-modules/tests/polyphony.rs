//! Bundle compilation and structural edits before the MIDI source exists.

#[expect(
    dead_code,
    unused_macros,
    unused_imports,
    reason = "this test binary uses only some of the shared helpers"
)]
mod common;
#[path = "polyphony/examples.rs"]
mod examples;
#[path = "polyphony/key_track.rs"]
mod key_track;
#[path = "polyphony/mixers.rs"]
mod mixers;
#[path = "polyphony/named_notes.rs"]
mod named_notes;
#[path = "polyphony/narrow_cables.rs"]
mod narrow_cables;
#[path = "polyphony/newest.rs"]
mod newest;
#[path = "polyphony/notes.rs"]
mod notes;
#[path = "polyphony/staged.rs"]
mod staged;
#[path = "polyphony/structural.rs"]
mod structural;
#[path = "polyphony/voice_modules.rs"]
mod voice_modules;

#[path = "polyphony/voice_spread.rs"]
mod voice_spread;

use kudelma_core::{
    EngineConfig, EngineParts, MidiControl, ModuleId, OutputSafety, Registry, Width, create_engine, display_index,
    input, output, output_index, param, param_index,
};
use kudelma_modules::{
    dynamics, env, filter, fx, gate, io, level, lfo, logic, math, midi, mix, osc, phase, pitch, rand, register_all,
    route, seq, test_modules, voice,
};
use std::sync::Arc;

/// The Oscillator's output.
const OSC_OUT: kudelma_core::OutputKey = output!(osc::OSCILLATOR, "out");
/// The Oscillator's Phase input.
const OSC_PHASE: kudelma_core::InputKey = input!(osc::OSCILLATOR, "phase");

#[cfg(debug_assertions)]
#[global_allocator]
static ALLOCATOR: assert_no_alloc::AllocDisabler = assert_no_alloc::AllocDisabler;

/// All built-ins and the bundle test source, with exact output values.
fn engine_with(config: EngineConfig) -> EngineParts {
    let mut registry = Registry::new();
    register_all(&mut registry).unwrap();
    test_modules::register(&mut registry).unwrap();
    create_engine(Arc::new(registry), config)
}

/// An ordinary test engine with output safety disabled.
fn engine() -> EngineParts {
    engine_with(EngineConfig {
        output_safety: OutputSafety::Off,
        ..EngineConfig::default()
    })
}

/// Runs past the fade-in and returns one steady buffer, checking audio allocation.
fn render(parts: &mut EngineParts) -> [f32; 512] {
    let mut left = [0.0; 512];
    let mut right = [0.0; 512];
    for _ in 0..3 {
        #[cfg(debug_assertions)]
        assert_no_alloc::assert_no_alloc(|| parts.engine.process(&mut left, &mut right));
        #[cfg(not(debug_assertions))]
        parts.engine.process(&mut left, &mut right);
    }
    assert_eq!(left, right);
    left
}

/// A bundle source's structural count directly changes output width and Audio Out sums.
#[test]
fn a_structural_edit_recompiles_and_audio_out_sums_voices() {
    let mut parts = engine();
    let source = parts.controller.add_module(&test_modules::VOICES).unwrap();
    let out = parts.controller.add_module(&io::AUDIO_OUT).unwrap();
    parts
        .controller
        .connect_ports(
            source,
            output!(test_modules::VOICES, "out"),
            out,
            input!(io::AUDIO_OUT, "in"),
        )
        .unwrap();
    parts.controller.commit().unwrap();
    assert_eq!(render(&mut parts), [0.01; 512]);
    let revision = parts.controller.revision();
    parts
        .controller
        .set(source, param!(test_modules::VOICES, "voices"), 8.0)
        .unwrap();
    assert_eq!(parts.controller.revision(), revision.wrapping_add(1));
    let port = parts
        .controller
        .output(source, output!(test_modules::VOICES, "out"))
        .unwrap();
    assert_eq!(
        parts.controller.last_report().width(port),
        Width { voices: 8, sides: 1 }
    );
    let sum = (0..8).map(|voice| 0.01 + voice as f32 * 0.01).sum::<f32>();
    assert_eq!(render(&mut parts), [sum; 512]);
    parts
        .controller
        .set(source, param!(test_modules::VOICES, "voices"), 1.0)
        .unwrap();
    assert_eq!(render(&mut parts), [0.01; 512]);
}

/// Downmix control inputs copy per voice; a narrower bundle reads defaults beyond its end.
#[test]
fn ordinary_modules_copy_and_pad_narrower_bundles() {
    let mut parts = engine();
    let c = &mut parts.controller;
    let four = c.add_module(&test_modules::VOICES).unwrap();
    let eight = c.add_module(&test_modules::VOICES).unwrap();
    let add = c.add_module(&math::ADD).unwrap();
    let out = c.add_module(&io::AUDIO_OUT).unwrap();
    c.set(four, param!(test_modules::VOICES, "voices"), 4.0).unwrap();
    c.set(eight, param!(test_modules::VOICES, "voices"), 8.0).unwrap();
    c.connect_ports(four, output!(test_modules::VOICES, "out"), add, input!(math::ADD, "a"))
        .unwrap();
    c.connect_ports(eight, output!(test_modules::VOICES, "out"), add, input!(math::ADD, "b"))
        .unwrap();
    c.connect_ports(add, output!(math::ADD, "out"), out, input!(io::AUDIO_OUT, "in"))
        .unwrap();
    c.commit().unwrap();
    assert_eq!(
        c.last_report()
            .width(c.output(add, output!(math::ADD, "out")).unwrap())
            .voices,
        8
    );
    let sum = (0..8)
        .map(|v| (0.01 + v as f32 * 0.01) + if v < 4 { 0.01 + v as f32 * 0.01 } else { 0.0 })
        .sum::<f32>();
    assert_eq!(render(&mut parts), [sum; 512]);
}

/// A mono source fans out to every copy, without making the source polyphonic.
#[test]
fn mono_fans_out_to_every_voice() {
    let mut parts = engine();
    let c = &mut parts.controller;
    let bundle = c.add_module(&test_modules::VOICES).unwrap();
    let mono = c.add_module(&test_modules::LINEAR).unwrap();
    let add = c.add_module(&math::ADD).unwrap();
    let out = c.add_module(&io::AUDIO_OUT).unwrap();
    c.set(bundle, param!(test_modules::VOICES, "voices"), 8.0).unwrap();
    c.set(mono, param!(test_modules::LINEAR, "level"), 0.02).unwrap();
    c.connect_ports(
        bundle,
        output!(test_modules::VOICES, "out"),
        add,
        input!(math::ADD, "a"),
    )
    .unwrap();
    c.connect_ports(mono, output!(test_modules::LINEAR, "out"), add, input!(math::ADD, "b"))
        .unwrap();
    c.connect_ports(add, output!(math::ADD, "out"), out, input!(io::AUDIO_OUT, "in"))
        .unwrap();
    c.commit().unwrap();
    assert_eq!(
        c.last_report()
            .width(c.output(mono, output!(test_modules::LINEAR, "out")).unwrap()),
        Width::MONO
    );
    let sum = (0..8).map(|v| (0.01 + v as f32 * 0.01) + 0.02).sum::<f32>();
    assert_eq!(render(&mut parts), [sum; 512]);
}

/// A parameter assignment from a bundle does not widen its otherwise mono target.
#[test]
fn bundle_modulation_does_not_widen_its_target() {
    let mut parts = engine();
    let c = &mut parts.controller;
    let source = c.add_module(&test_modules::VOICES).unwrap();
    let target = c.add_module(&test_modules::LINEAR).unwrap();
    let out = c.add_module(&io::AUDIO_OUT).unwrap();
    c.set(source, param!(test_modules::VOICES, "voices"), 8.0).unwrap();
    c.assign(
        source,
        output!(test_modules::VOICES, "out"),
        target,
        param!(test_modules::LINEAR, "level"),
        0.5,
    )
    .unwrap();
    c.connect_ports(
        target,
        output!(test_modules::LINEAR, "out"),
        out,
        input!(io::AUDIO_OUT, "in"),
    )
    .unwrap();
    c.commit().unwrap();
    assert_eq!(
        c.last_report()
            .width(c.output(target, output!(test_modules::LINEAR, "out")).unwrap()),
        Width::MONO
    );
    assert!(render(&mut parts).iter().all(|value| value.is_finite()));
}

/// The harness feeds every voice and reads every output at all required block sizes.
#[test]
fn bundle_harness_checks_each_voice_and_live_capacity() {
    let harness = kudelma_test::Harness::new(&test_modules::VOICES)
        .frames(1024)
        .param(param!(test_modules::VOICES, "voices"), 8.0)
        .bundle_input(
            input!(test_modules::VOICES, "in"),
            (0..8)
                .map(|voice| kudelma_test::Signal::constant(voice as f32 * 0.02))
                .collect(),
        );
    let rendered = harness.check_block_sizes();
    for voice in 0..8 {
        let expected = 0.01 + voice as f32 * 0.01 + voice as f32 * 0.02;
        assert_eq!(
            rendered.voice_output(output!(test_modules::VOICES, "out"), voice, 0),
            &[expected; 1024]
        );
    }
    harness.check_reset();
    assert!(harness.check_copy_state(400));
    let resized = kudelma_test::Harness::new(&test_modules::VOICES)
        .frames(1024)
        .param(param!(test_modules::VOICES, "voices"), 8.0)
        .param_at(512.0 / 48_000.0, param!(test_modules::VOICES, "voices"), 4.0)
        .check_block_sizes();
    assert!(
        resized.voice_output(output!(test_modules::VOICES, "out"), 7, 0)[..512]
            .iter()
            .all(|&value| value > 0.0)
    );
    assert_eq!(
        &resized.voice_output(output!(test_modules::VOICES, "out"), 7, 0)[512..],
        &[0.0; 512]
    );
}

/// Feedback delays have separate state per voice and survive a width change.
#[test]
fn a_feedback_loop_carries_every_voice() {
    let mut parts = engine();
    // Finish the output fade before connecting the exact-value test graph.
    render(&mut parts);
    let c = &mut parts.controller;
    let source = c.add_module(&test_modules::VOICES).unwrap();
    let add = c.add_module(&math::ADD).unwrap();
    let delay = c.add_module(&io::UNIT_DELAY).unwrap();
    let out = c.add_module(&io::AUDIO_OUT).unwrap();
    c.set(source, param!(test_modules::VOICES, "voices"), 4.0).unwrap();
    c.connect_ports(
        source,
        output!(test_modules::VOICES, "out"),
        add,
        input!(math::ADD, "a"),
    )
    .unwrap();
    c.connect_ports(delay, output!(io::UNIT_DELAY, "out"), add, input!(math::ADD, "b"))
        .unwrap();
    c.connect_ports(add, output!(math::ADD, "out"), delay, input!(io::UNIT_DELAY, "in"))
        .unwrap();
    c.connect_ports(delay, output!(io::UNIT_DELAY, "out"), out, input!(io::AUDIO_OUT, "in"))
        .unwrap();
    c.commit().unwrap();
    assert_eq!(
        c.last_report()
            .width(c.output(delay, output!(io::UNIT_DELAY, "out")).unwrap())
            .voices,
        4
    );
    assert_eq!(c.last_report().loops.len(), 1);
    let mut state = [0.0; 8];
    let mut left = [0.0; 4];
    let mut right = [0.0; 4];
    #[cfg(debug_assertions)]
    assert_no_alloc::assert_no_alloc(|| parts.engine.process(&mut left, &mut right));
    #[cfg(not(debug_assertions))]
    parts.engine.process(&mut left, &mut right);
    for actual in left {
        assert_eq!(actual, state[..4].iter().sum::<f32>());
        for (voice, value) in state[..4].iter_mut().enumerate() {
            *value += 0.01 + voice as f32 * 0.01;
        }
    }
    assert_eq!(left, right);
    parts
        .controller
        .set(source, param!(test_modules::VOICES, "voices"), 8.0)
        .unwrap();
    for _ in 0..2 {
        let mut left = [0.0];
        let mut right = [0.0];
        #[cfg(debug_assertions)]
        assert_no_alloc::assert_no_alloc(|| parts.engine.process(&mut left, &mut right));
        #[cfg(not(debug_assertions))]
        parts.engine.process(&mut left, &mut right);
        assert_eq!(left[0], state.iter().sum::<f32>());
        assert_eq!(left, right);
        for (voice, value) in state.iter_mut().enumerate() {
            *value += 0.01 + voice as f32 * 0.01;
        }
    }
}

/// Registry validation requires structural counts and still rejects Downmix outputs.
#[test]
fn voice_descriptors_require_structural_counts() {
    static MISSING: kudelma_core::ModuleDescriptor = kudelma_core::ModuleDescriptor {
        params: &[],
        ..test_modules::VOICES
    };
    static DOWNMIX: kudelma_core::ModuleDescriptor = kudelma_core::ModuleDescriptor {
        outputs: &[kudelma_core::PortSpec {
            channels: kudelma_core::Channels::Downmix,
            ..test_modules::VOICES.outputs[0]
        }],
        ..test_modules::VOICES
    };
    assert!(
        Registry::new()
            .register(&MISSING)
            .unwrap_err()
            .to_string()
            .contains("voices")
    );
    assert!(
        Registry::new()
            .register(&DOWNMIX)
            .unwrap_err()
            .to_string()
            .contains("Downmix")
    );
    Registry::new().register(&test_modules::VOICES).unwrap();
}

/// Stereo-aware modules run once per voice and preserve both sides of each voice.
#[test]
fn stereo_sides_multiply_with_voices_without_downmixing_them() {
    let mut parts = engine();
    let c = &mut parts.controller;
    let left_source = c.add_module(&test_modules::VOICES).unwrap();
    let right_source = c.add_module(&test_modules::VOICES).unwrap();
    let join = c.add_module(&mix::JOIN).unwrap();
    let split = c.add_module(&mix::SPLIT).unwrap();
    let rejoin = c.add_module(&mix::JOIN).unwrap();
    let out = c.add_module(&io::AUDIO_OUT).unwrap();
    c.set(left_source, param!(test_modules::VOICES, "voices"), 8.0).unwrap();
    c.set(right_source, param!(test_modules::VOICES, "voices"), 4.0)
        .unwrap();
    c.connect_ports(
        left_source,
        output!(test_modules::VOICES, "out"),
        join,
        input!(mix::JOIN, "left"),
    )
    .unwrap();
    c.connect_ports(
        right_source,
        output!(test_modules::VOICES, "out"),
        join,
        input!(mix::JOIN, "right"),
    )
    .unwrap();
    c.connect_ports(join, output!(mix::JOIN, "out"), split, input!(mix::SPLIT, "in"))
        .unwrap();
    c.connect_ports(split, output!(mix::SPLIT, "left"), rejoin, input!(mix::JOIN, "left"))
        .unwrap();
    c.connect_ports(split, output!(mix::SPLIT, "right"), rejoin, input!(mix::JOIN, "right"))
        .unwrap();
    c.connect_ports(rejoin, output!(mix::JOIN, "out"), out, input!(io::AUDIO_OUT, "in"))
        .unwrap();
    c.commit().unwrap();
    assert_eq!(
        c.last_report()
            .width(c.output(join, output!(mix::JOIN, "out")).unwrap()),
        Width { voices: 8, sides: 2 }
    );
    assert_eq!(
        c.last_report()
            .width(c.output(split, output!(mix::SPLIT, "left")).unwrap()),
        Width { voices: 8, sides: 1 }
    );
    let mut left = [0.0; 512];
    let mut right = [0.0; 512];
    for _ in 0..3 {
        parts.engine.process(&mut left, &mut right);
    }
    let sum = |count| (0..count).map(|voice| 0.01 + voice as f32 * 0.01).sum::<f32>();
    assert_eq!(left, [sum(8); 512]);
    assert_eq!(right, [sum(4); 512]);
}

/// A sine per pitch, with adjacent voices one semitone apart.
fn tuned_sines(c: &mut kudelma_core::Controller, voices: f32, first_pitch: f32) -> ModuleId {
    let pitch = c.add_module(&test_modules::VOICES).unwrap();
    c.set(pitch, param!(test_modules::VOICES, "voices"), voices).unwrap();
    c.set(pitch, param!(test_modules::VOICES, "value"), first_pitch)
        .unwrap();
    let phase = c.add_module(&phase::PHASE).unwrap();
    let sine = c.add_module(&osc::OSCILLATOR).unwrap();
    c.connect_ports(
        pitch,
        output!(test_modules::VOICES, "out"),
        phase,
        input!(phase::PHASE, "pitch"),
    )
    .unwrap();
    c.connect_ports(phase, output!(phase::PHASE, "phase"), sine, OSC_PHASE)
        .unwrap();
    sine
}

/// Plays one voice of the stereo chain, or its isolated mono reference
/// for the given side's starting pitch.
fn play_filtered_voice(voice: usize, block: usize, first_pitch: Option<f32>) -> [Vec<u32>; 2] {
    const PITCHES: [f32; 2] = [0.01, 0.13];
    const FRAMES: usize = 1024;
    let mut parts = engine();
    let c = &mut parts.controller;
    let (source, source_out) = if let Some(pitch) = first_pitch {
        (tuned_sines(c, 1.0, pitch + voice as f32 * 0.01), OSC_OUT)
    } else {
        let left = tuned_sines(c, 8.0, PITCHES[0]);
        let right = tuned_sines(c, 8.0, PITCHES[1]);
        let join = c.add_module(&mix::JOIN).unwrap();
        c.connect_ports(left, OSC_OUT, join, input!(mix::JOIN, "left")).unwrap();
        c.connect_ports(right, OSC_OUT, join, input!(mix::JOIN, "right"))
            .unwrap();
        (join, output!(mix::JOIN, "out"))
    };
    let filter = c.add_module(&filter::SVF).unwrap();
    let amplifier = c.add_module(&level::AMP).unwrap();
    c.set(amplifier, param!(level::AMP, "gain"), 0.25).unwrap();
    c.connect_ports(source, source_out, filter, input!(filter::SVF, "in"))
        .unwrap();
    c.connect_ports(
        filter,
        output!(filter::SVF, "low_pass"),
        amplifier,
        input!(level::AMP, "in"),
    )
    .unwrap();
    let out = c.add_module(&io::AUDIO_OUT).unwrap();
    if first_pitch.is_none() {
        let split = c.add_module(&voice::SPLIT).unwrap();
        c.set(split, param!(voice::SPLIT, "first"), (voice + 1) as f32).unwrap();
        c.connect_ports(amplifier, output!(level::AMP, "out"), split, input!(voice::SPLIT, "in"))
            .unwrap();
        c.connect_ports(split, output!(voice::SPLIT, "out1"), out, input!(io::AUDIO_OUT, "in"))
            .unwrap();
    } else {
        c.connect_ports(amplifier, output!(level::AMP, "out"), out, input!(io::AUDIO_OUT, "in"))
            .unwrap();
    }
    c.commit().unwrap();
    if first_pitch.is_none() {
        let report = c.last_report();
        for (module, port) in [
            (filter, output!(filter::SVF, "low_pass")),
            (amplifier, output!(level::AMP, "out")),
        ] {
            assert!(
                report.runs_per_channel(module),
                "{module:?} runs separately on each side"
            );
            let width = report.width(c.output(module, port).unwrap());
            assert_eq!(width, Width { voices: 8, sides: 2 }, "{module:?}: 16 copies");
        }
    }
    let mut left = [0.0_f32; FRAMES];
    let mut right = [0.0_f32; FRAMES];
    for (left, right) in left.chunks_mut(block).zip(right.chunks_mut(block)) {
        parts.engine.process(left, right);
    }
    [left.map(f32::to_bits).to_vec(), right.map(f32::to_bits).to_vec()]
}

/// Each of the 16 filter and amplifier copies sounds bit-identical to
/// processing its side alone, at every required block size.
#[test]
fn stereo_inside_eight_voices_matches_sixteen_mono_chains() {
    for voice in 0..8 {
        let [left, _] = play_filtered_voice(voice, 1, Some(0.01));
        let [right, _] = play_filtered_voice(voice, 1, Some(0.13));
        assert!(left.iter().any(|&sample| f32::from_bits(sample).abs() > 0.01));
        assert!(right.iter().any(|&sample| f32::from_bits(sample).abs() > 0.01));
        assert_ne!(left, right, "the two sides carry different signals");
        let expected = [left, right];
        for block in kudelma_test::BLOCK_SIZES {
            let actual = play_filtered_voice(voice, block, None);
            for (side, (actual, expected)) in actual.iter().zip(&expected).enumerate() {
                let mismatch = actual.iter().zip(expected).position(|(a, b)| a != b);
                assert_eq!(
                    mismatch, None,
                    "voice {voice}, side {side}, block {block}: first differing frame"
                );
            }
        }
    }
}

/// Eight seeded copies differ and stay repeatable when the engine supplies voice identity.
#[test]
fn eight_seeded_voices_differ_and_repeat() {
    let play = || {
        let mut registry = Registry::new();
        register_all(&mut registry).unwrap();
        test_modules::register(&mut registry).unwrap();
        let mut parts = create_engine(
            Arc::new(registry),
            EngineConfig {
                output_safety: OutputSafety::Off,
                ..EngineConfig::default()
            },
        );
        let c = &mut parts.controller;
        let source = c.add_module(&test_modules::VOICES).unwrap();
        let random = c.add_module(&rand::RANDOM).unwrap();
        let split = c.add_module(&voice::SPLIT).unwrap();
        let out = c.add_module(&io::AUDIO_OUT).unwrap();
        c.set(source, param!(test_modules::VOICES, "voices"), 8.0).unwrap();
        c.set(source, param!(test_modules::VOICES, "value"), 0.7).unwrap();
        c.connect_ports(
            source,
            output!(test_modules::VOICES, "out"),
            random,
            input!(rand::RANDOM, "trigger"),
        )
        .unwrap();
        c.connect_ports(random, output!(rand::RANDOM, "out"), split, input!(voice::SPLIT, "in"))
            .unwrap();
        c.connect_ports(split, output!(voice::SPLIT, "out1"), out, input!(io::AUDIO_OUT, "in"))
            .unwrap();
        c.commit().unwrap();
        let mut values = Vec::new();
        for voice in 1..=8 {
            parts
                .controller
                .set(split, param!(voice::SPLIT, "first"), voice as f32)
                .unwrap();
            values.push(render(&mut parts)[511]);
        }
        values
    };
    let first = play();
    assert_eq!(play(), first);
    for (i, value) in first.iter().enumerate() {
        assert!(!first[..i].contains(value));
    }
}

/// A Voices output owns its capacity even when an ordinary input carries more voices.
#[test]
fn a_bundle_output_module_is_never_copied() {
    static SOURCE: kudelma_core::ModuleDescriptor = kudelma_core::ModuleDescriptor {
        id: "test.bundle-source-with-input",
        inputs: &[kudelma_core::PortSpec {
            channels: kudelma_core::Channels::Downmix,
            ..test_modules::VOICES.inputs[0]
        }],
        ..test_modules::VOICES
    };
    let mut registry = Registry::new();
    register_all(&mut registry).unwrap();
    test_modules::register(&mut registry).unwrap();
    registry.register(&SOURCE).unwrap();
    let mut parts = create_engine(
        Arc::new(registry),
        EngineConfig {
            output_safety: OutputSafety::Off,
            ..EngineConfig::default()
        },
    );
    let c = &mut parts.controller;
    let four = c.add_module(&test_modules::VOICES).unwrap();
    let two = c.add_module(&SOURCE).unwrap();
    let out = c.add_module(&io::AUDIO_OUT).unwrap();
    c.set(four, param!(test_modules::VOICES, "voices"), 4.0).unwrap();
    c.set(two, param!(SOURCE, "voices"), 2.0).unwrap();
    // Downmix owns one input voice; the source fans that value out to both outputs.
    c.connect_ports(four, output!(test_modules::VOICES, "out"), two, input!(SOURCE, "in"))
        .unwrap();
    c.connect_ports(two, output!(SOURCE, "out"), out, input!(io::AUDIO_OUT, "in"))
        .unwrap();
    c.commit().unwrap();
    assert_eq!(
        c.last_report()
            .width(c.output(two, output!(SOURCE, "out")).unwrap())
            .voices,
        2
    );
    assert_eq!(render(&mut parts), [(0.01f32 + 0.01) + (0.01 + 0.01 + 0.01); 512]);
}

/// Bundle-aware modules cannot declare inputs whose implicit copying cannot happen.
#[test]
fn bundle_descriptors_refuse_per_channel_and_stereo_inputs() {
    for channels in [kudelma_core::Channels::PerChannel, kudelma_core::Channels::Stereo] {
        let descriptor = kudelma_core::ModuleDescriptor {
            inputs: Box::leak(Box::new([kudelma_core::PortSpec {
                channels,
                ..test_modules::VOICES.inputs[0]
            }])),
            ..test_modules::VOICES
        };
        let message = Registry::new()
            .register(Box::leak(Box::new(descriptor)))
            .unwrap_err()
            .to_string();
        assert!(message.contains("Voices or Downmix"), "{message}");
    }
}

/// The accepted minimum-input tie rule delays the lower ID's input.
#[test]
fn voice_level_feedback_delay_follows_the_declared_id_tie_break() {
    use kudelma_core::{MidiEvent, ProbeKind};
    const FRAMES: usize = 640;
    for note_first in [true, false] {
        for block in [1, 77, 512] {
            let mut parts = engine_with(EngineConfig {
                max_block: 512,
                output_safety: OutputSafety::Off,
                ..EngineConfig::default()
            });
            let c = &mut parts.controller;
            let (note, envelope) = if note_first {
                (
                    c.add_module(&midi::NOTE_IN).unwrap(),
                    c.add_module(&env::ENVELOPE).unwrap(),
                )
            } else {
                let env = c.add_module(&env::ENVELOPE).unwrap();
                (c.add_module(&midi::NOTE_IN).unwrap(), env)
            };
            let (note_gate, note_level) = (output!(midi::NOTE_IN, "gate"), input!(midi::NOTE_IN, "level"));
            let (envelope_gate, envelope_out) = (input!(env::ENVELOPE, "gate"), output!(env::ENVELOPE, "out"));
            c.set(note, param!(midi::NOTE_IN, "mode"), 1.0).unwrap();
            c.connect_ports(note, note_gate, envelope, envelope_gate).unwrap();
            c.connect_ports(envelope, envelope_out, note, note_level).unwrap();
            let gate = c.output(note, note_gate).unwrap();
            let level = c.output(envelope, envelope_out).unwrap();
            let delayed = if note_first {
                (level, c.input(note, note_level).unwrap())
            } else {
                (gate, c.input(envelope, envelope_gate).unwrap())
            };
            let gate_probe = c.add_probe(gate, ProbeKind::Scope).unwrap();
            let level_probe = c.add_probe(level, ProbeKind::Scope).unwrap();
            assert_eq!(
                c.commit().unwrap().inserted_delays().copied().collect::<Vec<_>>(),
                [delayed]
            );
            let (mut gate_rise, mut level_rise) = (None, None);
            let (mut left, mut right) = ([0.0; 512], [0.0; 512]);
            for start in (0..FRAMES).step_by(block) {
                let frames = block.min(FRAMES - start);
                if (start..start + frames).contains(&17) {
                    assert!(parts.midi.send(MidiEvent::note_on((17 - start) as u32, 0, 60, 100)));
                }
                parts.engine.process(&mut left[..frames], &mut right[..frames]);
                for chunk in parts.telemetry.scope() {
                    let found = if chunk.probe == gate_probe {
                        &mut gate_rise
                    } else {
                        assert_eq!(chunk.probe, level_probe);
                        &mut level_rise
                    };
                    if found.is_none()
                        && let Some(offset) = chunk.samples().iter().position(|&sample| sample > 0.0)
                    {
                        *found = Some(chunk.frame + offset as u64);
                    }
                }
            }
            assert_eq!(gate_rise, Some(17));
            assert_eq!(level_rise, Some(if note_first { 17 } else { 18 }));
        }
    }
}

/// Each voice of a free LFO restarts on its own `reset` gate. A rising ramp
/// plus a 2-voice bundle of 0 and 0.01 crosses the gate threshold 240 frames
/// sooner on voice 2, so its LFO restarts first, and from then on the two
/// voices run 240 frames apart: 0.035 of a cycle at 7 Hz.
#[test]
fn each_voice_of_an_lfo_resets_on_its_own_gate() {
    let mut parts = engine();
    let c = &mut parts.controller;
    let voices = c.add_module(&test_modules::VOICES).unwrap();
    c.set(voices, param!(test_modules::VOICES, "voices"), 2.0).unwrap();
    c.set(voices, param!(test_modules::VOICES, "value"), 0.0).unwrap();
    // A ramp up at 1 Hz: 0 at the start, 0.2 a tenth of a second later.
    let ramp = c.add_module(&lfo::LFO).unwrap();
    c.set(ramp, param!(lfo::LFO, "shape"), 2.0).unwrap();
    let add = c.add_module(&math::ADD).unwrap();
    c.connect_ports(
        voices,
        output!(test_modules::VOICES, "out"),
        add,
        input!(math::ADD, "a"),
    )
    .unwrap();
    c.connect_ports(ramp, output!(lfo::LFO, "out"), add, input!(math::ADD, "b"))
        .unwrap();
    let lfo = c.add_module(&lfo::LFO).unwrap();
    c.set(lfo, param!(lfo::LFO, "rate"), 7.0).unwrap();
    c.connect_ports(add, output!(math::ADD, "out"), lfo, input!(lfo::LFO, "reset"))
        .unwrap();
    let split = c.add_module(&voice::SPLIT).unwrap();
    c.connect_ports(lfo, output!(lfo::LFO, "phase"), split, input!(voice::SPLIT, "in"))
        .unwrap();
    let join = c.add_module(&mix::JOIN).unwrap();
    c.connect_ports(split, output!(voice::SPLIT, "out1"), join, input!(mix::JOIN, "left"))
        .unwrap();
    c.connect_ports(split, output!(voice::SPLIT, "out2"), join, input!(mix::JOIN, "right"))
        .unwrap();
    let out = c.add_module(&io::AUDIO_OUT).unwrap();
    c.connect_ports(join, output!(mix::JOIN, "out"), out, input!(io::AUDIO_OUT, "in"))
        .unwrap();
    c.commit().unwrap();
    let (mut first, mut second) = (Vec::new(), Vec::new());
    let (mut left, mut right) = ([0.0; 512], [0.0; 512]);
    for _ in 0..12 {
        parts.engine.process(&mut left, &mut right);
        first.extend_from_slice(&left);
        second.extend_from_slice(&right);
    }
    // Before either gate, the voices are one wave.
    assert_eq!(first[1_000..4_000], second[1_000..4_000]);
    // After both, voice 2 is 240 frames behind voice 1's restart, so ahead.
    for frame in [5_200, 5_800] {
        let apart = (second[frame] - first[frame]).rem_euclid(1.0);
        assert!((apart - 0.035).abs() < 1e-3, "frame {frame}: {apart}");
    }
}
