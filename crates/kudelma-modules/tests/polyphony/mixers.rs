//! Mixers that add voices (polyphony.md, rule 31): a one-voice sound beside
//! an instrument with several voices keeps its level, and a synth whose
//! voices stay apart after the mixer keeps them.

use super::*;
use kudelma_core::{Controller, InputKey, InputRef, ModuleRole, OutputKey, input_index};

/// The value of the one-voice sound in these tests.
const DRUM: f32 = 0.2;
/// The voices of the instrument in these tests, and their sum.
const VOICES: u16 = 4;
/// What the four voices add up to: 0.01, 0.02, 0.03, and 0.04.
const HARP: f32 = 0.1;

/// The bundle source's output.
const SOURCE_OUT: OutputKey = output!(test_modules::VOICES, "out");
/// The Mixer's first two inputs and its output.
const IN1: InputKey = input!(mix::MIXER, "in1");
const IN2: InputKey = input!(mix::MIXER, "in2");
const MIX_OUT: OutputKey = output!(mix::MIXER, "out");
/// The Amplifier's ports.
const AMP_IN: InputKey = input!(level::AMP, "in");
const AMP_LEVEL: InputKey = input!(level::AMP, "level");
const AMP_OUT: OutputKey = output!(level::AMP, "out");

/// A source of `voices` voices, the first at `value` and each 0.01 above
/// the last.
fn source(c: &mut Controller, voices: u16, value: f32) -> ModuleId {
    let id = c.add_module(&test_modules::VOICES).unwrap();
    c.set(id, param!(test_modules::VOICES, "voices"), f32::from(voices))
        .unwrap();
    c.set(id, param!(test_modules::VOICES, "value"), value).unwrap();
    id
}

/// An Audio Out that plays `key` of `from`.
fn play(c: &mut Controller, from: ModuleId, key: OutputKey) {
    let out = c.add_module(&io::AUDIO_OUT).unwrap();
    c.connect_ports(from, key, out, input!(io::AUDIO_OUT, "in")).unwrap();
}

/// A Mixer with the four-voice instrument and the one-voice sound in it.
fn mixed(c: &mut Controller) -> ModuleId {
    let (harp, drum) = (source(c, VOICES, 0.01), source(c, 1, DRUM));
    let mixer = c.add_module(&mix::MIXER).unwrap();
    c.connect_ports(harp, SOURCE_OUT, mixer, IN1).unwrap();
    c.connect_ports(drum, SOURCE_OUT, mixer, IN2).unwrap();
    mixer
}

/// The voices the output `key` of `module` carries.
fn voices(parts: &EngineParts, module: ModuleId, key: OutputKey) -> usize {
    let port = parts.controller.output(module, key).unwrap();
    parts.controller.last_report().width(port).voices
}

/// Checks that every sample of a steady buffer is `want`, to rounding.
#[track_caller]
fn plays(parts: &mut EngineParts, want: f32) {
    let out = render(parts);
    assert!(
        out.iter().all(|value| (value - want).abs() < 1e-5),
        "{} is {want}",
        out[0]
    );
}

/// The found case: a drum beside a harp plays once, however many voices the
/// harp has, and every voice of the harp is heard.
#[test]
fn a_one_voice_sound_plays_once_beside_several_voices() {
    for count in [1, 2, 4, 8] {
        let mut parts = engine();
        let c = &mut parts.controller;
        let (harp, drum) = (source(c, count, 0.01), source(c, 1, DRUM));
        let mixer = c.add_module(&mix::MIXER).unwrap();
        c.connect_ports(harp, SOURCE_OUT, mixer, IN1).unwrap();
        c.connect_ports(drum, SOURCE_OUT, mixer, IN2).unwrap();
        play(c, mixer, MIX_OUT);
        c.commit().unwrap();
        let harp = (1..=count).map(|voice| f32::from(voice) * 0.01).sum::<f32>();
        plays(&mut parts, harp + DRUM);
        assert_eq!(voices(&parts, mixer, MIX_OUT), 1, "{count} voices");
    }
}

