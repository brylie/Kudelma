//! The shipped polyphonic examples: their voices, their loops, and their peak.

use super::*;

/// The polysynth example's voice chain, by module ID: MIDI Note, Voice
/// Spread, Phase, Saw, Multimode Filter, Envelope, and Amplifier.
const POLYSYNTH_VOICE_CHAIN: [u32; 7] = [1, 2, 3, 4, 7, 8, 9];

/// The polysynth example's one-voice modules, by module ID: the LFO, the
/// Scale that sets its depth, and Voice Merge.
const POLYSYNTH_ONE_VOICE: [u32; 3] = [5, 6, 10];

/// The polysynth example's width of every output of `module`.
fn output_widths(parts: &EngineParts, module: u32) -> Vec<(&'static str, Width)> {
    let c = &parts.controller;
    let node = c.graph().node(ModuleId(module)).expect("module exists");
    node.descriptor
        .output_keys()
        .map(|key| {
            let output = c.output(ModuleId(module), key).expect("output exists");
            (key.name(), c.last_report().width(output))
        })
        .collect()
}

/// The shipped polysynth compiles with no feedback loop, nothing skipped, and
/// no stereo copies. Every output from MIDI Note through the Amplifier is 8
/// mono voices, and the LFO, its Scale, and Voice Merge give one mono
/// voice (polyphony.md, The shipped example). The variant with the `level`
/// cable is tested in `tests/polyphonic_midi.rs`.
#[test]
fn the_polysynth_example_compiles_to_eight_voices_and_no_loop() {
    let parts = common::load("polysynth.ron");
    let report = parts.controller.last_report();
    assert!(report.loops.is_empty(), "no feedback loops: {:?}", report.loops);
    assert!(report.skipped.is_empty(), "nothing skipped: {:?}", report.skipped);
    assert!(report.per_channel.is_empty(), "no stereo copies");
    assert!(report.stereo_outputs.is_empty(), "every output is mono");
    let eight = Width { voices: 8, sides: 1 };
    for module in POLYSYNTH_VOICE_CHAIN {
        for (name, width) in output_widths(&parts, module) {
            assert_eq!(width, eight, "module {module} output {name}");
        }
    }
    for module in POLYSYNTH_ONE_VOICE {
        for (name, width) in output_widths(&parts, module) {
            assert_eq!(width, Width::MONO, "module {module} output {name}");
        }
    }
}

/// -1 dBFS, the most the polysynth may peak with 8 notes held.
const MINUS_ONE_DBFS: f32 = 0.891;

/// Eight notes held on the polysynth peak under -1 dBFS. The notes are the
/// benchmark's (polyphony.md, The shipped example), all started on frame 0
/// and held for 5 s: the envelopes reach sustain in under 1 s, and the LFO's
/// 4 s cycle then runs once in full. Output safety is off, so the limiter
/// cannot hide an overshoot. The test also checks the chord is loud enough
/// to be a real check, so a silent patch cannot pass.
#[test]
fn eight_held_notes_on_the_polysynth_peak_under_minus_one_dbfs() {
    let peak = eight_held_notes_peak("polysynth.ron");
    assert!(peak < MINUS_ONE_DBFS, "8 notes peak at {peak}");
    assert!(peak > 0.25, "8 notes play: peak {peak}");
}

/// The peak of `patch` with the benchmark's 8 notes started on frame 0 and
/// held for 5 s, with output safety off.
fn eight_held_notes_peak(patch: &str) -> f32 {
    let mut parts = common::load_raw(patch);
    for note in [48, 52, 55, 59, 60, 64, 67, 71] {
        assert!(parts.midi.send(kudelma_core::MidiEvent::note_on(0, 0, note, 100)));
    }
    let frames = 5 * common::SAMPLE_RATE as usize;
    let mut left = vec![0.0; frames];
    let mut right = vec![0.0; frames];
    for (l, r) in left.chunks_mut(512).zip(right.chunks_mut(512)) {
        parts.engine.process(l, r);
    }
    kudelma_analysis::peak(&left).max(kudelma_analysis::peak(&right))
}

/// The large reference patch's voice chain, by module ID: the Voice
/// Assigner (2) through the voice's output Amplifier (66), and MIDI Note (1)
/// before it (polyphony.md, The large reference patch).
const LARGE_VOICE_CHAIN: std::ops::RangeInclusive<u32> = 1..=66;

/// The large reference patch's module runs per block, which its benchmark
/// record states (docs/benchmarks): 553 when it was measured, and one more
/// since its vibrato depth became a Multiply then a Depth and Offset (ADR-0072).
const LARGE_RUNS_PER_BLOCK: usize = 554;

/// The large reference patch's Voice Merge. Every module from it on, and the
/// shared noise source and its filter just before it, gives one voice.
const LARGE_MERGE: u32 = 69;

