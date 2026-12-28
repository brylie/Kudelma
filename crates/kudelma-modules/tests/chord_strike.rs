//! The Chord Sequencer with Hold shared notes Off, its default: a step with a
//! chord strikes every note of it. Spec: `docs/design/p2-modules.md`, Striking
//! a chord. With it On, see `chord.rs` and `chord_leading.rs`. Every render of
//! the module is checked at block sizes 1, 77, and 512, at 1 kHz.

use kudelma_core::scale::Tuning;
use kudelma_core::{
    Chord, ChordEntry, ChordRoot, ChordShape, Lane, ModuleDescriptor, NoteName, Pattern, SlotData, TransportSettings,
    data, input, output, param,
};
use kudelma_modules::env::ENVELOPE;
use kudelma_modules::note::{ARPEGGIATOR, CHORD_SEQUENCER, HOLD, REPEAT, STRUM};
use kudelma_test::{Harness, Render, Signal};
use std::sync::Arc;

/// Frames in a render.
const FRAMES: usize = 1_000;

/// The frame of each step in the four chords.
const STEPS: [usize; 4] = [0, 200, 400, 600];

/// The chord of root `root` and shape `shape`.
fn named(root: &str, shape: &str) -> ChordEntry {
    ChordEntry::Chord(Chord {
        root: ChordRoot::Name(NoteName::parse(root).unwrap()),
        shape: ChordShape::parse(shape).unwrap(),
        inversion: None,
        octave_spread: None,
    })
}

/// C, A minor, F, and G 7, which share a note or two with the one before.
fn four_chords() -> [(usize, ChordEntry); 4] {
    [
        (0, named("C", "major")),
        (1, named("A", "minor")),
        (2, named("F", "major")),
        (3, named("G", "7")),
    ]
}

/// A one-sample pulse on each of these frames.
fn pulses(at: &[usize]) -> Signal {
    let at = at.to_vec();
    Signal::from_fn(move |f| if at.contains(&f) { 1.0 } else { 0.0 })
}

/// A Chord Sequencer over `entries`, four steps long, in Clock mode with a
/// step on each frame of `clocks`, and `gate` held high.
fn clocked(entries: &[(usize, ChordEntry)], clocks: &[usize]) -> Harness {
    let mut steps = vec![None; 64];
    for &(step, entry) in entries {
        steps[step] = Some(entry);
    }
    let lane = SlotData::Pattern(Arc::new(Pattern::new(vec![Lane::Chords(steps)], Vec::new()).0));
    Harness::new(&CHORD_SEQUENCER)
        .sample_rate(1_000.0)
        .frames(FRAMES)
        .data(data!(CHORD_SEQUENCER, "chords"), lane)
        .param(param!(CHORD_SEQUENCER, "read"), 1.0)
        .input(input!(CHORD_SEQUENCER, "clock"), pulses(clocks))
        .input(input!(CHORD_SEQUENCER, "gate"), Signal::constant(1.0))
}

/// A note that starts: its frame, its voice, and its semitones above middle
/// C.
type Start = (usize, usize, i32);

/// Every rise of a gate of `module`, by frame, then by voice.
fn starts(render: &Render, module: &'static ModuleDescriptor, voices: usize) -> Vec<Start> {
    let key = |name: &str| module.output_keys().find(|key| key.name() == name).unwrap();
    let mut starts = Vec::new();
    for voice in 0..voices {
        let gate = render.voice_output(key("gate"), voice, 0);
        let pitch = render.voice_output(key("pitch"), voice, 0);
        starts.extend(
            (0..gate.len())
                .filter(|&f| gate[f] > 0.5 && (f == 0 || gate[f - 1] <= 0.5))
                .map(|f| (f, voice, (pitch[f] * 120.0).round() as i32)),
        );
    }
    starts.sort_unstable();
    starts
}

/// The semitones that start on `frame`, from the lowest.
fn struck(starts: &[Start], frame: usize) -> Vec<i32> {
    let mut notes: Vec<i32> = starts.iter().filter(|s| s.0 == frame).map(|s| s.2).collect();
    notes.sort_unstable();
    notes
}