/// The level of a strip scales all the voices it adds.
#[test]
fn a_strip_level_scales_every_voice_it_adds() {
    let mut parts = engine();
    let c = &mut parts.controller;
    let mixer = mixed(c);
    play(c, mixer, MIX_OUT);
    c.set(mixer, param!(mix::MIXER, "level1"), 0.5).unwrap();
    c.commit().unwrap();
    for _ in 0..4 {
        render(&mut parts);
    }
    plays(&mut parts, HARP * 0.5 + DRUM);
}

/// The Stereo Mixer adds voices too, and both sides of a stereo instrument.
/// A centred mono input is 3 dB down on each side (p1-modules.md).
#[test]
fn the_stereo_mixer_adds_voices_on_both_sides() {
    let mut parts = engine();
    let c = &mut parts.controller;
    let (harp, drum) = (source(c, VOICES, 0.01), source(c, 1, DRUM));
    let (first, second) = (
        c.add_module(&mix::STEREO_MIXER).unwrap(),
        c.add_module(&mix::STEREO_MIXER).unwrap(),
    );
    let (in1, in2) = (input!(mix::STEREO_MIXER, "in1"), input!(mix::STEREO_MIXER, "in2"));
    let out = output!(mix::STEREO_MIXER, "out");
    // The first makes four stereo voices, which the second adds.
    c.connect_ports(harp, SOURCE_OUT, first, in1).unwrap();
    c.connect_ports(first, out, second, in1).unwrap();
    c.connect_ports(drum, SOURCE_OUT, second, in2).unwrap();
    play(c, second, out);
    c.set(first, param!(mix::STEREO_MIXER, "pan1"), -1.0).unwrap();
    c.commit().unwrap();
    assert_eq!(voices(&parts, first, out), 4, "one cable keeps its voices");
    assert_eq!(voices(&parts, second, out), 1);
    let (mut left, mut right) = ([0.0; 512], [0.0; 512]);
    for _ in 0..8 {
        parts.engine.process(&mut left, &mut right);
    }
    let drum = DRUM * std::f32::consts::FRAC_1_SQRT_2;
    assert!((left[511] - (HARP + drum)).abs() < 1e-5, "left {}", left[511]);
    assert!((right[511] - drum).abs() < 1e-5, "right {}", right[511]);
}

/// A Mixer that runs once per side still adds the voices on each side.
#[test]
fn a_mixer_copied_per_side_adds_the_voices_of_each_side() {
    let mut parts = engine();
    let c = &mut parts.controller;
    let (harp, drum) = (source(c, VOICES, 0.01), source(c, 1, DRUM));
    let stereo = c.add_module(&mix::STEREO_MIXER).unwrap();
    let mixer = c.add_module(&mix::MIXER).unwrap();
    let stereo_out = output!(mix::STEREO_MIXER, "out");
    c.connect_ports(harp, SOURCE_OUT, stereo, input!(mix::STEREO_MIXER, "in1"))
        .unwrap();
    c.connect_ports(stereo, stereo_out, mixer, IN1).unwrap();
    c.connect_ports(drum, SOURCE_OUT, mixer, IN2).unwrap();
    play(c, mixer, MIX_OUT);
    c.set(stereo, param!(mix::STEREO_MIXER, "pan1"), -1.0).unwrap();
    c.commit().unwrap();
    let (mut left, mut right) = ([0.0; 512], [0.0; 512]);
    for _ in 0..8 {
        parts.engine.process(&mut left, &mut right);
    }
    assert!((left[511] - (HARP + DRUM)).abs() < 1e-5, "left {}", left[511]);
    assert!((right[511] - DRUM).abs() < 1e-5, "right {}", right[511]);
}