/// The large reference patch compiles with no feedback loop and nothing
/// skipped. Every output from MIDI Note to the voice's output Amplifier is 8
/// mono voices, every other output is one voice, and its only stereo copies
/// are in the effects after Voice Merge.
#[test]
fn the_large_reference_patch_compiles_to_eight_voices_and_no_loop() {
    let parts = common::load("polysynth-large.ron");
    let report = parts.controller.last_report();
    assert!(report.loops.is_empty(), "no feedback loops: {:?}", report.loops);
    assert!(report.skipped.is_empty(), "nothing skipped: {:?}", report.skipped);
    for module in &report.per_channel {
        assert!(
            module.0 > LARGE_MERGE,
            "stereo copies only after Voice Merge: module {}",
            module.0
        );
    }
    let eight = Width { voices: 8, sides: 1 };
    let modules: Vec<u32> = parts.controller.graph().nodes().map(|(id, _)| id.0).collect();
    assert!(
        (90..=110).contains(&modules.len()),
        "about 100 modules: {}",
        modules.len()
    );
    // Module runs per block, as the benchmark record counts them: a module
    // with a bundle port runs once, any other once per voice of its widest
    // output, and twice that when it runs per side.
    let runs: usize = parts
        .controller
        .graph()
        .nodes()
        .map(|(id, node)| {
            let d = node.descriptor;
            let bundle = d
                .inputs
                .iter()
                .chain(d.outputs)
                .any(|p| p.channels == kudelma_core::Channels::Voices);
            let voices = output_widths(&parts, id.0)
                .iter()
                .map(|(_, w)| w.voices)
                .max()
                .unwrap_or(1);
            let sides = if report.per_channel.contains(&id) { 2 } else { 1 };
            if bundle { 1 } else { voices * sides }
        })
        .sum();
    assert_eq!(runs, LARGE_RUNS_PER_BLOCK, "module runs per block");
    for module in modules {
        for (name, width) in output_widths(&parts, module) {
            if LARGE_VOICE_CHAIN.contains(&module) {
                assert_eq!(width, eight, "module {module} output {name}");
            } else {
                assert_eq!(width.voices, 1, "module {module} output {name}");
            }
        }
    }
}

/// Eight held notes on the large reference patch peak under -1 dBFS, and are
/// loud enough that a silent patch cannot pass.
#[test]
fn eight_held_notes_on_the_large_reference_patch_peak_under_minus_one_dbfs() {
    let peak = eight_held_notes_peak("polysynth-large.ron");
    assert!(peak < MINUS_ONE_DBFS, "8 notes peak at {peak}");
    assert!(peak > 0.25, "8 notes play: peak {peak}");
}

/// In the LFO Phase Spread example, LFO B in voice k of 8 plays the shared
/// free phase plus (k - 1)/8 of a cycle, on every frame of 2 s after the
/// output's fade-in: before any note, while
/// a chord of 8 is held, and after it ends, so the gate in Voice Spread
/// never moves a voice. The phases move at the free rate and stay apart,
/// and host buffers of mixed sizes give the same frames (p1-modules.md, LFO,
/// and the example patch).
#[test]
fn the_phase_spread_example_keeps_each_voice_an_eighth_apart() {
    use crate::common::{self, Note};
    use kudelma_patch::{FlatIds, ModulePath};
    const FRAMES: usize = 96_000;
    const VOICES: usize = 8;
    // The phases are read through Audio Out, so the first 10 ms (480
    // frames) are scaled by output safety's fade-in, which runs in every
    // mode, Off included (output-safety.md, rule 8). It scales every voice
    // by the same gain, so the differences match only from frame 480. The
    // load's 5 ms cable fades end inside it. Twice the fade-in, for margin.
    const SETTLED: usize = 960;
    let notes: [Note; VOICES] = std::array::from_fn(|k| Note {
        note: 60 + k as u8,
        on: 4_800 + 3 * k,
        off: 48_000 + 1_000 * k,
    });
    // Voices `first` and `first + 1` of LFO B's phase, the end of the
    // route, on the left and right of Audio Out.
    let pair = |first: usize, buffers: &[usize]| {
        let mut parts = engine();
        let mut ids = FlatIds::new();
        common::load_patch(&common::patch_path("lfo-phase-spread.ron"))
            .load_with_ids(&mut parts.controller, &mut ids)
            .expect("the example loads");
        let at = |id: u32| ids.get(&ModulePath(vec![id])).expect("module in the example");
        let c = &mut parts.controller;
        c.remove_module(at(12)).unwrap();
        let split = c.add_module(&voice::SPLIT).unwrap();
        c.set(split, param!(voice::SPLIT, "first"), first as f32).unwrap();
        // Module 6 is LFO B, module 13 the Audio Out.
        c.connect_ports(at(6), output!(lfo::LFO, "phase"), split, input!(voice::SPLIT, "in"))
            .unwrap();
        let join = c.add_module(&mix::JOIN).unwrap();
        c.connect_ports(split, output!(voice::SPLIT, "out1"), join, input!(mix::JOIN, "left"))
            .unwrap();
        c.connect_ports(split, output!(voice::SPLIT, "out2"), join, input!(mix::JOIN, "right"))
            .unwrap();
        c.connect_ports(join, output!(mix::JOIN, "out"), at(13), input!(io::AUDIO_OUT, "in"))
            .unwrap();
        c.commit().unwrap();
        common::render_in(&mut parts, FRAMES, buffers, &notes, |_, _| {})
    };
    // Every voice, rendered two at a time.
    let all = |buffers: &[usize]| -> Vec<Vec<f32>> {
        (1..=VOICES)
            .step_by(2)
            .flat_map(|first| {
                let (a, b) = pair(first, buffers);
                [a, b]
            })
            .collect()
    };
    let apart = |a: f32, b: f32, cycles: f32| {
        let d = (b - a - cycles).rem_euclid(1.0);
        d.min(1.0 - d)
    };
    let voices = all(&[512]);
    for frame in SETTLED..FRAMES {
        for (k, voice) in voices.iter().enumerate().skip(1) {
            let off = apart(voices[0][frame], voice[frame], k as f32 / VOICES as f32);
            assert!(off < 1e-5, "frame {frame}, voice {}: {off}", k + 1);
        }
    }
    // A free 0.5 Hz phase: a quarter of a cycle every half second.
    assert!(apart(voices[0][24_000], voices[0][48_000], 0.25) < 1e-4);
    assert!(all(&common::MIXED_BUFFERS) == voices, "host buffers of mixed sizes");
}
