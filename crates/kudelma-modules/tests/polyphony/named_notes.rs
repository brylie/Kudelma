//! Which voices an Oscillator names on its face (telemetry.md, Voice
//! values): the ones that hold a note, and none for a voice with no note.

use super::common::{Note, render_with};
use super::*;
use kudelma_core::{Channels, InputRef, MAX_VOICE_VALUES, OutputKey, OutputRef, SignalType, VoicePair, input_index};

/// Places in MIDI Note's Mode list.
const POLY: f32 = 0.0;
const LEGATO: f32 = 2.0;

/// No voice has a name.
const NONE: [i32; 0] = [];

/// What stands between MIDI Note's pitch and the Oscillator.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Between {
    Nothing,
    /// An Add, which moves every voice's pitch, a resting one's too.
    Add,
    /// A Chord, which makes its own voices from one key.
    Chord,
}

/// MIDI Note in `mode` into an Oscillator and an Amplifier that its gate
/// opens, with the Oscillator's voices watched.
fn build(mode: f32, between: Between) -> (EngineParts, ModuleId) {
    let mut parts = engine();
    let c = &mut parts.controller;
    let keys = c.add_module(&midi::NOTE_IN).unwrap();
    c.set(keys, param!(midi::NOTE_IN, "mode"), mode).unwrap();
    let osc = c.add_module(&osc::OSCILLATOR).unwrap();
    let amp = c.add_module(&level::AMP).unwrap();
    let out = c.add_module(&io::AUDIO_OUT).unwrap();
    let pitch: OutputKey = output!(midi::NOTE_IN, "pitch");
    let into = input!(osc::OSCILLATOR, "pitch");
    match between {
        Between::Nothing => {
            c.connect_ports(keys, pitch, osc, into).unwrap();
        }
        Between::Add => {
            let add = c.add_module(&math::ADD).unwrap();
            c.connect_ports(keys, pitch, add, input!(math::ADD, "a")).unwrap();
            c.connect_ports(add, output!(math::ADD, "out"), osc, into).unwrap();
        }
        Between::Chord => {
            let chord = c.add_module(&pitch::CHORD).unwrap();
            c.connect_ports(keys, pitch, chord, input!(pitch::CHORD, "root"))
                .unwrap();
            c.connect_ports(chord, output!(pitch::CHORD, "pitch"), osc, into)
                .unwrap();
        }
    }
    c.connect_ports(keys, output!(midi::NOTE_IN, "gate"), amp, input!(level::AMP, "level"))
        .unwrap();
    c.connect_ports(osc, OSC_OUT, amp, input!(level::AMP, "in")).unwrap();
    c.connect_ports(amp, output!(level::AMP, "out"), out, input!(io::AUDIO_OUT, "in"))
        .unwrap();
    c.watch_voices(osc, true).unwrap();
    c.commit().unwrap();
    (parts, osc)
}

/// The MIDI notes that `module`'s voices name after `frames` more frames of
/// `notes`, in voice order.
fn named(parts: &mut EngineParts, module: ModuleId, frames: usize, notes: &[Note]) -> Vec<i32> {
    render_with(parts, frames, 64, notes, |_, _| {});
    let source = parts.controller.voice_source(module).unwrap();
    let mut out = [VoicePair::default(); MAX_VOICE_VALUES];
    let count = parts.controller.display_reader().voices(source, &mut out);
    (out[..count].iter())
        .filter(|pair| pair[0].is_finite())
        .map(|pair| (pair[0] * 120.0).round() as i32 + 60)
        .collect()
}

/// A key held from `on` to `off`, in frames.
fn key(note: u8, on: usize, off: usize) -> Note {
    Note { note, on, off }
}

/// Nine keys one after another, each let go before the next.
fn nine() -> Vec<Note> {
    (0..9).map(|n| key(60 + n as u8, 200 * n, 200 * n + 100)).collect()
}

/// Before the first note no voice has a name, one key gives one name, and a
/// chord as many as it has notes. An Add on the way changes nothing.
#[test]
fn only_held_notes_are_named() {
    for between in [Between::Nothing, Between::Add] {
        let (mut parts, osc) = build(POLY, between);
        assert_eq!(named(&mut parts, osc, 128, &[]), NONE, "{between:?}: at rest");
        assert_eq!(named(&mut parts, osc, 256, &[key(67, 10, 9_999)]), [67], "{between:?}");
        let more = [key(60, 10, 9_999), key(64, 20, 9_999)];
        assert_eq!(named(&mut parts, osc, 256, &more), [67, 60, 64], "{between:?}");
    }
}

