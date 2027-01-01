//! Chains that nothing ends (polyphony.md, rule 32): a source's pitch or velocity with
//! no gate plays once, on the newest note.

use super::common::{Note, render_with};
use super::*;
use kudelma_core::{Controller, InputRef, OutputKey, SignalType, input_index};

const PITCH: OutputKey = output!(midi::NOTE_IN, "pitch");
const GATE: OutputKey = output!(midi::NOTE_IN, "gate");
const VELOCITY: OutputKey = output!(midi::NOTE_IN, "velocity");

/// The patches of the spec's table.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Shape {
    /// Pitch into an Oscillator.
    Hum,
    /// The same through an Amplifier with its level on the velocity.
    Touch,
    /// A steady tone, its Amplifier's gain moved by the pitch.
    Moved,
}

/// Adds `shape` to an engine whose MIDI Note has `voices` voices.
fn build(shape: Shape, voices: u16) -> (EngineParts, [ModuleId; 3]) {
    let mut parts = engine();
    let c = &mut parts.controller;
    let keys = c.add_module(&midi::NOTE_IN).unwrap();
    c.set(keys, param!(midi::NOTE_IN, "voices"), f32::from(voices)).unwrap();
    let osc = c.add_module(&osc::OSCILLATOR).unwrap();
    let amp = c.add_module(&level::AMP).unwrap();
    let out = c.add_module(&io::AUDIO_OUT).unwrap();
    if shape != Shape::Moved {
        c.connect_ports(keys, PITCH, osc, input!(osc::OSCILLATOR, "pitch"))
            .unwrap();
    }
    c.connect_ports(osc, OSC_OUT, amp, input!(level::AMP, "in")).unwrap();
    if shape == Shape::Touch {
        c.connect_ports(keys, VELOCITY, amp, input!(level::AMP, "level"))
            .unwrap();
    }
    if shape == Shape::Moved {
        c.assign(keys, PITCH, amp, param!(level::AMP, "gain"), 0.5).unwrap();
    }
    c.connect_ports(amp, output!(level::AMP, "out"), out, input!(io::AUDIO_OUT, "in"))
        .unwrap();
    c.commit().unwrap();
    (parts, [keys, osc, amp])
}

/// Overlapping keys: a third over a held root, the root again after it, a
/// chord, and then nothing.
fn keys() -> Vec<Note> {
    [
        (60, 300, 9_000),
        (64, 2_000, 4_000),
        (67, 3_000, 5_000),
        (55, 6_100, 6_900),
        (48, 9_500, 11_000),
        (52, 9_500, 10_200),
    ]
    .map(|(note, on, off)| Note { note, on, off })
    .into()
}

/// With eight voices, each shape plays what it plays with one, bit for bit,
/// at every block size.
#[test]
fn a_chain_that_nothing_ends_plays_as_one_voice_does() {
    for shape in [Shape::Hum, Shape::Touch, Shape::Moved] {
        let wanted = render_with(&mut build(shape, 1).0, 14_000, 512, &keys(), |_, _| {});
        assert!(wanted.0.iter().any(|x| x.abs() > 0.1), "{shape:?} sounds");
        for block in [1, 77, 512] {
            let got = render_with(&mut build(shape, 8).0, 14_000, block, &keys(), |_, _| {});
            let differ = wanted
                .0
                .iter()
                .zip(&got.0)
                .position(|(a, b)| a.to_bits() != b.to_bits());
            assert_eq!(differ, None, "{shape:?} in blocks of {block}");
        }
    }
}

/// Adds an Envelope on the gate to the Amplifier, which takes the chain apart.
fn add_gate(c: &mut Controller, keys: ModuleId, amp: ModuleId) -> ModuleId {
    let env = c.add_module(&env::ENVELOPE).unwrap();
    c.connect_ports(keys, GATE, env, input!(env::ENVELOPE, "gate")).unwrap();
    c.connect_ports(env, output!(env::ENVELOPE, "out"), amp, input!(level::AMP, "level"))
        .unwrap();
    env
}

