//! Note Cycle in the engine and on the bench (`docs/design/note-cycle.md`,
//! Acceptance criteria).

use crate::clock_logic::{Port, add, play_with, rises, song_of, spans};
use kudelma_core::audio_input::input_ring;
use kudelma_core::testing::output_high;
use kudelma_core::{
    Controller, EngineConfig, ModuleId, Note, Notes, PhraseState, SlotData, TimeSignature, TransportSettings, data,
    input, output, param,
};
use kudelma_modules::logic::LOGIC;
use kudelma_modules::math::CONSTANT;
use kudelma_modules::osc::OSCILLATOR;
use kudelma_modules::seq::NOTE_CYCLE;
use kudelma_modules::{io, phase, transport};
use kudelma_test::{Harness, Render, Signal};
use std::cell::RefCell;
use std::sync::Arc;

/// Frames in a beat at the tempo of these tests, 240 BPM at 48 kHz.
const BEAT: usize = 12_000;

/// The longest gate that is a trigger, in frames: 1 ms.
const TRIGGER: usize = 48;

/// A clip of notes, each a pitch in semitones, a start, and a length in beats.
fn clip(notes: &[(f32, f32, f32)]) -> SlotData {
    let note = |&(semitones, start, length): &(f32, f32, f32)| Note {
        pitch: semitones / 120.0,
        start,
        length,
        velocity: 1.0,
        chance: 1.0,
    };
    let (clip, cut) = Notes::new(notes.iter().map(note).collect());
    assert!(cut.is_nothing());
    SlotData::Notes(Arc::new(clip))
}

/// Adds a Note Cycle of one voice, whose phrase of one bar is `notes`.
fn cycle(c: &mut Controller, notes: &[(f32, f32, f32)]) -> ModuleId {
    let cycle = add(
        c,
        &NOTE_CYCLE,
        &[(param!(NOTE_CYCLE, "length"), 1.0), (param!(NOTE_CYCLE, "voices"), 1.0)],
    );
    c.set_data(cycle, data!(NOTE_CYCLE, "clip").index(), clip(notes))
        .unwrap();
    cycle
}

/// Sets the patch's Transport to 240 BPM and bars of one beat, so a bar is
/// [`BEAT`] frames.
fn short_bars(c: &mut Controller) {
    let transport = match c.transport_module() {
        Some(transport) => transport,
        None => add(c, &transport::TRANSPORT, &[]),
    };
    c.set(transport, param!(transport::TRANSPORT, "tempo"), 240.0).unwrap();
    c.set(transport, param!(transport::TRANSPORT, "beats"), 1.0).unwrap();
}

/// The number of 1-Sample Delays on the shortest way from the End of `cycle` to
/// its Play, in the patch as it was compiled.
pub(crate) fn delays_to_play(c: &Controller, cycle: ModuleId) -> usize {
    let graph = c.graph();
    let is_delay = |module| {
        graph
            .node(module)
            .is_some_and(|node| node.descriptor.id == io::UNIT_DELAY.id)
    };
    let end = output!(NOTE_CYCLE, "end").index();
    let play = input!(NOTE_CYCLE, "play").index();
    let mut reached = vec![cycle];
    let mut seen = vec![];
    // All that is reached with one number of delays, then with one more.
    for delays in 0.. {
        let mut next = Vec::new();
        assert!(!reached.is_empty(), "the end reaches its Play");
        while let Some(module) = reached.pop() {
            for (from, to) in graph.cables().filter(|(from, _)| from.module == module) {
                if module == cycle && from.port != end || seen.contains(&to.module) {
                    continue;
                }
                if to.module == cycle && to.port == play {
                    return delays;
                }
                seen.push(to.module);
                if is_delay(to.module) { &mut next } else { &mut reached }.push(to.module);
            }
        }
        reached = next;
    }
    unreachable!("the loop returns")
}

