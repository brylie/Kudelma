//! Notes get their voices with nothing set (polyphony.md, Room for the
//! notes): a chord sounds, notes ring over each other, and Mode goes in on
//! one frame.

use super::common::{Note, render_with};
use super::*;
use kudelma_core::{Controller, InputKey, ModuleDescriptor, OutputKey, OutputRef, SignalType};
use kudelma_modules::{acoustic, note};

const PITCH: OutputKey = output!(midi::NOTE_IN, "pitch");
const GATE: OutputKey = output!(midi::NOTE_IN, "gate");

/// The frames of one second.
const SECOND: usize = common::SAMPLE_RATE as usize;

/// The frequency of a MIDI note.
fn hz(note: u8) -> f64 {
    440.0 * 2.0_f64.powf((f64::from(note) - 69.0) / 12.0)
}

/// How strong the sine of `note` is in `samples`, under a Hann window.
fn strength(samples: &[f32], note: u8) -> f64 {
    let turn = std::f64::consts::TAU / samples.len() as f64;
    let step = std::f64::consts::TAU * hz(note) / f64::from(common::SAMPLE_RATE);
    let (mut re, mut im) = (0.0, 0.0);
    for (i, sample) in samples.iter().enumerate() {
        let value = f64::from(*sample) * (1.0 - (turn * i as f64).cos());
        let (sin, cos) = (step * i as f64).sin_cos();
        re += value * cos;
        im += value * sin;
    }
    2.0 * re.hypot(im) / samples.len() as f64
}

/// Held `notes` from frame 300 to `off`.
fn held(notes: &[u8], off: usize) -> Vec<Note> {
    notes.iter().map(|&note| Note { note, on: 300, off }).collect()
}

/// Connects `from` into `to` and returns nothing: a cable of these patches.
fn cable(c: &mut Controller, from: ModuleId, out: OutputKey, to: ModuleId, input: InputKey) {
    c.connect_ports(from, out, to, input).unwrap();
}

/// A new MIDI Note into a plain synth: an Oscillator through an Amplifier
/// with an Envelope on its level. Nothing is set but the gain.
fn plain_synth() -> (EngineParts, ModuleId) {
    let mut parts = engine();
    let c = &mut parts.controller;
    let keys = c.add_module(&midi::NOTE_IN).unwrap();
    let osc = c.add_module(&osc::OSCILLATOR).unwrap();
    let env = c.add_module(&env::ENVELOPE).unwrap();
    let amp = c.add_module(&level::AMP).unwrap();
    let out = c.add_module(&io::AUDIO_OUT).unwrap();
    cable(c, keys, PITCH, osc, input!(osc::OSCILLATOR, "pitch"));
    cable(c, keys, GATE, env, input!(env::ENVELOPE, "gate"));
    cable(c, osc, OSC_OUT, amp, input!(level::AMP, "in"));
    cable(c, env, output!(env::ENVELOPE, "out"), amp, input!(level::AMP, "level"));
    cable(c, amp, output!(level::AMP, "out"), out, input!(io::AUDIO_OUT, "in"));
    c.set(amp, param!(level::AMP, "gain"), 0.1).unwrap();
    c.commit().unwrap();
    (parts, keys)
}

/// MIDI Note, an instrument, and Audio Out with nothing set sound all three
/// notes of a chord.
#[test]
fn a_chord_sounds_with_nothing_set() {
    let (mut parts, _) = plain_synth();
    let (left, _) = render_with(&mut parts, SECOND, 512, &held(&[60, 64, 67], SECOND), |_, _| {});
    let late = &left[SECOND / 2..];
    for note in [60, 64, 67] {
        assert!(strength(late, note) > 0.01, "{note}: {}", strength(late, note));
    }
    assert!(strength(late, 62) < 0.001, "a note that is not in the chord");
}