/// The frames on which something starts.
fn frames(starts: &[Start]) -> Vec<usize> {
    let mut frames: Vec<usize> = starts.iter().map(|s| s.0).collect();
    frames.dedup();
    frames
}

/// Whether every gate of `voices` voices is low on `frame`.
fn is_silent(render: &Render, voices: usize, frame: usize) -> bool {
    (0..voices).all(|v| render.voice_output(output!(CHORD_SEQUENCER, "gate"), v, 0)[frame] == 0.0)
}

/// The four chords as they sound with Voice leading on, and as written.
const LED: [&[i32]; 4] = [&[0, 4, 7], &[0, 4, 9], &[0, 5, 9], &[-1, 2, 5, 7]];
const WRITTEN: [&[i32]; 4] = [&[0, 4, 7], &[9, 12, 16], &[5, 9, 12], &[7, 11, 14, 17]];

/// Each note goes to an envelope with no sustain, which has long fallen when
/// the next chord comes. Every note of every chord is heard again.
#[test]
fn every_note_of_every_chord_is_heard() {
    for (leading, chords) in [(1.0, LED), (0.0, WRITTEN)] {
        let render = clocked(&four_chords(), &STEPS)
            .param(param!(CHORD_SEQUENCER, "voice_leading"), leading)
            .check_block_sizes();
        let mut heard = vec![Vec::new(); STEPS.len()];
        for voice in 0..8 {
            let of = |output| render.voice_output(output, voice, 0).to_vec();
            let pitch = of(output!(CHORD_SEQUENCER, "pitch"));
            let envelope = Harness::new(&ENVELOPE)
                .sample_rate(1_000.0)
                .frames(FRAMES)
                .param(param!(ENVELOPE, "attack"), 0.005)
                .param(param!(ENVELOPE, "decay"), 0.05)
                .param(param!(ENVELOPE, "sustain"), 0.0)
                .input(
                    input!(ENVELOPE, "gate"),
                    Signal::samples(of(output!(CHORD_SEQUENCER, "gate"))),
                )
                .render();
            let level = envelope.output(output!(ENVELOPE, "out"));
            for (step, &frame) in STEPS.iter().enumerate() {
                assert!(
                    step == 0 || level[frame] < 0.05,
                    "voice {voice} has faded at step {step}"
                );
                if level[frame..frame + 20].iter().any(|&l| l > 0.8) {
                    heard[step].push((pitch[frame + 20] * 120.0).round() as i32);
                }
            }
        }
        for (step, notes) in heard.iter_mut().enumerate() {
            notes.sort_unstable();
            assert_eq!(notes, chords[step], "step {step}, voice leading {leading}");
        }
    }
}

/// While a chord sounds, every gate is low on the step's frame and the whole
/// new chord rises on the next, whether or not a note has a free voice. The
/// lowest notes sound when the voices do not suffice.
#[test]
fn the_whole_chord_rises_on_one_frame() {
    for (leading, chords) in [(1.0, LED), (0.0, WRITTEN)] {
        for voices in [8, 4, 3] {
            let render = clocked(&four_chords(), &STEPS)
                .param(param!(CHORD_SEQUENCER, "voice_leading"), leading)
                .param(param!(CHORD_SEQUENCER, "voices"), voices as f32)
                .check_block_sizes();
            let starts = starts(&render, &CHORD_SEQUENCER, voices);
            assert_eq!(frames(&starts), [0, 201, 401, 601], "{voices} voices");
            for (step, frame) in [0, 201, 401, 601].into_iter().enumerate() {
                let lowest = &chords[step][..chords[step].len().min(voices)];
                assert_eq!(struck(&starts, frame), lowest, "step {step}, {voices} voices");
                assert!(step == 0 || is_silent(&render, voices, frame - 1));
            }
        }
    }
}