/// The worked example of the arrangement, with a Note Cycle for each loop: A1 A2
/// A1 A2, B1 B2 B1 B2, and again, two rounds of its loop for each. No cycle
/// strikes a note after its last loop, no Play gate is 1 ms or shorter, and the
/// one delay from an End to a Play is less than a new loop waits.
#[test]
fn cycles_take_turns_and_strike_no_note_twice() {
    const BARS: usize = 18;
    let input = vec![0.0; BARS * BEAT];
    for block in [77, 512] {
        let build = |c: &mut Controller, _: ModuleId| {
            let cycles = RefCell::new(Vec::new());
            let plays = song_of(c, |c, (select, gate)| -> Port {
                // The first note is on the beat, where a late Play would strike it.
                let cycle = cycle(c, &[(0.0, 0.0, 0.25), (7.0, 0.5, 0.25)]);
                c.connect_ports(select, gate, cycle, input!(NOTE_CYCLE, "play"))
                    .unwrap();
                cycles.borrow_mut().push(cycle);
                (cycle, output!(NOTE_CYCLE, "end"))
            });
            short_bars(c);
            let cycles = cycles.into_inner();
            let gates = cycles.iter().map(|&c| (c, output!(NOTE_CYCLE, "gate")));
            let mut outputs = plays;
            outputs.extend(gates);
            c.commit().unwrap();
            assert_eq!(c.last_report().inserted_delays().count(), 0, "all delays are by hand");
            for &cycle in &cycles {
                assert_eq!(delays_to_play(c, cycle), 1);
            }
            outputs
        };
        let out = play_with(block, &input, build, &[], |_, _| {});
        let (plays, gates) = out.split_at(4);
        let turns: [&[usize]; 4] = [&[0, 4, 16], &[2, 6], &[8, 12], &[10, 14]];
        for (number, starts) in turns.iter().enumerate() {
            for (from, to) in spans(&plays[number]) {
                assert!(to - from > TRIGGER, "loop {number}: Play is high from {from} to {to}");
            }
            // Four notes in the two rounds of a turn.
            let near: Vec<usize> = rises(&gates[number])
                .iter()
                .map(|&frame| (frame + 20) * 2 / BEAT)
                .collect();
            let expected: Vec<usize> = starts.iter().flat_map(|bar| 2 * bar..2 * bar + 4).collect();
            assert_eq!(
                near,
                expected,
                "loop {number}, block {block}: {:?}",
                rises(&gates[number])
            );
        }
        let high = |gate: &Vec<f32>, frame: usize| output_high(gate[frame]);
        for frame in 0..input.len() {
            assert!(
                gates.iter().filter(|gate| high(gate, frame)).count() <= 1,
                "frame {frame}"
            );
        }
    }
}

/// The transport of the bench tests: 240 BPM, in bars of one beat.
fn running() -> TransportSettings {
    TransportSettings {
        tempo: 240.0,
        running: true,
        time_signature: TimeSignature::new(1, 4),
    }
}

/// A Note Cycle on the bench, whose phrase is one bar of one beat: `notes`, on
/// one voice each.
fn bench(notes: &[(f32, f32, f32)], frames: usize) -> Harness {
    Harness::new(&NOTE_CYCLE)
        .param(param!(NOTE_CYCLE, "voices"), 4.0)
        .frames(frames)
        .transport(running())
        .param(param!(NOTE_CYCLE, "length"), 1.0)
        .data(data!(NOTE_CYCLE, "clip"), clip(notes))
}

/// The frames where voice `voice` is struck, with the pitch in semitones.
fn strikes(render: &Render, voice: usize) -> Vec<(usize, i32)> {
    let pitch = render.voice_output(output!(NOTE_CYCLE, "pitch"), voice, 0);
    rises(render.voice_output(output!(NOTE_CYCLE, "gate"), voice, 0))
        .into_iter()
        .map(|frame| (frame, (pitch[frame] * 120.0).round() as i32))
        .collect()
}

/// The strikes of all voices, in order.
fn notes(render: &Render) -> Vec<(usize, i32)> {
    let mut notes: Vec<_> = (0..4).flat_map(|voice| strikes(render, voice)).collect();
    notes.sort_unstable();
    notes
}

/// The frames where the End fires.
fn ends(render: &Render) -> Vec<usize> {
    rises(render.output(output!(NOTE_CYCLE, "end")))
}

/// Whether any note sounds on `frame`.
fn sounds(render: &Render, frame: usize) -> bool {
    (0..4).any(|voice| output_high(render.voice_output(output!(NOTE_CYCLE, "gate"), voice, 0)[frame]))
}

/// A gate that is high from one frame to another, more than once.
fn gate(spans: &'static [(usize, usize)]) -> Signal {
    Signal::from_fn(move |frame| f32::from(u8::from(spans.iter().any(|&(a, b)| (a..b).contains(&frame)))))
}

/// A phrase with a note at its start and one in its middle.
const TWO: &[(f32, f32, f32)] = &[(0.0, 0.0, 0.25), (7.0, 0.5, 0.25)];

/// A pitch of -0 is the pitch 0: a note at one takes the voice of a note at the
/// other, and no gate stays high after the second one ends.
#[test]
fn both_zeros_are_one_pitch() {
    for [first, second] in [[0.0, -0.0], [-0.0, 0.0]] {
        let render = bench(&[(first, 0.0, 0.5), (second, 0.25, 0.5)], BEAT)
            .param(param!(NOTE_CYCLE, "loop"), 0.0)
            .check_block_sizes();
        // The second takes the voice again, after its gate is low for a frame.
        assert_eq!(notes(&render), [(0, 0), (BEAT / 4 + 1, 0)], "{first} then {second}");
        assert!(sounds(&render, BEAT * 3 / 4 - 1));
        assert!(
            !sounds(&render, BEAT * 3 / 4 + 1),
            "{first} then {second}: a gate stays high"
        );
    }
}

