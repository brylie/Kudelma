//! Mixers that add voices (polyphony.md, rule 31): a one-voice sound beside
//! an instrument with several voices keeps its level, and a synth whose
//! voices stay apart after the mixer keeps them.

use super::*;
use kudelma_core::{Controller, InputKey, ModuleDescriptor, ModuleRole, OutputKey};
use kudelma_modules::structure::modes;
use std::collections::BTreeSet;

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

/// Plays three blocks and checks that the output goes from `last` to `want`
/// with no jump and without leaving the two. Returns where it ends.
#[track_caller]
fn glides(parts: &mut EngineParts, mut last: f32, want: f32, what: &str) -> f32 {
    let (low, high) = (last.min(want) - 1e-4, last.max(want) + 1e-4);
    let (mut left, mut right) = ([0.0; 512], [0.0; 512]);
    for _ in 0..3 {
        parts.engine.process(&mut left, &mut right);
        for value in left {
            // The fade is 5 ms, so one step is at most a few hundredths of
            // the change. A lost or doubled voice would be 0.01 or more.
            assert!((value - last).abs() < 0.005, "{what}: {last} to {value}");
            assert!((low..high).contains(&value), "{what}: {value} is from {low} to {high}");
            last = value;
        }
    }
    assert!((last - want).abs() < 1e-5, "{what}: {last} is {want}");
    last
}

/// Plugging the drum in while the instrument plays joins its voices with no
/// jump: the sound already there goes on, and the drum fades in. The same
/// holds for a blend of two sounds.
#[test]
fn plugging_in_a_one_voice_sound_makes_no_jump() {
    let mixer = Blend {
        module: &mix::MIXER,
        a: IN1,
        b: IN2,
        out: MIX_OUT,
        gain: 1.0,
    };
    for Blend {
        module,
        a,
        b,
        out,
        gain,
    } in [mixer].into_iter().chain(BLENDS)
    {
        let mut parts = engine();
        let c = &mut parts.controller;
        let (harp, drum) = (source(c, VOICES, 0.01), source(c, 1, DRUM));
        let (harp, drum) = (as_sound(c, harp), as_sound(c, drum));
        let blend = c.add_module(module).unwrap();
        c.connect_ports(harp, AMP_OUT, blend, a).unwrap();
        play(c, blend, out);
        c.commit().unwrap();
        plays(&mut parts, HARP * gain);
        let mut last = HARP * gain;
        for plugged in [true, false] {
            let c = &mut parts.controller;
            if plugged {
                c.connect_ports(drum, AMP_OUT, blend, b).unwrap();
            } else {
                let port = c.input(blend, b).unwrap();
                c.disconnect(port).unwrap();
            }
            c.commit().unwrap();
            let want = if plugged { HARP + DRUM } else { HARP };
            last = glides(
                &mut parts,
                last,
                want * gain,
                &format!("{}, plugged in: {plugged}", module.name),
            );
        }
    }
}

/// A drum's cable in place of a second instrument makes the mixer start
/// adding. Every voice of the instrument that leaves fades out, not only its
/// first, on both sides of a Stereo Mixer too.
#[test]
fn a_one_voice_sound_in_place_of_an_instrument_makes_no_jump() {
    let stereo = [input!(mix::STEREO_MIXER, "in1"), input!(mix::STEREO_MIXER, "in2")];
    let out = output!(mix::STEREO_MIXER, "out");
    // A centred mono input is 3 dB down on each side (p1-modules.md).
    let side = std::f32::consts::FRAC_1_SQRT_2;
    for (module, [a, b], out, gain) in [
        (&mix::MIXER, [IN1, IN2], MIX_OUT, 1.0),
        (&mix::STEREO_MIXER, stereo, out, side),
    ] {
        let mut parts = engine();
        let c = &mut parts.controller;
        let (harp, flutes, drum) = (source(c, VOICES, 0.01), source(c, VOICES, 0.05), source(c, 1, DRUM));
        let mixer = c.add_module(module).unwrap();
        c.connect_ports(harp, SOURCE_OUT, mixer, a).unwrap();
        c.connect_ports(flutes, SOURCE_OUT, mixer, b).unwrap();
        play(c, mixer, out);
        c.commit().unwrap();
        // The flutes play 0.05, 0.06, 0.07, and 0.08.
        let both = (HARP + 0.26) * gain;
        plays(&mut parts, both);
        let c = &mut parts.controller;
        c.connect_ports(drum, SOURCE_OUT, mixer, b).unwrap();
        c.commit().unwrap();
        assert_eq!(voices(&parts, mixer, out), 1);
        glides(&mut parts, both, (HARP + DRUM) * gain, module.name);
    }
}