/// Inputs with several voices each stay apart, also when one is narrower.
#[test]
fn inputs_that_all_have_several_voices_stay_apart() {
    let mut parts = engine();
    let c = &mut parts.controller;
    let (first, second) = (source(c, 4, 0.01), source(c, 2, 0.1));
    let mixer = c.add_module(&mix::MIXER).unwrap();
    c.connect_ports(first, SOURCE_OUT, mixer, IN1).unwrap();
    c.connect_ports(second, SOURCE_OUT, mixer, IN2).unwrap();
    play(c, mixer, MIX_OUT);
    c.commit().unwrap();
    assert_eq!(voices(&parts, mixer, MIX_OUT), 4);
    plays(&mut parts, HARP + 0.1 + 0.11);
}

/// One noise shared by a synth's notes: an amplifier further on has a level
/// for each voice, so each voice keeps its own mix.
#[test]
fn a_later_module_with_its_own_voices_keeps_them_apart() {
    let mut parts = engine();
    let c = &mut parts.controller;
    let mixer = mixed(c);
    let between = c.add_module(&level::AMP).unwrap();
    let amp = c.add_module(&level::AMP).unwrap();
    let levels = source(c, VOICES, 0.5);
    c.connect_ports(mixer, MIX_OUT, between, AMP_IN).unwrap();
    c.connect_ports(between, AMP_OUT, amp, AMP_IN).unwrap();
    c.connect_ports(levels, SOURCE_OUT, amp, AMP_LEVEL).unwrap();
    play(c, amp, AMP_OUT);
    c.commit().unwrap();
    assert_eq!(voices(&parts, mixer, MIX_OUT), 4);
    let want = (0..4)
        .map(|v| f32::from(v as u8))
        .map(|v| (0.01 + v * 0.01 + DRUM) * (0.5 + v * 0.01));
    plays(&mut parts, want.sum());
}

/// An assignment from several voices, on the mixer or after it, gives each
/// copy its own value, so the voices stay apart.
#[test]
fn an_assignment_from_several_voices_keeps_them_apart() {
    for on_the_mixer in [true, false] {
        let mut parts = engine();
        let c = &mut parts.controller;
        let mixer = mixed(c);
        let scale = c.add_module(&level::SCALE).unwrap();
        let levels = source(c, VOICES, 0.0);
        c.connect_ports(mixer, MIX_OUT, scale, input!(level::SCALE, "in"))
            .unwrap();
        play(c, scale, output!(level::SCALE, "out"));
        let from = c.output(levels, SOURCE_OUT).unwrap();
        let (module, index) = if on_the_mixer {
            (mixer, param_index!(mix::MIXER, "level1"))
        } else {
            (scale, param_index!(level::SCALE, "depth"))
        };
        c.add_assignment(from, module, index, 0.5).unwrap();
        c.commit().unwrap();
        assert_eq!(voices(&parts, mixer, MIX_OUT), 4, "on the mixer: {on_the_mixer}");
    }
}

/// A module that reads every voice itself gets every voice.
#[test]
fn a_voice_merge_after_the_mixer_gets_every_voice() {
    let mut parts = engine();
    let c = &mut parts.controller;
    let mixer = mixed(c);
    let merge = c.add_module(&voice::MERGE).unwrap();
    c.connect_ports(mixer, MIX_OUT, merge, input!(voice::MERGE, "in"))
        .unwrap();
    play(c, merge, output!(voice::MERGE, "out"));
    c.commit().unwrap();
    assert_eq!(voices(&parts, mixer, MIX_OUT), 4);
}

/// Two mixers in a row: the second has another instrument in it, which does
/// not keep the voices of the first apart. Every sound plays once.
#[test]
fn mixers_in_a_row_all_add_their_voices() {
    let mut parts = engine();
    let c = &mut parts.controller;
    let first = mixed(c);
    let other = source(c, VOICES, 0.01);
    let second = c.add_module(&mix::MIXER).unwrap();
    c.connect_ports(first, MIX_OUT, second, IN1).unwrap();
    c.connect_ports(other, SOURCE_OUT, second, IN2).unwrap();
    play(c, second, MIX_OUT);
    c.commit().unwrap();
    assert_eq!(
        (voices(&parts, first, MIX_OUT), voices(&parts, second, MIX_OUT)),
        (1, 1)
    );
    plays(&mut parts, HARP + DRUM + HARP);
}