/// With nothing in Play, a Phase Span over the same bars plays the same samples
/// as no cable, in the same frames, over the loop point and after a reset.
#[test]
fn a_phase_span_is_the_same_as_no_cable() {
    let input = vec![0.0; 9 * BEAT];
    let build = |c: &mut Controller, _: ModuleId| {
        // The third of a beat has no exact number, so a rounding would show.
        let notes = [(0.0, 0.0, 0.3), (4.0, 1.0 / 3.0, 0.5), (7.0, 1.7, 1.0), (9.0, 2.0, 0.4)];
        let bars = 3.0;
        let mut outputs = Vec::new();
        for spanned in [false, true] {
            let cycle = cycle(c, &notes);
            c.set(cycle, param!(NOTE_CYCLE, "length"), bars).unwrap();
            if spanned {
                let span = add(c, &phase::SPAN, &[(param!(phase::SPAN, "bars"), bars)]);
                c.connect_ports(span, output!(phase::SPAN, "phase"), cycle, input!(NOTE_CYCLE, "phase"))
                    .unwrap();
            }
            for output in [
                output!(NOTE_CYCLE, "gate"),
                output!(NOTE_CYCLE, "pitch"),
                output!(NOTE_CYCLE, "end"),
            ] {
                outputs.push((cycle, output));
            }
        }
        short_bars(c);
        outputs
    };
    for block in [1, 77, 512] {
        let out = play_with(block, &input, build, &[7 * BEAT + 100], |_, c| {
            c.reset_transport().unwrap()
        });
        assert!(rises(&out[0]).len() > 9, "{:?}", rises(&out[0]));
        for port in 0..3 {
            assert!(out[port] == out[port + 3], "output {port}, block {block}");
        }
    }
}

/// One slow ramp plays the whole phrase once, also while the transport is
/// stopped, and a falling one plays it backward: each note starts at its end.
#[test]
fn a_ramp_plays_the_phrase_either_way() {
    const FRAMES: usize = 4_000;
    let stopped = TransportSettings {
        running: false,
        ..running()
    };
    let play = |falls: bool| {
        bench(TWO, FRAMES)
            .transport(stopped)
            .input(
                input!(NOTE_CYCLE, "phase"),
                Signal::from_fn(move |frame| {
                    let at = (frame as f32 + 0.5) / FRAMES as f32;
                    if falls { 1.0 - at } else { at }
                }),
            )
            .check_block_sizes()
    };
    let up = play(false);
    assert_eq!(notes(&up), [(0, 0), (2_000, 7)]);
    assert!(sounds(&up, 2_999) && !sounds(&up, 3_000));
    let down = play(true);
    assert_eq!(notes(&down), [(1_000, 7), (3_000, 0)]);
    assert!(sounds(&down, 1_999) && !sounds(&down, 2_000));
    assert_eq!((ends(&up), ends(&down)), (vec![], vec![]), "a cable that does not wrap");
}

/// A cable that wraps fires the End either way, and Play opens and closes its
/// notes. A note that is under the place when Play opens plays its rest.
#[test]
fn play_opens_the_notes_of_a_cable() {
    let render = bench(&[(0.0, 0.0, 0.75)], 3_000)
        .input(
            input!(NOTE_CYCLE, "phase"),
            Signal::from_fn(|frame| {
                // Up to the middle of the second loop, and back.
                let way = if frame < 1_500 { frame } else { 3_000 - frame };
                (way % 1_000) as f32 / 1_000.0
            }),
        )
        .input(input!(NOTE_CYCLE, "play"), gate(&[(300, 500), (1_200, 3_000)]))
        .check_block_sizes();
    assert_eq!(ends(&render), [1_000, 2_001]);
    // Open at 300 and 1,200, on through the turn, and then from the end of the
    // note in the first loop.
    assert_eq!(notes(&render), [(300, 0), (1_200, 0), (2_250, 0)]);
    assert!(sounds(&render, 1_999) && !sounds(&render, 2_001));
    assert!(sounds(&render, 499) && !sounds(&render, 500));
}

/// The frames of notes, and of Ends, over 3 bars for a signal in Play.
fn played(play: Signal, loops: bool) -> (Vec<usize>, Vec<usize>) {
    let render = bench(TWO, 3 * BEAT)
        .input(input!(NOTE_CYCLE, "play"), play)
        .param(param!(NOTE_CYCLE, "loop"), f32::from(u8::from(loops)))
        .check_block_sizes();
    let frames = notes(&render).into_iter().map(|(frame, _)| frame).collect();
    (frames, ends(&render))
}