/// Short notes into a Harp ring over each other. The ninth takes the string
/// of the first, and the second rings on.
#[test]
fn harp_notes_ring_on_until_the_ninth() {
    let mut parts = engine();
    let c = &mut parts.controller;
    let keys = c.add_module(&midi::NOTE_IN).unwrap();
    let harp = c.add_module(&acoustic::HARP).unwrap();
    let out = c.add_module(&io::AUDIO_OUT).unwrap();
    cable(c, keys, PITCH, harp, input!(acoustic::HARP, "pitch"));
    cable(c, keys, GATE, harp, input!(acoustic::HARP, "gate"));
    cable(
        c,
        harp,
        output!(acoustic::HARP, "out"),
        out,
        input!(io::AUDIO_OUT, "in"),
    );
    c.commit().unwrap();
    let scale = [60_u8, 62, 64, 65, 67, 69, 71, 73, 75];
    let step = SECOND / 8;
    let notes: Vec<Note> = (scale.iter().enumerate())
        .map(|(i, &note)| Note {
            note,
            on: i * step + 300,
            off: i * step + 300 + step / 2,
        })
        .collect();
    let (left, _) = render_with(&mut parts, 2 * SECOND, 512, &notes, |_, _| {});
    let ninth = 8 * step;
    // 0.2 s: two tones a semitone apart in this octave stay two.
    let before = &left[ninth - SECOND / 5..ninth];
    let after = &left[ninth + SECOND / 10..ninth + SECOND / 10 + SECOND / 5];
    let (first, second) = (strength(before, 60), strength(before, 62));
    assert!(first > 1e-3 && second > 1e-3, "both ring on: {first}, {second}");
    assert!(strength(after, 62) > 0.3 * second, "the second rings on");
    assert!(strength(after, 60) < 0.1 * first, "the ninth took the first's string");
    assert!(strength(after, 75) > 1e-3, "the ninth sounds");
}

/// A Mode change goes in on one frame, and the sound around it is the same at
/// every block size. Poly to Legato cuts the other voices; the way back lets
/// them in again.
#[test]
fn a_mode_change_goes_in_on_one_frame() {
    // Where blocks of 1, 77, and 512 all start.
    let at = 77 * 512;
    let play = |block: usize| {
        let (mut parts, keys) = plain_synth();
        let mode = param!(midi::NOTE_IN, "mode");
        let notes = held(&[60, 64, 67], 3 * at);
        let (left, _) = render_with(&mut parts, 3 * at, block, &notes, |start, parts| {
            if start == at {
                parts.controller.set(keys, mode, 2.0).unwrap();
            }
        });
        left
    };
    let wanted = play(512);
    let heard = |from: usize| [60, 64, 67].map(|note| strength(&wanted[from..from + at / 2], note) > 0.01);
    assert_eq!(heard(at / 2), [true; 3]);
    assert_eq!(
        heard(2 * at).iter().filter(|heard| **heard).count(),
        1,
        "one voice is left"
    );
    for block in [1, 77] {
        assert!(wanted == play(block), "in blocks of {block}");
    }
}

/// Chord Parts finds the bass after each module that gives notes their
/// voices, whichever voice the bass is on.
#[test]
fn chord_parts_finds_the_bass_after_each_source() {
    let sources: [Option<&'static ModuleDescriptor>; 5] = [
        None,
        Some(&voice::ASSIGN),
        Some(&note::HOLD),
        Some(&note::REPEAT),
        Some(&note::STRUM),
    ];
    for source in sources {
        let name = source.map_or("MIDI Note", |d| d.name);
        let mut parts = engine();
        let c = &mut parts.controller;
        let keys = c.add_module(&midi::NOTE_IN).unwrap();
        let (mut pitch, mut gate) = (c.output(keys, PITCH).unwrap(), c.output(keys, GATE).unwrap());
        if let Some(source) = source {
            let module = c.add_module(source).unwrap();
            for (from, signal) in [(&mut pitch, SignalType::Pitch), (&mut gate, SignalType::Gate)] {
                let port = source.inputs.iter().position(|p| p.signal == signal).unwrap();
                c.connect(*from, kudelma_core::InputRef { module, port }).unwrap();
                let port = source.outputs.iter().position(|p| p.signal == signal).unwrap();
                *from = OutputRef { module, port };
            }
        }
        let chord = c.add_module(&voice::PARTS).unwrap();
        let pitch_in = c.input(chord, input!(voice::PARTS, "pitch")).unwrap();
        let gate_in = c.input(chord, input!(voice::PARTS, "gate")).unwrap();
        c.connect(pitch, pitch_in).unwrap();
        c.connect(gate, gate_in).unwrap();
        let out = c.add_module(&io::AUDIO_OUT).unwrap();
        cable(
            c,
            chord,
            output!(voice::PARTS, "bass"),
            out,
            input!(io::AUDIO_OUT, "in"),
        );
        c.commit().unwrap();
        // The bass comes last, so it is on the third voice.
        let notes: Vec<Note> = [(67, 300), (64, 2_000), (48, 4_000)]
            .map(|(note, on)| Note {
                note,
                on,
                off: 2 * SECOND,
            })
            .into();
        let (left, _) = render_with(&mut parts, SECOND / 2, 512, &notes, |_, _| {});
        let bass = left[SECOND / 2 - 1];
        assert!(
            (bass + 0.1).abs() < 1e-5,
            "{name}: the bass is C an octave down, not {bass}"
        );
    }
}