/// A control cable in place of the drum gives a blend its copies back, and
/// the drum's cable takes them away. The instrument goes on through both.
#[test]
fn a_blend_that_stops_or_starts_adding_makes_no_jump() {
    for control in [0.0, DRUM] {
        for Blend {
            module,
            a,
            b,
            out,
            gain,
        } in BLENDS
        {
            let mut parts = engine();
            let c = &mut parts.controller;
            let (harp, drum) = (source(c, VOICES, 0.01), source(c, 1, DRUM));
            let (harp, drum, lfo) = (as_sound(c, harp), as_sound(c, drum), source(c, 1, control));
            let blend = c.add_module(module).unwrap();
            c.connect_ports(harp, AMP_OUT, blend, a).unwrap();
            c.connect_ports(drum, AMP_OUT, blend, b).unwrap();
            play(c, blend, out);
            c.commit().unwrap();
            let once = (HARP + DRUM) * gain;
            plays(&mut parts, once);
            let mut last = once;
            for (from, key, copies, want) in [
                (lfo, SOURCE_OUT, 4, (HARP + 4.0 * control) * gain),
                (drum, AMP_OUT, 1, once),
            ] {
                let c = &mut parts.controller;
                c.connect_ports(from, key, blend, b).unwrap();
                c.commit().unwrap();
                assert_eq!(voices(&parts, blend, out), copies);
                let what = format!("{} to {copies} voices, control {control}", module.name);
                last = glides(&mut parts, last, want, &what);
            }
        }
    }
}