/// A trigger plays the phrase once, whatever Loop says. A gate goes round with
/// Loop on, and its fall ends the notes; with Loop off it plays once, to the
/// end also after it falls. A new rise starts the phrase again.
#[test]
fn play_starts_the_phrase() {
    const HALF: usize = BEAT / 2;
    // On the beat, so each phrase begins there.
    const START: usize = BEAT;
    let once = (vec![START, START + HALF], vec![START + BEAT]);
    for loops in [false, true] {
        assert_eq!(
            played(gate(&[(START, START + 1)]), loops),
            once,
            "a trigger, loop {loops}"
        );
    }
    assert_eq!(
        played(gate(&[(START, START + 3 * HALF)]), false),
        once,
        "held past its end"
    );
    assert_eq!(
        played(gate(&[(START, START + 100)]), false),
        once,
        "it plays to its end"
    );
    // The loop at 2 waits 10 frames, and the fall ends it.
    let round = (vec![START, START + HALF, START + BEAT + 10], vec![START + BEAT]);
    assert_eq!(played(gate(&[(START, START + BEAT + 100)]), true), round);
    let cut = bench(TWO, 3 * BEAT)
        .input(input!(NOTE_CYCLE, "play"), gate(&[(START, START + 1_000)]))
        .render();
    assert!(sounds(&cut, START + 999) && !sounds(&cut, START + 1_000));
    assert_eq!((notes(&cut).len(), ends(&cut)), (1, vec![]));
    // A second trigger inside the first run.
    let again = played(gate(&[(START, START + 1), (START + 7_000, START + 7_001)]), true);
    let second = START + 7_000;
    assert_eq!(
        again,
        (vec![START, START + HALF, second, second + HALF], vec![second + BEAT])
    );
}

/// A gate of 1 ms is a trigger, and one a frame longer is not. A Reset between
/// the rise and the fall makes it a gate.
#[test]
fn a_gate_of_one_millisecond_is_a_trigger() {
    let (trigger, _) = played(gate(&[(BEAT, BEAT + TRIGGER)]), true);
    assert_eq!(trigger, [BEAT, BEAT + BEAT / 2]);
    let (longer, _) = played(gate(&[(BEAT, BEAT + TRIGGER + 1)]), true);
    assert_eq!(longer, [BEAT]);
    let reset = bench(TWO, 3 * BEAT)
        .input(input!(NOTE_CYCLE, "play"), gate(&[(BEAT, BEAT + 20)]))
        .input(input!(NOTE_CYCLE, "reset"), gate(&[(BEAT + 10, BEAT + 11)]))
        .check_block_sizes();
    assert!(sounds(&reset, BEAT + 19) && !sounds(&reset, BEAT + 21));
    assert_eq!(ends(&reset), [0; 0]);
}

/// With nothing in Play, the phrase starts at bar 1, and again on each Reset. A
/// Reset while Play is low ends a run.
#[test]
fn a_reset_starts_the_phrase_again() {
    let render = bench(TWO, 2 * BEAT)
        .input(input!(NOTE_CYCLE, "reset"), gate(&[(1_000, 1_001)]))
        .check_block_sizes();
    let half = BEAT / 2;
    let on = 1_000;
    let again = [(0, 0), (on, 0), (on + half, 7), (on + BEAT, 0), (on + BEAT + half, 7)];
    // The strike at the Reset is one frame late, as its pitch sounds then.
    let frames: Vec<_> = notes(&render)
        .iter()
        .map(|&(frame, pitch)| (frame / 10 * 10, pitch))
        .collect();
    assert_eq!(frames, again);
    let ended = bench(TWO, 2 * BEAT)
        .input(input!(NOTE_CYCLE, "play"), gate(&[(0, 1)]))
        .input(input!(NOTE_CYCLE, "reset"), gate(&[(1_000, 1_001)]))
        .check_block_sizes();
    assert!(!sounds(&ended, 1_000));
    assert_eq!((notes(&ended).len(), ends(&ended)), (1, vec![]));
}

/// A rise while the transport is stopped waits at the beginning. A stop ends the
/// notes, and when the transport runs again a note under the place sounds.
#[test]
fn a_stopped_phrase_waits() {
    let stopped = TransportSettings {
        running: false,
        ..running()
    };
    let seconds = |frames: usize| frames as f64 / 48_000.0;
    let waits = bench(TWO, 2 * BEAT)
        .transport(stopped)
        .transport_at(seconds(5_000), running())
        .input(input!(NOTE_CYCLE, "play"), gate(&[(1_000, 1_001)]))
        .check_block_sizes();
    assert_eq!(notes(&waits), [(5_000, 0), (5_000 + BEAT / 2, 7)]);
    let paused = bench(&[(0.0, 0.0, 0.75)], 2 * BEAT)
        .transport_at(seconds(2_000), stopped)
        .transport_at(seconds(4_000), running())
        .check_block_sizes();
    assert_eq!(notes(&paused)[..2], [(0, 0), (4_000, 0)]);
    assert!(sounds(&paused, 1_999) && !sounds(&paused, 2_000));
    assert!(sounds(&paused, 2_000 + 8_999) && !sounds(&paused, 2_000 + 9_001));
}