/// The voices that `module`'s output runs.
fn voices(parts: &EngineParts, module: ModuleId, key: OutputKey) -> usize {
    parts
        .controller
        .last_report()
        .width(parts.controller.output(module, key).unwrap())
        .voices
}

/// A gate anywhere in the chain keeps the voices apart, and taking it out
/// makes the chain one again.
#[test]
fn a_gate_takes_the_chain_apart() {
    let (mut parts, [keys, osc, amp]) = build(Shape::Hum, 8);
    assert_eq!(voices(&parts, osc, OSC_OUT), 1);
    let env = add_gate(&mut parts.controller, keys, amp);
    parts.controller.commit().unwrap();
    assert_eq!(voices(&parts, osc, OSC_OUT), 8);
    let port = input_index!(env::ENVELOPE, "gate");
    parts.controller.disconnect(InputRef { module: env, port }).unwrap();
    parts.controller.commit().unwrap();
    assert_eq!(voices(&parts, osc, OSC_OUT), 1);
}

/// Plugging a gate in or out while two keys are held, the newest not on
/// voice 1, makes no click: no step is more than the two sines give at their
/// steepest together, with a cable fade of 5 ms on each. The level is low, so
/// the output's ceiling hides nothing.
#[test]
fn a_gate_plugged_in_or_out_makes_no_click() {
    let held = [(60, 300, 30_000), (64, 2_000, 30_000)].map(|(note, on, off)| Note { note, on, off });
    const LEVEL: f32 = 0.1;
    let slope = |hz: f32| LEVEL * std::f32::consts::TAU * hz / 48_000.0;
    let steepest = slope(261.63) + slope(329.63) + 2.0 * LEVEL / 240.0;
    for (name, gate_first) in [("plug", false), ("unplug", true)] {
        let (mut parts, [keys, _, amp]) = build(Shape::Hum, 8);
        let gain = param!(level::AMP, "gain");
        parts.controller.set(amp, gain, LEVEL).unwrap();
        let mut env = None;
        if gate_first {
            env = Some(add_gate(&mut parts.controller, keys, amp));
            parts.controller.commit().unwrap();
        }
        let at = 12_288;
        let (left, _) = render_with(&mut parts, 24_000, 512, &held, |start, parts| {
            if start == at {
                let c = &mut parts.controller;
                match env {
                    Some(env) => c.remove_module(env).map(|_| ()).unwrap(),
                    None => drop(add_gate(c, keys, amp)),
                }
                c.commit().unwrap();
            }
        });
        let step = |from: usize, to: usize| {
            left[from..to]
                .windows(2)
                .map(|w| (w[1] - w[0]).abs())
                .fold(0.0_f32, f32::max)
        };
        let at_the_swap = step(at - 8, at + 2_500);
        assert!(step(8_000, 12_000) > 0.001, "{name}: it sounds");
        assert!(at_the_swap < steepest, "{name}: {at_the_swap} against {steepest}");
    }
}

/// In a feedback loop a source runs one frame at a time. Its newest voice is
/// then named and read on each frame too, at every block size.
#[test]
fn a_source_in_a_feedback_loop_names_its_newest_voice_on_its_frame() {
    let play = |count: u16, block: usize| {
        let (mut parts, [source, osc, _]) = build(Shape::Hum, count);
        let c = &mut parts.controller;
        let env = c.add_module(&env::ENVELOPE).unwrap();
        c.connect_ports(source, GATE, env, input!(env::ENVELOPE, "gate"))
            .unwrap();
        let level = input!(midi::NOTE_IN, "level");
        c.connect_ports(env, output!(env::ENVELOPE, "out"), source, level)
            .unwrap();
        c.commit().unwrap();
        assert_eq!(parts.controller.last_report().loops.len(), 1);
        assert_eq!(voices(&parts, osc, OSC_OUT), 1);
        render_with(&mut parts, 14_000, block, &keys(), |_, _| {}).0
    };
    let wanted = play(1, 512);
    assert!(wanted.iter().any(|x| x.abs() > 0.1), "it sounds");
    for block in [1, 77, 512] {
        assert!(wanted == play(8, block), "in blocks of {block}");
    }
}