/// Two edits before one block: a second control cable, and then the drum. The
/// middle schedule never plays, and every copy's share of the first control
/// still fades out (live-patching.md, rule 9).
#[test]
fn two_edits_before_a_block_keep_every_voice_s_share() {
    for Blend {
        module,
        a,
        b,
        out,
        gain,
    } in BLENDS
    {
        let mut parts = engine();
        let c = &mut parts.controller;
        let (harp, drum) = (source(c, VOICES, 0.01), source(c, 1, DRUM));
        let (harp, drum) = (as_sound(c, harp), as_sound(c, drum));
        let (first, second) = (source(c, 1, 0.02), source(c, 1, 0.07));
        let blend = c.add_module(module).unwrap();
        c.connect_ports(harp, AMP_OUT, blend, a).unwrap();
        c.connect_ports(first, SOURCE_OUT, blend, b).unwrap();
        play(c, blend, out);
        c.commit().unwrap();
        let before = (HARP + 4.0 * 0.02) * gain;
        plays(&mut parts, before);
        let c = &mut parts.controller;
        c.connect_ports(second, SOURCE_OUT, blend, b).unwrap();
        c.commit().unwrap();
        c.connect_ports(drum, AMP_OUT, blend, b).unwrap();
        c.commit().unwrap();
        assert_eq!(voices(&parts, blend, out), 1);
        glides(&mut parts, before, (HARP + DRUM) * gain, module.name);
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

/// The two mixers always add voices. Add, Crossfade, and the Sum of a layer
/// do so only between sounds, since they often carry pitch and control.
#[test]
fn these_modules_can_add_voices() {
    let mut registry = Registry::new();
    register_all(&mut registry).unwrap();
    let with = |wanted: fn(&ModuleRole) -> bool| -> BTreeSet<&str> {
        let found = registry.iter().filter(|descriptor| wanted(&descriptor.role));
        found.map(|descriptor| descriptor.id).collect()
    };
    let mixers = with(|role| matches!(role, ModuleRole::Mixer(_)));
    assert_eq!(mixers, BTreeSet::from([mix::MIXER.id, mix::STEREO_MIXER.id]));
    let blends = with(|role| matches!(role, ModuleRole::Blend(_)));
    assert_eq!(blends, BTreeSet::from([math::ADD.id, mix::CROSSFADE.id, modes::SUM.id]));
}

/// The ports of a module that blends two signals, for the tests below.
struct Blend {
    module: &'static ModuleDescriptor,
    a: InputKey,
    b: InputKey,
    out: OutputKey,
    /// How much of each input it plays with its parameters at their defaults.
    gain: f32,
}

/// Add, Crossfade, and the Sum that a layered sub-patch gets.
const BLENDS: [Blend; 3] = [
    Blend {
        module: &math::ADD,
        a: input!(math::ADD, "a"),
        b: input!(math::ADD, "b"),
        out: output!(math::ADD, "out"),
        gain: 1.0,
    },
    Blend {
        module: &mix::CROSSFADE,
        a: input!(mix::CROSSFADE, "a"),
        b: input!(mix::CROSSFADE, "b"),
        out: output!(mix::CROSSFADE, "out"),
        gain: 0.5,
    },
    Blend {
        module: &modes::SUM,
        a: input!(modes::SUM, "in1"),
        b: input!(modes::SUM, "in2"),
        out: output!(modes::SUM, "out"),
        gain: 1.0,
    },
];

/// Passes `from` through an Amplifier, whose output is a sound.
fn as_sound(c: &mut Controller, from: ModuleId) -> ModuleId {
    let amp = c.add_module(&level::AMP).unwrap();
    c.connect_ports(from, SOURCE_OUT, amp, AMP_IN).unwrap();
    amp
}

/// A drum beside a harp plays once through each blend, and through an Add
/// after it, whose input says nothing of what it carries.
#[test]
fn a_blend_of_sounds_adds_their_voices() {
    for Blend {
        module,
        a,
        b,
        out,
        gain,
    } in BLENDS
    {
        let mut parts = engine();
        let c = &mut parts.controller;
        let (harp, drum) = (source(c, VOICES, 0.01), source(c, 1, DRUM));
        let (harp, drum) = (as_sound(c, harp), as_sound(c, drum));
        let blend = c.add_module(module).unwrap();
        c.connect_ports(harp, AMP_OUT, blend, a).unwrap();
        c.connect_ports(drum, AMP_OUT, blend, b).unwrap();
        // The harp again, beside the one voice of the blend.
        let add = c.add_module(&math::ADD).unwrap();
        c.connect_ports(blend, out, add, input!(math::ADD, "a")).unwrap();
        c.connect_ports(harp, AMP_OUT, add, input!(math::ADD, "b")).unwrap();
        play(c, add, output!(math::ADD, "out"));
        c.commit().unwrap();
        let name = module.name;
        assert_eq!(voices(&parts, blend, out), 1, "{name}");
        assert_eq!(voices(&parts, add, output!(math::ADD, "out")), 1, "{name}");
        for _ in 0..4 {
            render(&mut parts);
        }
        plays(&mut parts, (HARP + DRUM) * gain + HARP);
    }
}

/// An LFO added to the pitch of every voice reaches every voice: with one
/// cable that is not a sound, a blend keeps its copies. So does a blend after
/// it that a sound joins.
#[test]
fn a_blend_with_a_control_signal_keeps_the_voices_apart() {
    for Blend { module, a, b, out, .. } in BLENDS {
        for sounds in [[false, false], [false, true], [true, false]] {
            let mut parts = engine();
            let c = &mut parts.controller;
            let (many, one) = (source(c, VOICES, 0.01), source(c, 1, DRUM));
            let blend = c.add_module(module).unwrap();
            for (from, sound, to) in [(many, sounds[0], a), (one, sounds[1], b)] {
                let (from, key) = if sound {
                    (as_sound(c, from), AMP_OUT)
                } else {
                    (from, SOURCE_OUT)
                };
                c.connect_ports(from, key, blend, to).unwrap();
            }
            let (next, hum) = (c.add_module(module).unwrap(), c.add_module(&mix::MIXER).unwrap());
            c.connect_ports(blend, out, next, a).unwrap();
            c.connect_ports(next, out, hum, IN1).unwrap();
            let single = as_sound(c, one);
            c.connect_ports(single, AMP_OUT, next, b).unwrap();
            play(c, hum, MIX_OUT);
            c.commit().unwrap();
            let name = module.name;
            assert_eq!(voices(&parts, blend, out), 4, "{name}, sounds {sounds:?}");
            assert_eq!(voices(&parts, next, out), 4, "{name} after it, sounds {sounds:?}");
        }
    }
}

/// Blends in a loop with only sounds going in are sounds, and the walk ends.
#[test]
fn blends_in_a_loop_add_voices_when_only_sounds_go_in() {
    for harp_is_sound in [true, false] {
        let mut parts = engine();
        let c = &mut parts.controller;
        let (harp, drum) = (source(c, VOICES, 0.01), source(c, 1, DRUM));
        let drum = as_sound(c, drum);
        let (harp, harp_out) = if harp_is_sound {
            (as_sound(c, harp), AMP_OUT)
        } else {
            (harp, SOURCE_OUT)
        };
        let fade = c.add_module(&mix::CROSSFADE).unwrap();
        let add = c.add_module(&math::ADD).unwrap();
        let [first, second] = [input!(math::ADD, "a"), input!(math::ADD, "b")];
        // Half the harp and half the sum go into the Crossfade, which comes
        // back into the sum beside the drum.
        c.connect_ports(harp, harp_out, fade, input!(mix::CROSSFADE, "a"))
            .unwrap();
        c.connect_ports(add, output!(math::ADD, "out"), fade, input!(mix::CROSSFADE, "b"))
            .unwrap();
        c.connect_ports(fade, output!(mix::CROSSFADE, "out"), add, first)
            .unwrap();
        c.connect_ports(drum, AMP_OUT, add, second).unwrap();
        play(c, add, output!(math::ADD, "out"));
        c.commit().unwrap();
        let out = voices(&parts, add, output!(math::ADD, "out"));
        assert_eq!(out, if harp_is_sound { 1 } else { 4 });
        if harp_is_sound {
            // s = (HARP + s) / 2 + DRUM.
            plays(&mut parts, HARP + 2.0 * DRUM);
        }
    }
}