/// Two Note Cycles that start each other through their Ends, 100 times: each
/// ends on the exact frame of its bar line, so no part of a frame adds up. The
/// beat here is not a whole number of frames.
#[test]
fn cycles_that_start_each_other_stay_on_the_line() {
    const TEMPO: f32 = 299.0;
    const TURNS: usize = 101;
    let beat = 48_000.0 * 60.0 / f64::from(TEMPO);
    let mut input = vec![0.0; (beat * (TURNS as f64 + 0.5)) as usize];
    input[0] = 1.0;
    let build = |c: &mut Controller, source: ModuleId| {
        let (a, b) = (cycle(c, TWO), cycle(c, TWO));
        let start = add(c, &LOGIC, &[(param!(LOGIC, "mode"), 1.0)]);
        let (end, play) = (output!(NOTE_CYCLE, "end"), input!(NOTE_CYCLE, "play"));
        c.connect_ports(source, output!(io::AUDIO_IN, "out"), start, input!(LOGIC, "a"))
            .unwrap();
        c.connect_ports(b, end, start, input!(LOGIC, "b")).unwrap();
        c.connect_ports(start, output!(LOGIC, "out"), a, play).unwrap();
        c.connect_ports(a, end, b, play).unwrap();
        short_bars(c);
        let transport = c.transport_module().unwrap();
        c.set(transport, param!(transport::TRANSPORT, "tempo"), TEMPO).unwrap();
        vec![(a, end), (b, end)]
    };
    let out = play_with(512, &input, build, &[], |_, _| {});
    let mut ends: Vec<usize> = out.iter().flat_map(|end| rises(end)).collect();
    ends.sort_unstable();
    let lines: Vec<usize> = (1..=TURNS).map(|bar| (bar as f64 * beat).ceil() as usize).collect();
    assert_eq!(ends, lines);
}

/// Of notes with a chance of half, some play, and a Reset plays the same ones
/// again. Another seed plays others.
#[test]
fn chance_is_the_same_after_a_reset() {
    let clip = Notes::new(
        (0..32_u8)
            .map(|index| Note {
                pitch: 0.0,
                start: f32::from(index) / 8.0,
                length: 0.1,
                velocity: 1.0,
                chance: 0.5,
            })
            .collect(),
    );
    let play = |seed: f32| {
        let render = Harness::new(&NOTE_CYCLE)
            .frames(8 * BEAT)
            .transport(running())
            .param(param!(NOTE_CYCLE, "length"), 4.0)
            .param(param!(NOTE_CYCLE, "voices"), 1.0)
            .param(param!(NOTE_CYCLE, "seed"), seed)
            .data(data!(NOTE_CYCLE, "clip"), SlotData::Notes(Arc::new(clip.0.clone())))
            .transport_reset_at(1.0)
            .check_block_sizes();
        let frames = rises(render.output(output!(NOTE_CYCLE, "gate")));
        let (first, second): (Vec<_>, Vec<_>) = frames.into_iter().partition(|&frame| frame < 4 * BEAT);
        assert!((8..=24).contains(&first.len()), "{first:?}");
        assert_eq!(second.iter().map(|frame| frame - 4 * BEAT).collect::<Vec<_>>(), first);
        first
    };
    assert_ne!(play(1.0), play(2.0));
}

/// A new Note Cycle sounds in a synth with no other cable and no edit.
#[test]
fn a_new_cycle_plays_a_synth() {
    let input = vec![0.0; 24_000];
    let build = |c: &mut Controller, _: ModuleId| {
        let cycle = add(c, &NOTE_CYCLE, &[]);
        let voice = add(c, &OSCILLATOR, &[]);
        c.connect_ports(cycle, output!(NOTE_CYCLE, "pitch"), voice, input!(OSCILLATOR, "pitch"))
            .unwrap();
        vec![(cycle, output!(NOTE_CYCLE, "gate"))]
    };
    let out = play_with(512, &input, build, &[], |_, _| {});
    assert!(output_high(out[0][10]), "a note sounds from the first beat");
}

/// The phrase that a new module holds, by its strikes: a tune over two long bass
/// notes, in two bars, with every note inside them.
#[test]
fn a_new_cycle_holds_two_bars() {
    let render = Harness::new(&NOTE_CYCLE)
        .param(param!(NOTE_CYCLE, "voices"), 4.0)
        .seconds(8.0)
        .transport(TransportSettings {
            running: true,
            ..TransportSettings::default()
        })
        .render();
    let notes: Vec<_> = notes(&render)
        .into_iter()
        .map(|(frame, pitch)| (frame / 12_000, pitch))
        .collect();
    let phrase = [
        (0, -12),
        (0, 4),
        (2, 7),
        (3, 9),
        (6, 7),
        (8, -7),
        (8, 4),
        (10, 2),
        (11, 0),
    ];
    let twice: Vec<_> = phrase
        .into_iter()
        .chain(phrase.map(|(at, pitch)| (at + 16, pitch)))
        .collect();
    assert_eq!(notes, twice);
    assert_eq!(ends(&render), [192_000]);
}