/// A voice keeps the pitch of a note that ended, and does not name it.
#[test]
fn a_note_let_go_is_not_named() {
    for between in [Between::Nothing, Between::Add] {
        let (mut parts, osc) = build(POLY, between);
        assert_eq!(named(&mut parts, osc, 2_000, &nine()), NONE, "{between:?}");
        assert_eq!(named(&mut parts, osc, 256, &[key(72, 10, 9_999)]), [72], "{between:?}");
    }
}

/// The Oscillator's own Octave moves a resting voice's pitch too, which is
/// not named for that.
#[test]
fn a_moved_octave_names_held_notes_only() {
    let (mut parts, osc) = build(POLY, Between::Nothing);
    let c = &mut parts.controller;
    c.set(osc, param!(osc::OSCILLATOR, "octave"), 1.0).unwrap();
    c.commit().unwrap();
    assert_eq!(named(&mut parts, osc, 128, &[]), NONE);
    assert_eq!(named(&mut parts, osc, 256, &[key(60, 10, 9_999)]), [72]);
}

/// One voice has no name before its first note. After it, it goes on at the
/// last note, and says so.
#[test]
fn one_voice_is_named_from_its_first_note() {
    let (mut parts, osc) = build(LEGATO, Between::Nothing);
    assert_eq!(named(&mut parts, osc, 128, &[]), NONE);
    assert_eq!(named(&mut parts, osc, 256, &[key(67, 10, 100)]), [67]);
}

/// A chord made from one key names each of its notes, though the key is one.
#[test]
fn every_note_of_a_made_chord_is_named() {
    let (mut parts, osc) = build(LEGATO, Between::Chord);
    let names = named(&mut parts, osc, 256, &[key(60, 10, 9_999)]);
    assert!(names.len() >= 3, "{names:?}");
    assert_eq!(names[0], 60);
}

/// An oscillator that no note source feeds names its own pitch.
#[test]
fn an_oscillator_alone_is_named() {
    let mut parts = engine();
    let c = &mut parts.controller;
    let osc = c.add_module(&osc::OSCILLATOR).unwrap();
    let out = c.add_module(&io::AUDIO_OUT).unwrap();
    c.connect_ports(osc, OSC_OUT, out, input!(io::AUDIO_OUT, "in")).unwrap();
    c.watch_voices(osc, true).unwrap();
    c.commit().unwrap();
    assert_eq!(named(&mut parts, osc, 128, &[]), [60]);
}

/// Every module that gives notes their voices says which of them hold one.
/// The engine checks it in a debug build, when a face after it names notes.
#[test]
#[cfg(debug_assertions)]
fn every_source_says_which_voices_hold_a_note() {
    let mut sources = 0;
    for descriptor in kudelma_modules::registry().iter() {
        if !matches!(descriptor.role, kudelma_core::ModuleRole::Notes(_)) {
            continue;
        }
        let output = |signal| {
            (descriptor.outputs.iter())
                .position(|port| port.signal == signal && port.channels == Channels::Voices)
                .unwrap_or_else(|| panic!("{} has no {signal:?}", descriptor.name))
        };
        let mut parts = engine();
        let c = &mut parts.controller;
        let source = c.add_module(descriptor).unwrap();
        let osc = c.add_module(&osc::OSCILLATOR).unwrap();
        let amp = c.add_module(&level::AMP).unwrap();
        let out = c.add_module(&io::AUDIO_OUT).unwrap();
        for (signal, module, port) in [
            (SignalType::Pitch, osc, input_index!(osc::OSCILLATOR, "pitch")),
            (SignalType::Gate, amp, input_index!(level::AMP, "level")),
        ] {
            let port_of = output(signal);
            let from = OutputRef {
                module: source,
                port: port_of,
            };
            c.connect(from, InputRef { module, port }).unwrap();
        }
        c.connect_ports(osc, OSC_OUT, amp, input!(level::AMP, "in")).unwrap();
        c.connect_ports(amp, output!(level::AMP, "out"), out, input!(io::AUDIO_OUT, "in"))
            .unwrap();
        c.watch_voices(osc, true).unwrap();
        c.commit().unwrap();
        // No key is down. A module that plays by itself has a note or two.
        let names = named(&mut parts, osc, 64, &[]);
        assert!(names.len() <= 2, "{}: {names:?}", descriptor.name);
        sources += 1;
    }
    assert_eq!(sources, 10);
}