/// Every module that gives notes their voices names its newest voice. The
/// engine checks each frame in a debug build, when a chain follows it.
#[test]
#[cfg(debug_assertions)]
fn every_source_names_its_newest_voice() {
    let mut sources = 0;
    let all = kudelma_modules::registry();
    for descriptor in all.iter() {
        let pitch = (descriptor.outputs.iter())
            .position(|port| port.signal == SignalType::Pitch && port.channels == kudelma_core::Channels::Voices);
        let (kudelma_core::ModuleRole::Notes(_), Some(pitch)) = (descriptor.role, pitch) else {
            continue;
        };
        let mut parts = engine();
        let c = &mut parts.controller;
        let source = c.add_module(descriptor).unwrap();
        let count = descriptor.param_keys().find(|key| key.spec().name == "voices").unwrap();
        c.set(source, count, 8.0).unwrap();
        let osc = c.add_module(&osc::OSCILLATOR).unwrap();
        let out = c.add_module(&io::AUDIO_OUT).unwrap();
        let from = kudelma_core::OutputRef {
            module: source,
            port: pitch,
        };
        let port = input_index!(osc::OSCILLATOR, "pitch");
        c.connect(from, InputRef { module: osc, port }).unwrap();
        c.connect_ports(osc, OSC_OUT, out, input!(io::AUDIO_OUT, "in")).unwrap();
        c.commit().unwrap();
        assert_eq!(voices(&parts, osc, OSC_OUT), 1, "{}", descriptor.name);
        render(&mut parts);
        sources += 1;
    }
    assert_eq!(sources, 10);
}

/// Key track asks two questions before it patches a note (filters.md, rule 7).
/// One: whose newest note does a module play on? Two: how many voices would a
/// module run with one more cable? Here the cable stops the Mixer adding, so
/// the Amplifier after it goes from one voice to four. Asking changes nothing.
#[test]
fn a_cable_can_be_asked_about_before_it_is_made() {
    let mut parts = engine();
    let c = &mut parts.controller;
    let [keys, others] = [(); 2].map(|()| {
        let keys = c.add_module(&midi::NOTE_IN).unwrap();
        c.set(keys, param!(midi::NOTE_IN, "voices"), 4.0).unwrap();
        keys
    });
    let harp = c.add_module(&test_modules::VOICES).unwrap();
    c.set(harp, param!(test_modules::VOICES, "voices"), 4.0).unwrap();
    let osc = c.add_module(&osc::OSCILLATOR).unwrap();
    let mixer = c.add_module(&mix::MIXER).unwrap();
    let amp = c.add_module(&level::AMP).unwrap();
    c.connect_ports(keys, PITCH, osc, input!(osc::OSCILLATOR, "pitch"))
        .unwrap();
    c.connect_ports(osc, OSC_OUT, mixer, input!(mix::MIXER, "in1")).unwrap();
    c.connect_ports(
        harp,
        output!(test_modules::VOICES, "out"),
        mixer,
        input!(mix::MIXER, "in2"),
    )
    .unwrap();
    c.connect_ports(mixer, output!(mix::MIXER, "out"), amp, input!(level::AMP, "in"))
        .unwrap();
    c.commit().unwrap();

    for module in [osc, mixer, amp] {
        assert!(c.follows_newest_of(keys, module), "{module:?}");
        assert!(!c.follows_newest_of(others, module), "{module:?}: another keyboard");
    }
    assert!(!c.follows_newest_of(keys, harp), "the harp is not after the keys");

    let (from, to) = (
        c.output(keys, VELOCITY).unwrap(),
        c.input(amp, input!(level::AMP, "level")).unwrap(),
    );
    let heard = c.output(amp, output!(level::AMP, "out")).unwrap();
    assert_eq!(c.last_report().width(heard).voices, 1, "the Mixer adds");
    assert_eq!(c.voices_with_cable(from, to), 4);
    assert!(!c.has_uncommitted_changes(), "asking makes no cable");
    c.connect(from, to).unwrap();
    c.commit().unwrap();
    assert_eq!(c.last_report().width(heard).voices, 4, "and so it is");
}