/// A chance of half on each of 32 notes, along a cable in Phase: the Reset input
/// is not used there, so a trigger in it changes no note.
#[test]
fn a_reset_does_nothing_under_a_phase_cable() {
    let (clip, _) = Notes::new(
        (0..32_u8)
            .map(|index| Note {
                pitch: 0.0,
                start: f32::from(index) / 32.0,
                length: 0.02,
                velocity: 1.0,
                chance: 0.5,
            })
            .collect(),
    );
    let play = |resets: &'static [(usize, usize)]| {
        let render = bench(&[], 3_200)
            .data(data!(NOTE_CYCLE, "clip"), SlotData::Notes(Arc::new(clip.clone())))
            .input(
                input!(NOTE_CYCLE, "phase"),
                Signal::from_fn(|frame| frame as f32 / 3_200.0),
            )
            .input(input!(NOTE_CYCLE, "reset"), gate(resets))
            .check_block_sizes();
        notes(&render)
    };
    let without = play(&[]);
    assert!((8..=24).contains(&without.len()), "{without:?}");
    assert_eq!(play(&[(1_010, 1_011), (1_710, 1_711)]), without);
}

/// The read-out says the place, and which notes a voice plays: with one voice,
/// only the newer of two. It stands still with the transport.
#[test]
fn the_read_out_says_the_place_and_the_notes() {
    let config = EngineConfig::with_sample_rate(48_000.0);
    let mut parts = kudelma_core::create_engine(kudelma_modules::registry(), config);
    let c = &mut parts.controller;
    let id = cycle(c, &[(0.0, 0.0, 1.0), (7.0, 0.5, 0.25)]);
    short_bars(c);
    c.commit().unwrap();
    let mut frames = |count: usize| {
        let (mut left, mut right) = (vec![0.0; count], vec![0.0; count]);
        parts.engine.process(&mut left, &mut right);
    };
    let c = &parts.controller;
    let state = || {
        let mut words = [0; PhraseState::WORDS];
        c.readout(id, &mut words);
        PhraseState::read(&words)
    };
    frames(BEAT / 4);
    let first = state();
    assert!((first.place - 0.25).abs() < 1e-3, "{}", first.place);
    assert_eq!([first.sounds(0), first.sounds(1)], [true, false]);
    frames(3 * BEAT / 8);
    let second = state();
    assert_eq!([second.sounds(0), second.sounds(1)], [false, true]);
    frames(BEAT / 4);
    assert_eq!(
        [state().sounds(0), state().sounds(1)],
        [true, false],
        "the longer note comes back"
    );
}

/// The notes a read-out lights are the ones under its place, with a cable in
/// Phase, forward and backward. While Play is low the place still follows the
/// cable, and no note is lit.
#[test]
fn a_read_out_lights_the_notes_under_its_place() {
    let config = EngineConfig::with_sample_rate(48_000.0);
    let mut parts = kudelma_core::create_engine(kudelma_modules::registry(), config);
    let c = &mut parts.controller;
    let id = cycle(c, &[(0.0, 0.0, 1.0), (7.0, 0.25, 0.25), (4.0, 0.5, 0.25)]);
    c.set(id, param!(NOTE_CYCLE, "voices"), 8.0).unwrap();
    let value = param!(CONSTANT, "value");
    let [phase, play] = [0.1, 1.0].map(|start| add(c, &CONSTANT, &[(value, start)]));
    for (source, input) in [(phase, input!(NOTE_CYCLE, "phase")), (play, input!(NOTE_CYCLE, "play"))] {
        c.connect_ports(source, output!(CONSTANT, "out"), id, input).unwrap();
    }
    short_bars(c);
    c.commit().unwrap();
    let steps = [
        (0.1, 1.0, [true, false, false]),
        (0.3, 1.0, [true, true, false]),
        (0.6, 1.0, [true, false, true]),
        (0.9, 1.0, [true, false, false]),
        (0.6, 1.0, [true, false, true]),
        (0.6, 0.0, [false; 3]),
        (0.3, 0.0, [false; 3]),
        (0.3, 1.0, [true, true, false]),
    ];
    for (place, open, lit) in steps {
        let c = &mut parts.controller;
        c.set(phase, value, place).unwrap();
        c.set(play, value, open).unwrap();
        // Longer than the Constants glide.
        let (mut left, mut right) = (vec![0.0; BEAT], vec![0.0; BEAT]);
        parts.engine.process(&mut left, &mut right);
        let mut words = [0; PhraseState::WORDS];
        parts.controller.readout(id, &mut words);
        let state = PhraseState::read(&words);
        assert!((state.place - place).abs() < 1e-3, "{} at {place}", state.place);
        assert_eq!([0, 1, 2].map(|note| state.sounds(note)), lit, "at {place}, Play {open}");
    }
}

