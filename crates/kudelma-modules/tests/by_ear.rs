//! Checks a person once did by ear (issue 643): what a small patch plays,
//! measured in its render. A click is a step far larger than the sound's own
//! slope, a gap is a stretch with no sound, and loudness is the RMS level.
//! These cannot say whether a sound is pleasant, so that stays with a person.

use crate::common::{Note, SAMPLE_RATE, load, render, rms};
use kudelma_analysis::{max_step, peak};
use kudelma_core::{EngineConfig, EngineParts, OutputSafety, create_engine, input, output, param};
use kudelma_modules::voice::ASSIGN;
use kudelma_patch::Patch;
use kudelma_test::{Harness, Signal};

/// Host buffer frames.
const BLOCK: usize = 128;

/// Past the output's own 10 ms fade-in (ADR-0019).
const FADED_IN: usize = 4_800;

/// Each way the output keeps a runaway sound safe.
const MODES: [OutputSafety; 3] = [OutputSafety::Clean, OutputSafety::LowLatency, OutputSafety::Off];

/// An engine that plays the patch `text`.
fn open(text: &str, safety: OutputSafety) -> EngineParts {
    let config = EngineConfig {
        output_safety: safety,
        ..EngineConfig::with_sample_rate(SAMPLE_RATE)
    };
    let mut parts = create_engine(kudelma_modules::registry(), config);
    let patch = Patch::from_ron(text).expect("the patch parses");
    patch.load_into(&mut parts.controller).expect("the patch loads");
    parts
}

/// Both sides of `seconds` of the patch `text`, with output safety off.
fn play(text: &str, seconds: f32) -> (Vec<f32>, Vec<f32>) {
    let frames = (seconds * SAMPLE_RATE) as usize;
    render(&mut open(text, OutputSafety::Off), frames, BLOCK, &[])
}

/// A level in decibels.
fn db(level: f32) -> f32 {
    20.0 * level.log10()
}

/// The quietest 20 ms of `sound`, as RMS: near zero where it has a gap.
fn quietest(sound: &[f32]) -> f32 {
    sound
        .as_chunks::<960>()
        .0
        .iter()
        .map(|part| rms(part))
        .fold(f32::INFINITY, f32::min)
}

/// Four sines of different pitch at half level through a Selector that a
/// Clock steps, with `mode` and `fade` in seconds.
fn selector(mode: &str, fade: f32) -> Vec<f32> {
    let text = format!(
        r#"Patch(version: 1, metadata: Metadata(name: "Selector"), modules: [
    PatchModule(id: 1, kind: "core.osc.oscillator@1", params: {{"tune": 0.0}}),
    PatchModule(id: 2, kind: "core.osc.oscillator@1", params: {{"tune": 4.0}}),
    PatchModule(id: 3, kind: "core.osc.oscillator@1", params: {{"tune": 7.0}}),
    PatchModule(id: 4, kind: "core.osc.oscillator@1", params: {{"tune": 11.0}}),
    PatchModule(id: 5, kind: "core.route.selector@1", params: {{"mode": "{mode}", "count": 4.0, "fade": {fade:?}}}),
    PatchModule(id: 6, kind: "core.clock.clock@2"),
    PatchModule(id: 7, kind: "core.level.amplifier@1", params: {{"gain": 0.5}}),
    PatchModule(id: 8, kind: "core.io.audio-out@1"),
], cables: [
    PatchCable(from: (1, "out"), to: (5, "in1")),
    PatchCable(from: (2, "out"), to: (5, "in2")),
    PatchCable(from: (3, "out"), to: (5, "in3")),
    PatchCable(from: (4, "out"), to: (5, "in4")),
    PatchCable(from: (6, "trigger"), to: (5, "trigger")),
    PatchCable(from: (5, "out"), to: (7, "in")),
    PatchCable(from: (7, "out"), to: (8, "in")),
])"#
    );
    play(&text, 6.0).0.split_off(FADED_IN)
}

/// A Selector that steps through sines has no click at its default fade of
/// 5 ms, in Step and in Random. With a fade of 0 it clicks, as its help says,
/// which also shows that the same run does switch.
#[test]
fn a_selector_clicks_only_without_its_fade() {
    // The highest sine is 11 semitones over middle C. The fade adds the gap
    // between two inputs, at most 1, spread over its 240 frames.
    let highest = 261.63 * 2.0_f32.powf(11.0 / 12.0);
    let slope = 0.5 * std::f32::consts::TAU * highest / SAMPLE_RATE;
    let limit = 1.1 * (slope + 1.0 / 240.0);
    for mode in ["Step", "Random"] {
        let smooth = max_step(&selector(mode, 0.005));
        assert!(smooth <= limit, "{mode} at 5 ms steps by {smooth}, over {limit}");
        let hard = max_step(&selector(mode, 0.0));
        assert!(hard > 5.0 * limit, "{mode} at 0 ms steps by {hard}: no switch is heard");
    }
}