/// A pitch that both chords have starts again on its own voice, also when no
/// voice is free: C and E of C major in A minor, C and A of A minor in F.
#[test]
fn a_shared_pitch_keeps_its_voice() {
    for voices in [8, 4, 3] {
        let render = clocked(&four_chords(), &STEPS)
            .param(param!(CHORD_SEQUENCER, "voices"), voices as f32)
            .check_block_sizes();
        let starts = starts(&render, &CHORD_SEQUENCER, voices);
        let voice = |frame: usize, note: i32| starts.iter().find(|s| (s.0, s.2) == (frame, note)).map(|s| s.1);
        for (before, after, note) in [(0, 201, 0), (0, 201, 4), (201, 401, 0), (201, 401, 9), (401, 601, 5)] {
            assert!(voice(before, note).is_some());
            assert_eq!(
                voice(before, note),
                voice(after, note),
                "{note} at {after}, {voices} voices"
            );
        }
    }
}

/// After a Rest no gate has to fall first, so the chord rises on the frame of
/// its step.
#[test]
fn a_chord_after_a_rest_is_on_time() {
    let entries = [
        (0, named("C", "major")),
        (1, ChordEntry::Rest),
        (2, named("C", "major")),
    ];
    let render = clocked(&entries, &STEPS[..3]).check_block_sizes();
    assert!(is_silent(&render, 8, 200) && is_silent(&render, 8, 399));
    assert_eq!(frames(&starts(&render, &CHORD_SEQUENCER, 8)), [0, 400]);
}

/// The same chord written on two steps is struck on both.
#[test]
fn the_same_chord_twice_is_struck_twice() {
    let render = clocked(&[(0, named("C", "major")), (1, named("C", "major"))], &STEPS[..2]).check_block_sizes();
    let starts = starts(&render, &CHORD_SEQUENCER, 8);
    assert_eq!(
        (struck(&starts, 0), struck(&starts, 201)),
        (vec![0, 4, 7], vec![0, 4, 7])
    );
}

/// A lane of one step strikes its chord each time the step comes round.
#[test]
fn one_step_is_struck_each_time_round() {
    let render = clocked(&[(0, named("C", "major"))], &STEPS)
        .param(param!(CHORD_SEQUENCER, "steps"), 1.0)
        .check_block_sizes();
    assert_eq!(frames(&starts(&render, &CHORD_SEQUENCER, 8)), [0, 201, 401, 601]);
}

/// An empty step goes on with the chord before it, and so does a step whose
/// chord this build does not know.
#[test]
fn an_empty_step_goes_on() {
    let unknown = ChordEntry::Chord(Chord {
        shape: ChordShape::Unknown(0),
        ..named("C", "major").chord().unwrap()
    });
    let render = clocked(&[(0, named("C", "major")), (2, unknown)], &STEPS).check_block_sizes();
    assert_eq!(frames(&starts(&render, &CHORD_SEQUENCER, 8)), [0]);
}

/// Select jumps from step 1 to step 4, which is empty and belongs to the
/// chord of step 3: that chord is struck. Step 3 itself then strikes it
/// again, and step 2, which belongs to step 1, strikes that one.
#[test]
fn a_jump_to_another_chords_empty_step_strikes_it() {
    let select = [0.0, 0.8, 0.6, 0.3];
    let render = clocked(&[(0, named("C", "major")), (2, named("A", "minor"))], &[])
        .param(param!(CHORD_SEQUENCER, "read"), 2.0)
        .input(
            input!(CHORD_SEQUENCER, "select"),
            Signal::from_fn(move |f| select[(f / 200).min(3)]),
        )
        .check_block_sizes();
    let starts = starts(&render, &CHORD_SEQUENCER, 8);
    assert_eq!(frames(&starts), [0, 201, 401, 601]);
    assert_eq!(struck(&starts, 201), [0, 4, 9]);
    assert_eq!(struck(&starts, 601), [0, 4, 7]);
}