/// Another note under a gate that stays high reaches the read-out, though the
/// place ends each block where it was: one block takes the phase on until the
/// first note is out, and back into it, so the first is now the newer one.
#[test]
fn a_read_out_follows_the_note_while_the_place_stands() {
    const BLOCK: usize = 512;
    let ramp = |from: f32, to: f32, frames: usize| {
        (1..=frames).map(move |frame| from + (to - from) * frame as f32 / frames as f32)
    };
    let sweep: Vec<f32> = ramp(0.0, 0.5, BLOCK)
        .chain(ramp(0.5, 0.8, BLOCK / 2))
        .chain(ramp(0.8, 0.5, BLOCK / 2))
        .collect();
    let config = EngineConfig {
        // The whole sweep is one call of the module.
        max_block: BLOCK,
        ..EngineConfig::with_sample_rate(48_000.0)
    };
    let mut parts = kudelma_core::create_engine(kudelma_modules::registry(), config);
    let (mut writer, reader) = input_ring(sweep.len(), 1);
    assert!(sweep.iter().all(|&phase| writer.push([phase; 8])));
    let c = &mut parts.controller;
    c.set_audio_input(Some(reader)).unwrap();
    let source = c.add_module(&io::AUDIO_IN).unwrap();
    let id = cycle(c, &[(0.0, 0.0, 0.6), (7.0, 0.3, 0.7)]);
    c.connect_ports(source, output!(io::AUDIO_IN, "out"), id, input!(NOTE_CYCLE, "phase"))
        .unwrap();
    short_bars(c);
    c.commit().unwrap();
    let mut block = || {
        let (mut left, mut right) = (vec![0.0; BLOCK], vec![0.0; BLOCK]);
        parts.engine.process(&mut left, &mut right);
        let mut words = [0; PhraseState::WORDS];
        parts.controller.readout(id, &mut words);
        let state = PhraseState::read(&words);
        (state.place, [state.sounds(0), state.sounds(1)])
    };
    assert_eq!(block(), (0.5, [false, true]));
    assert_eq!(block(), (0.5, [true, false]));
}

/// Play falls while a cable plays the phrase. With that cable taken out the
/// phrase is silent, and it plays again when Play rises.
#[test]
fn a_phase_cable_taken_out_leaves_a_low_play_silent() {
    let config = EngineConfig::with_sample_rate(48_000.0);
    let mut parts = kudelma_core::create_engine(kudelma_modules::registry(), config);
    let c = &mut parts.controller;
    let id = cycle(c, &[(0.0, 0.0, 1.0)]);
    let value = param!(CONSTANT, "value");
    let [phase, play] = [0.5, 1.0].map(|start| add(c, &CONSTANT, &[(value, start)]));
    c.connect_ports(play, output!(CONSTANT, "out"), id, input!(NOTE_CYCLE, "play"))
        .unwrap();
    short_bars(c);
    c.commit().unwrap();
    let mut sounds_after = |change: &dyn Fn(&mut Controller)| {
        change(&mut parts.controller);
        // Longer than the Constants glide.
        let (mut left, mut right) = (vec![0.0; BEAT], vec![0.0; BEAT]);
        parts.engine.process(&mut left, &mut right);
        let mut words = [0; PhraseState::WORDS];
        parts.controller.readout(id, &mut words);
        PhraseState::read(&words).sounds(0)
    };
    let (from, to) = (output!(CONSTANT, "out"), input!(NOTE_CYCLE, "phase"));
    assert!(sounds_after(&|_| {}), "its own phase plays");
    let cable = |c: &mut Controller| {
        c.connect_ports(phase, from, id, to).unwrap();
        c.commit().unwrap();
    };
    assert!(sounds_after(&cable), "the cable plays");
    let set = |c: &mut Controller, open: f32| {
        c.set(play, value, open).unwrap();
    };
    assert!(!sounds_after(&|c| set(c, 0.0)), "Play fell");
    let out = |c: &mut Controller| {
        let input = c.input(id, to).unwrap();
        c.disconnect(input).unwrap();
        c.commit().unwrap();
    };
    assert!(!sounds_after(&out), "the cable is out, and Play is low");
    assert!(sounds_after(&|c| set(c, 1.0)), "Play rose");
}

/// A note that the player draws sounds at once, for 0.3 s, with its pitch and
/// velocity, also while the transport is stopped. A next one takes its place.
#[test]
fn a_heard_note_sounds_while_stopped() {
    let input = vec![0.0; 48_000];
    let heard = |semitones: f32| Note {
        pitch: semitones / 120.0,
        start: 3.0,
        length: 0.1,
        velocity: 0.5,
        chance: 0.0,
    };
    let mut before: Option<Vec<Vec<f32>>> = None;
    for block in [1, 77, 512] {
        let id = std::cell::Cell::new(None);
        let build = |c: &mut Controller, _: ModuleId| {
            let cycle = cycle(c, &[(0.0, 0.0, 1.0)]);
            let transport = add(c, &transport::TRANSPORT, &[]);
            c.set(transport, param!(transport::TRANSPORT, "run"), 0.0).unwrap();
            id.set(Some(cycle));
            vec![
                (cycle, output!(NOTE_CYCLE, "gate")),
                (cycle, output!(NOTE_CYCLE, "pitch")),
                (cycle, output!(NOTE_CYCLE, "velocity")),
            ]
        };
        let out = play_with(block, &input, build, &[1_000, 30_000, 33_000], |frame, c| {
            let semitones = if frame == 33_000 { 7.0 } else { 4.0 };
            c.hear(id.get().unwrap(), heard(semitones)).unwrap();
        });
        let high = spans(&out[0]);
        let last = high.last().copied().unwrap();
        assert_eq!(high[0], (1_000, 15_400), "block {block}");
        assert_eq!(high[1].0, 30_000);
        assert_eq!(last.1, 33_000 + 14_400, "the next one has its whole time");
        assert!((out[1][2_000] - 4.0 / 120.0).abs() < 1e-6);
        assert!((out[1][40_000] - 7.0 / 120.0).abs() < 1e-6);
        assert_eq!(out[2][2_000], 0.5);
        if let Some(before) = &before {
            assert_eq!(&out, before, "block {block}");
        }
        before = Some(out);
    }
}