/// A loop round a mixer follows it: with only the instrument it keeps four
/// voices, and with a drum it has one. In a loop the mixer runs one sample
/// at a time, and adds the voices there too.
#[test]
fn a_feedback_loop_follows_its_mixer() {
    for with_drum in [false, true] {
        let mut parts = engine();
        let c = &mut parts.controller;
        let harp = source(c, VOICES, 0.01);
        let mixer = c.add_module(&mix::MIXER).unwrap();
        let half = c.add_module(&level::SCALE).unwrap();
        c.set(half, param!(level::SCALE, "depth"), 0.5).unwrap();
        c.connect_ports(harp, SOURCE_OUT, mixer, IN1).unwrap();
        c.connect_ports(mixer, MIX_OUT, half, input!(level::SCALE, "in"))
            .unwrap();
        c.connect_ports(half, output!(level::SCALE, "out"), mixer, IN2).unwrap();
        let mut want = HARP;
        if with_drum {
            let drum = source(c, 1, DRUM);
            c.connect_ports(drum, SOURCE_OUT, mixer, input!(mix::MIXER, "in3"))
                .unwrap();
            want += DRUM;
        }
        play(c, mixer, MIX_OUT);
        c.commit().unwrap();
        assert_eq!(voices(&parts, mixer, MIX_OUT), if with_drum { 1 } else { 4 });
        // Half of the output comes back, so it settles at twice the input.
        plays(&mut parts, want * 2.0);
    }
}

/// Plugging the drum in while the instrument plays joins its voices with no
/// jump: the sound already there goes on, and the drum fades in.
#[test]
fn plugging_in_a_one_voice_sound_makes_no_jump() {
    let mut parts = engine();
    let c = &mut parts.controller;
    let (harp, drum) = (source(c, VOICES, 0.01), source(c, 1, DRUM));
    let mixer = c.add_module(&mix::MIXER).unwrap();
    c.connect_ports(harp, SOURCE_OUT, mixer, IN1).unwrap();
    play(c, mixer, MIX_OUT);
    c.commit().unwrap();
    plays(&mut parts, HARP);
    let mut last = HARP;
    for plugged in [true, false] {
        let c = &mut parts.controller;
        if plugged {
            c.connect_ports(drum, SOURCE_OUT, mixer, IN2).unwrap();
        } else {
            let port = input_index!(mix::MIXER, "in2");
            c.disconnect(InputRef { module: mixer, port }).unwrap();
        }
        c.commit().unwrap();
        let (mut left, mut right) = ([0.0; 512], [0.0; 512]);
        for _ in 0..3 {
            parts.engine.process(&mut left, &mut right);
            for value in left {
                // The fade is 5 ms, so one step is at most a few hundredths
                // of the drum. A lost or doubled voice would be 0.01 or more.
                assert!((value - last).abs() < 0.005, "{last} to {value}, plugged in: {plugged}");
                last = value;
            }
        }
        assert!((last - if plugged { HARP + DRUM } else { HARP }).abs() < 1e-5);
    }
}

/// Frames of a comparison of moving sounds.
const FRAMES: usize = 4_096;