/// A Euclidean Rhythm of 3 hits in 8 steps plays `x..x..x.` with its accent
/// on the first hit, from the bar's phase and from a clock of eighth notes.
#[test]
fn three_hits_in_eight_play_the_same_from_phase_and_clock() {
    // A bar at 120 BPM lasts 2 s.
    let step = (SAMPLE_RATE / 4.0) as usize;
    for (source, cable) in [
        ("Phase", ""),
        ("Clock", r#"PatchCable(from: (2, "trigger"), to: (1, "clock")),"#),
    ] {
        let text = format!(
            r#"Patch(version: 1, metadata: Metadata(name: "3 in 8"), modules: [
    PatchModule(id: 1, kind: "core.gate.euclidean@1", params: {{"source": "{source}", "steps": 8.0, "hits": 3.0, "length": 0.5}}),
    PatchModule(id: 2, kind: "core.clock.clock@2", params: {{"note": "1/8"}}),
    PatchModule(id: 3, kind: "core.mix.stereo-join@1"),
    PatchModule(id: 4, kind: "core.io.audio-out@1"),
], cables: [
    {cable}
    PatchCable(from: (1, "gate"), to: (3, "left")),
    PatchCable(from: (1, "accent"), to: (3, "right")),
    PatchCable(from: (3, "out"), to: (4, "in")),
])"#
        );
        let (gate, accent) = play(&text, 6.0);
        // The second and third rounds, since the output fades in over the
        // first step. The accent is a short trigger, so all of a step counts.
        let heard = |side: &[f32]| -> String {
            let hit = |n: usize| side[n * step..(n + 1) * step].iter().any(|&v| v > 0.5);
            (8..24).map(|n| if hit(n) { 'x' } else { '.' }).collect()
        };
        assert_eq!(heard(&gate), "x..x..x.x..x..x.", "{source}: the hits");
        assert_eq!(heard(&accent), "x.......x.......", "{source}: the accents");
    }
}

/// A saw that reads its phase backward through Phase Mirror is the rising saw
/// upside down, so it sounds as clean: it has the same aliasing.
#[test]
fn a_mirrored_phase_plays_the_saw_upside_down() {
    let saw = |mirror: &str, source: u32| {
        let text = format!(
            r#"Patch(version: 1, metadata: Metadata(name: "Saw"), modules: [
    PatchModule(id: 1, kind: "core.phase.generator@1"),
    {mirror}
    PatchModule(id: 3, kind: "core.osc.oscillator@1", params: {{"shape": "Saw"}}),
    PatchModule(id: 4, kind: "core.level.amplifier@1", params: {{"gain": 0.5}}),
    PatchModule(id: 5, kind: "core.io.audio-out@1"),
], cables: [
    PatchCable(from: ({source}, "phase"), to: (3, "phase")),
    PatchCable(from: (3, "out"), to: (4, "in")),
    PatchCable(from: (4, "out"), to: (5, "in")),
])"#
        );
        text
    };
    let rising = play(&saw("", 1), 1.0).0;
    let mirror = r#"PatchModule(id: 2, kind: "core.phase.mirror@1", params: {"turn": 0.0}),"#;
    let text = saw(mirror, 2).replace(
        "cables: [",
        r#"cables: [
    PatchCable(from: (1, "phase"), to: (2, "phase")),"#,
    );
    let falling = play(&text, 1.0).0;
    assert!(peak(&rising[FADED_IN..]) > 0.4, "the saw plays");
    let left: Vec<f32> = rising.iter().zip(&falling).map(|(a, b)| a + b).collect();
    let most = peak(&left[FADED_IN..]);
    assert!(most < 1e-5, "{most} is left of the two together");
}

/// A feedback loop with a gain of 4 runs away while a note opens it, and goes
/// quiet by itself once the note closes it, in every output safety mode. The
/// patch is not loaded again.
#[test]
fn a_runaway_loop_settles_when_its_gain_falls() {
    const LOOP: &str = r#"Patch(version: 1, metadata: Metadata(name: "Loop"), modules: [
    PatchModule(id: 1, kind: "core.level.depth-offset@1", params: {"offset": 0.01}),
    PatchModule(id: 2, kind: "core.level.depth-offset@1", params: {"depth": 4.0}),
    PatchModule(id: 3, kind: "core.level.amplifier@1"),
    PatchModule(id: 4, kind: "core.io.midi-note@1"),
    PatchModule(id: 5, kind: "core.io.audio-out@1"),
], cables: [
    PatchCable(from: (1, "out"), to: (2, "in")),
    PatchCable(from: (2, "out"), to: (3, "in")),
    PatchCable(from: (4, "gate"), to: (3, "level")),
    PatchCable(from: (3, "out"), to: (1, "in")),
    PatchCable(from: (3, "out"), to: (5, "in")),
])"#;
    let note = Note {
        note: 60,
        on: 4_800,
        off: 48_000,
    };
    for mode in MODES {
        let left = render(&mut open(LOOP, mode), 3 * 48_000, BLOCK, std::slice::from_ref(&note)).0;
        assert!(left.iter().all(|x| x.is_finite()), "{mode:?}");
        let loud = peak(&left[note.on..note.off]);
        assert!(loud > 0.5, "{mode:?}: the loop runs away, {loud}");
        let after = peak(&left[2 * 48_000..]);
        assert!(after < 1e-6, "{mode:?}: {after} a second after the note");
    }
}