/// A heard note beside the phrase changes none of the phrase's own notes, and
/// none of its chances.
#[test]
fn a_heard_note_leaves_the_phrase_alone() {
    let strikes = |hears: bool| {
        let input = vec![0.0; 8 * BEAT];
        let id = std::cell::Cell::new(None);
        let build = |c: &mut Controller, _: ModuleId| {
            let cycle = add(
                c,
                &NOTE_CYCLE,
                &[(param!(NOTE_CYCLE, "length"), 1.0), (param!(NOTE_CYCLE, "voices"), 4.0)],
            );
            let notes = (0..8_u8).map(|index| Note {
                pitch: 0.0,
                start: f32::from(index) / 8.0,
                length: 0.05,
                velocity: 1.0,
                chance: 0.5,
            });
            let clip = SlotData::Notes(Arc::new(Notes::new(notes.collect()).0));
            c.set_data(cycle, data!(NOTE_CYCLE, "clip").index(), clip).unwrap();
            short_bars(c);
            id.set(Some(cycle));
            vec![(cycle, output!(NOTE_CYCLE, "end"))]
        };
        let mut states = Vec::new();
        let mut heard = 0;
        let at: Vec<usize> = (1..64).map(|step| step * BEAT / 8 + 100).collect();
        let _ = play_with(512, &input, build, &at, |_, c| {
            let mut words = [0; PhraseState::WORDS];
            c.readout(id.get().unwrap(), &mut words);
            let state = PhraseState::read(&words);
            states.push((0..8).map(|note| state.sounds(note)).collect::<Vec<_>>());
            if hears && states.len() % 3 == 0 {
                heard += 1;
                let note = Note {
                    pitch: 0.05,
                    start: 0.0,
                    length: 1.0,
                    velocity: 1.0,
                    chance: 1.0,
                };
                c.hear(id.get().unwrap(), note).unwrap();
            }
        });
        assert_eq!(heard, if hears { 21 } else { 0 });
        states
    };
    let alone = strikes(false);
    assert!(alone.iter().flatten().any(|sounds| *sounds));
    assert_eq!(strikes(true), alone);
}

/// With one voice a heard note takes it from the phrase's own long note, which
/// comes back as the heard one ends.
#[test]
fn a_heard_note_gives_the_one_voice_back() {
    let input = vec![0.0; 40_000];
    let id = std::cell::Cell::new(None);
    let build = |c: &mut Controller, _: ModuleId| {
        let cycle = cycle(c, &[(0.0, 0.0, 4.0)]);
        c.set(cycle, param!(NOTE_CYCLE, "length"), 4.0).unwrap();
        short_bars(c);
        id.set(Some(cycle));
        vec![
            (cycle, output!(NOTE_CYCLE, "pitch")),
            (cycle, output!(NOTE_CYCLE, "gate")),
        ]
    };
    let out = play_with(512, &input, build, &[6_000], |_, c| {
        let note = Note {
            pitch: 4.0 / 120.0,
            start: 0.0,
            length: 1.0,
            velocity: 1.0,
            chance: 1.0,
        };
        c.hear(id.get().unwrap(), note).unwrap();
    });
    for (frame, semitones) in [(5_000, 0.0), (7_000, 4.0), (20_000, 4.0), (21_000, 0.0), (39_000, 0.0)] {
        assert!((out[0][frame] - semitones / 120.0).abs() < 1e-6, "frame {frame}");
        assert!(output_high(out[1][frame]), "frame {frame}");
    }
}

/// A reset ends a heard note.
#[test]
fn a_reset_ends_a_heard_note() {
    let input = vec![0.0; 10_000];
    let id = std::cell::Cell::new(None);
    let build = |c: &mut Controller, _: ModuleId| {
        let cycle = cycle(c, &[]);
        id.set(Some(cycle));
        vec![(cycle, output!(NOTE_CYCLE, "gate"))]
    };
    let out = play_with(512, &input, build, &[1_000, 5_000], |frame, c| {
        let id = id.get().unwrap();
        if frame == 1_000 {
            let note = Note {
                pitch: 0.0,
                start: 0.0,
                length: 1.0,
                velocity: 1.0,
                chance: 1.0,
            };
            c.hear(id, note).unwrap();
        } else {
            c.reset_module(id).unwrap();
        }
    });
    assert_eq!(spans(&out[0]), [(1_000, 5_000)]);
}