/// Four oscillators, a third or so apart, mixed with one of another pitch.
/// With `merged`, a Voice Merge adds the four before the Mixer, as a player
/// would by hand. With `in_loop`, half of the mix comes back into it.
/// Returns the left side, played `block` frames at a time.
fn moving(merged: bool, in_loop: bool, block: usize) -> Vec<f32> {
    let mut parts = engine();
    let c = &mut parts.controller;
    let (pitches, note) = (source(c, VOICES, 0.01), source(c, 1, -0.07));
    let (chord, drum) = (
        c.add_module(&osc::OSCILLATOR).unwrap(),
        c.add_module(&osc::OSCILLATOR).unwrap(),
    );
    let mixer = c.add_module(&mix::MIXER).unwrap();
    let pitch = input!(osc::OSCILLATOR, "pitch");
    c.connect_ports(pitches, SOURCE_OUT, chord, pitch).unwrap();
    c.connect_ports(note, SOURCE_OUT, drum, pitch).unwrap();
    if merged {
        let merge = c.add_module(&voice::MERGE).unwrap();
        c.connect_ports(chord, OSC_OUT, merge, input!(voice::MERGE, "in"))
            .unwrap();
        c.connect_ports(merge, output!(voice::MERGE, "out"), mixer, IN1)
            .unwrap();
    } else {
        c.connect_ports(chord, OSC_OUT, mixer, IN1).unwrap();
    }
    c.connect_ports(drum, OSC_OUT, mixer, IN2).unwrap();
    if in_loop {
        let half = c.add_module(&level::SCALE).unwrap();
        c.set(half, param!(level::SCALE, "depth"), 0.5).unwrap();
        c.connect_ports(mixer, MIX_OUT, half, input!(level::SCALE, "in"))
            .unwrap();
        c.connect_ports(half, output!(level::SCALE, "out"), mixer, input!(mix::MIXER, "in3"))
            .unwrap();
    }
    play(c, mixer, MIX_OUT);
    c.commit().unwrap();
    assert_eq!(voices(&parts, mixer, MIX_OUT), 1);
    let (mut left, mut right) = (vec![0.0; FRAMES], vec![0.0; FRAMES]);
    for (left, right) in left.chunks_mut(block).zip(right.chunks_mut(block)) {
        parts.engine.process(left, right);
    }
    left
}

/// Moving sounds are added on their own frame: the mix is what a Voice Merge
/// before the Mixer gives, and the same at every block size, also in a loop.
#[test]
fn moving_voices_add_on_their_own_frame_at_every_block_size() {
    for in_loop in [false, true] {
        let mix = moving(false, in_loop, 512);
        assert!(mix.iter().any(|value| value.abs() > 0.5), "it plays");
        for block in [1, 77] {
            assert!(mix == moving(false, in_loop, block), "block {block}, loop {in_loop}");
        }
        for (frame, (ours, by_hand)) in mix.iter().zip(moving(true, in_loop, 512)).enumerate() {
            assert!(
                (ours - by_hand).abs() < 1e-5,
                "frame {frame}: {ours} is {by_hand}, loop {in_loop}"
            );
        }
    }
}

/// The built-in String model and Synth voice, played by four voices, keep
/// every mixer inside them per voice: a chord is four strings and not one.
#[test]
fn the_built_in_instruments_keep_their_voices_apart() {
    for name in ["string-model.ron", "synth-voice.ron"] {
        let mut patch = common::load_patch(&common::patch_path(name));
        let mut sources = 0;
        for module in &mut patch.modules {
            if module.kind.starts_with(midi::NOTE_IN.id) {
                module.params.insert("voices".into(), 4.0.into());
                sources += 1;
            }
        }
        assert!(sources > 0, "{name} has a MIDI Note");
        let mut parts = engine();
        patch.load_into(&mut parts.controller).unwrap();
        let mixers: Vec<ModuleId> = parts
            .controller
            .graph()
            .nodes()
            .filter(|(_, node)| node.descriptor.id == mix::MIXER.id)
            .map(|(id, _)| id)
            .collect();
        assert!(!mixers.is_empty(), "{name} has a Mixer");
        for mixer in mixers {
            assert_eq!(voices(&parts, mixer, MIX_OUT), 4, "{name}, module {}", mixer.0);
        }
    }
}

/// Only the two mixers add voices: Add and Crossfade often carry pitch and
/// control signals, and keep a copy for each voice.
#[test]
fn only_the_two_mixers_add_voices() {
    let mut registry = Registry::new();
    register_all(&mut registry).unwrap();
    let ids: Vec<&str> = registry
        .iter()
        .filter(|descriptor| matches!(descriptor.role, ModuleRole::Mixer(_)))
        .map(|descriptor| descriptor.id)
        .collect();
    assert_eq!(ids, [mix::MIXER.id, mix::STEREO_MIXER.id]);
}