/// A select sub-patch whose Member a slow LFO moves goes from one tone to the
/// other and back with no click and no gap: each change is a short crossfade.
#[test]
fn a_modulated_select_crossfades_with_no_click_or_gap() {
    let tone = |name: &str, tune: f32| {
        format!(
            r#""{name}": SubPatch(metadata: Metadata(name: "{name}"), modules: [
        PatchModule(id: 1, kind: "core.osc.oscillator@1", params: {{"tune": {tune:?}}}),
        PatchModule(id: 2, kind: "core.level.amplifier@1", params: {{"gain": 0.2}}),
        PatchModule(id: 3, kind: "core.struct.output@1", label: Some("out")),
    ], cables: [
        PatchCable(from: (1, "out"), to: (2, "in")),
        PatchCable(from: (2, "out"), to: (3, "in")),
    ]),"#
        )
    };
    let text = format!(
        r#"Patch(version: 1, metadata: Metadata(name: "Select"), subpatches: {{
    "both": SubPatch(metadata: Metadata(name: "both"), mode: Select, members: [1, 2], modules: [
        PatchModule(id: 1, kind: "core.struct.subpatch@1", subpatch: Some("low")),
        PatchModule(id: 2, kind: "core.struct.subpatch@1", subpatch: Some("high")),
    ]),
    {low}
    {high}
}}, modules: [
    PatchModule(id: 1, kind: "core.struct.subpatch@1", subpatch: Some("both"), params: {{"member": 1.0}}),
    PatchModule(id: 2, kind: "core.io.audio-out@1"),
    PatchModule(id: 3, kind: "core.mod.lfo@1", params: {{"rate": 0.5}}),
], cables: [PatchCable(from: (1, "out"), to: (2, "in"))],
modulation: [PatchModulation(source: (3, "out"), target: (1, "member"), depth: 1.0)])"#,
        low = tone("low", 0.0),
        high = tone("high", 7.0),
    );
    let sound = play(&text, 8.0).0.split_off(FADED_IN);

    // Both tones are heard, each more than once.
    let pitches: Vec<bool> = sound
        .as_chunks::<9_600>()
        .0
        .iter()
        .filter_map(|part| kudelma_analysis::tone::pitch(part, SAMPLE_RATE.into(), 100.0, 1_000.0))
        .map(|pitch| pitch.hz > 320.0)
        .collect();
    let changes = pitches.windows(2).filter(|pair| pair[0] != pair[1]).count();
    assert!(changes >= 4, "the tone changes {changes} times: {pitches:?}");

    // Two sines of 0.2 fading into each other over 10 ms: their slopes, and
    // the gains' own change over 480 frames.
    let slope = |hz: f32| 0.2 * std::f32::consts::TAU * hz / SAMPLE_RATE;
    let limit = slope(261.63) + slope(392.0) + 0.4 * std::f32::consts::FRAC_PI_2 / 480.0;
    let step = max_step(&sound);
    assert!(step <= limit, "a step of {step}, over {limit}");

    let steady = 0.2 * std::f32::consts::FRAC_1_SQRT_2;
    let least = quietest(&sound);
    assert!(least > 0.6 * steady, "a gap at {least}, against {steady}");
}

