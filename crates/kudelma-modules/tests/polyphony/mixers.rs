//! Mixers that add voices (polyphony.md, rule 18): a one-voice sound beside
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