/// At one voice the lowest note of each chord plays. Legato moves the pitch
/// under a high gate, also between chords that share no note, and Retrigger
/// strikes each chord.
#[test]
fn one_voice_plays_the_lowest_note() {
    let chords = [
        (0, named("C", "major")),
        (1, named("D", "minor")),
        (2, named("D", "minor")),
    ];
    let run = |mode: f32| {
        clocked(&chords, &STEPS[..3])
            .param(param!(CHORD_SEQUENCER, "voices"), 1.0)
            .param(param!(CHORD_SEQUENCER, "voice_leading"), 0.0)
            .param(param!(CHORD_SEQUENCER, "mode"), mode)
            .check_block_sizes()
    };
    let legato = run(1.0);
    let gate = legato.voice_output(output!(CHORD_SEQUENCER, "gate"), 0, 0);
    assert!(gate.iter().all(|&g| g == 1.0), "the gate stays high");
    let pitch = legato.voice_output(output!(CHORD_SEQUENCER, "pitch"), 0, 0);
    let d = Tuning::EQUAL_12.pitch_of(2, 0);
    assert_eq!((pitch[199], pitch[200], pitch[600]), (0.0, d, d));
    let struck = starts(&run(2.0), &CHORD_SEQUENCER, 1);
    assert_eq!(struck[struck.len() - 2..], [(201, 0, 2), (401, 0, 2)]);
}

/// `module` with the four chords of the Chord Sequencer on its note inputs,
/// and `params` set.
fn after(module: &'static ModuleDescriptor, params: &[(&str, f32)]) -> Harness {
    let chords = clocked(&four_chords(), &STEPS).render();
    let mut harness = Harness::new(module)
        .sample_rate(1_000.0)
        .frames(FRAMES)
        .transport(TransportSettings::default());
    for name in ["pitch", "gate"] {
        let from = CHORD_SEQUENCER.output_keys().find(|key| key.name() == name).unwrap();
        let to = module.input_keys().find(|key| key.name() == name).unwrap();
        let voices = (0..8).map(|v| Signal::samples(chords.voice_output(from, v, 0).to_vec()));
        harness = harness.bundle_input(to, voices.collect());
    }
    for &(name, value) in params {
        let key = module.param_keys().find(|key| key.name() == name).unwrap();
        harness = harness.param(key, value);
    }
    harness
}

/// The modules after it take a struck chord as one chord. Strum spreads it in
/// order and turns once for each. Note Hold with Latch lets the old chord go.
/// Note Repeat repeats all of it. The Arpeggiator's step on the frame of the
/// change plays a note of it.
#[test]
fn the_modules_after_it_hear_one_chord() {
    let alternate = after(&STRUM, &[("time", 0.01), ("direction", 2.0)]).check_block_sizes();
    let notes: Vec<(usize, i32)> = starts(&alternate, &STRUM, 8).iter().map(|s| (s.0, s.2)).collect();
    assert_eq!(notes[..3], [(0, 0), (10, 4), (20, 7)], "up");
    assert_eq!(notes[3..6], [(201, 9), (211, 4), (221, 0)], "down");
    assert_eq!(notes[6..9], [(401, 0), (411, 5), (421, 9)], "up");

    let latched = after(&HOLD, &[("latch", 1.0)]).check_block_sizes();
    for (step, frame) in STEPS.into_iter().enumerate() {
        let mut held: Vec<i32> = (0..8)
            .filter(|&v| latched.voice_output(output!(HOLD, "gate"), v, 0)[frame + 100] > 0.5)
            .map(|v| (latched.voice_output(output!(HOLD, "pitch"), v, 0)[frame + 100] * 120.0).round() as i32)
            .collect();
        held.sort_unstable();
        assert_eq!(held, LED[step], "only the chord of step {step}");
    }

    let echoes = after(&REPEAT, &[("time", 0.06), ("repeats", 1.0), ("voices", 16.0)]).check_block_sizes();
    let echoes = starts(&echoes, &REPEAT, 16);
    for (step, frame) in [60, 261, 461, 661].into_iter().enumerate() {
        assert_eq!(struck(&echoes, frame), LED[step], "the echo of step {step}");
    }

    let every_step: Vec<usize> = (0..20).map(|step| step * 50).collect();
    let arpeggio = after(&ARPEGGIATOR, &[("read", 1.0), ("mode", 2.0)])
        .input(input!(ARPEGGIATOR, "clock"), pulses(&every_step))
        .check_block_sizes();
    let arpeggio = starts(&arpeggio, &ARPEGGIATOR, 1);
    assert_eq!(arpeggio.len(), 20, "a note on every step");
    for (frame, _, note) in arpeggio {
        assert!(LED[(frame / 200).min(3)].contains(&note), "{note} at {frame}");
    }
}