/// A stack of detuned saws with Stereo spread is as loud with 4 and 8 copies
/// as with 1, and gets wide: the two sides differ. With the spread off, both
/// sides are the same again, so the sound is in the centre.
#[test]
fn a_spread_stack_gets_wider_and_not_louder() {
    let stack = |copies: u32, spread: bool| {
        let text = format!(
            r#"Patch(version: 1, metadata: Metadata(name: "Stack"), subpatches: {{
    "voice": SubPatch(metadata: Metadata(name: "voice"), mode: Stack, copies: {copies}, spread: {{"tune": 0.004}}, stereo_spread: {spread}, modules: [
        PatchModule(id: 1, kind: "core.osc.oscillator@1", params: {{"shape": "Saw"}}),
        PatchModule(id: 2, kind: "core.level.amplifier@1", params: {{"gain": 0.2}}),
        PatchModule(id: 3, kind: "core.struct.output@1", label: Some("out")),
    ], cables: [
        PatchCable(from: (1, "out"), to: (2, "in")),
        PatchCable(from: (2, "out"), to: (3, "in")),
    ], exposed: [Exposed(name: "tune", module: 1, param: "tune")]),
}}, modules: [
    PatchModule(id: 1, kind: "core.struct.subpatch@1", subpatch: Some("voice")),
    PatchModule(id: 2, kind: "core.io.audio-out@1"),
], cables: [PatchCable(from: (1, "out"), to: (2, "in"))])"#
        );
        // Long enough for the detuned copies to beat against each other.
        let (mut left, mut right) = play(&text, 20.0);
        (left.split_off(FADED_IN), right.split_off(FADED_IN))
    };
    // Both sides together, so a sound that only moves is not louder.
    let level = |(left, right): &(Vec<f32>, Vec<f32>)| db((rms(left).powi(2) + rms(right).powi(2)).sqrt());
    // How alike the two sides are: 1 in the centre.
    let alike = |(left, right): &(Vec<f32>, Vec<f32>)| {
        let both: f64 = left.iter().zip(right).map(|(&l, &r)| f64::from(l) * f64::from(r)).sum();
        both / (left.len() as f64 * f64::from(rms(left)) * f64::from(rms(right)))
    };
    let one = level(&stack(1, true));
    for copies in [4, 8] {
        let wide = stack(copies, true);
        let louder = level(&wide) - one;
        assert!(louder.abs() < 1.0, "{copies} copies are {louder} dB from one");
        assert!(alike(&wide) < 0.8, "{copies} copies are wide: {}", alike(&wide));
        let (left, right) = stack(copies, false);
        assert_eq!(left, right, "{copies} copies in the centre");
    }
}

/// On the large patch, a ninth note over eight held ones takes a voice with no
/// click: nothing steps more than while the eight sound. Every module of the
/// patch runs, so this hears a click from any of them.
#[test]
fn a_ninth_note_on_the_large_patch_does_not_click() {
    const NINTH: usize = 72_000;
    let frames = 96_000;
    let chord = [45, 52, 57, 60, 64, 67, 71, 74, 79];
    let notes: Vec<Note> = chord
        .iter()
        .enumerate()
        .map(|(n, &note)| Note {
            note,
            on: if n < 8 { 100 } else { NINTH },
            off: frames,
        })
        .collect();
    let with = render(&mut load("polysynth-large.ron"), frames, BLOCK, &notes).0;
    let without = render(&mut load("polysynth-large.ron"), frames, BLOCK, &notes[..8]).0;
    assert_eq!(with[..NINTH], without[..NINTH], "the same until the ninth note");
    assert_ne!(with, without, "the ninth note is heard");
    assert!(peak(&with[NINTH - 9_600..NINTH]) > 0.05, "the chord sounds");
    let steady = max_step(&with[NINTH - 24_000..NINTH]);
    let across = max_step(&with[NINTH - 1..NINTH + 9_600]);
    assert!(across <= 1.5 * steady, "a step of {across}, against {steady} before");
}

/// Changing a Voice Assigner's Mode while a chord is held changes nothing that
/// sounds: every voice keeps its gate and its pitch, so there is no click.
#[test]
fn a_new_assigner_mode_leaves_held_notes_alone() {
    const VOICES: usize = 4;
    let held = |change: bool| {
        let harness = Harness::new(&ASSIGN)
            .frames(9_600)
            .param(param!(ASSIGN, "voices"), VOICES as f32)
            .bundle_input(
                input!(ASSIGN, "pitch"),
                (0..VOICES).map(|v| Signal::constant(v as f32 * 0.02)).collect(),
            )
            .bundle_input(
                input!(ASSIGN, "gate"),
                (0..VOICES).map(|_| Signal::constant(1.0)).collect(),
            );
        let mode = param!(ASSIGN, "mode");
        if change {
            harness.param_at(0.05, mode, 1.0).param_at(0.1, mode, 0.0).render()
        } else {
            harness.render()
        }
    };
    let (still, moved) = (held(false), held(true));
    for voice in 0..VOICES {
        for port in [output!(ASSIGN, "gate"), output!(ASSIGN, "pitch")] {
            let expected = still.voice_output(port, voice, 0);
            assert_eq!(moved.voice_output(port, voice, 0), expected, "voice {voice}");
        }
        let gate = moved.voice_output(output!(ASSIGN, "gate"), voice, 0);
        assert!(gate[10..].iter().all(|&g| g == 1.0), "voice {voice} sounds throughout");
    }
}
