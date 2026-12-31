//! Phrase Sequencer in the engine and on the bench (`docs/design/phrase-sequencer.md`,
//! Rules and Acceptance criteria). Which phrase plays, and where, is also tested by
//! itself, in `src/seq/phrases/turns/tests.rs`.

use crate::clock_logic::{Port, add, play_with, rises};
use kudelma_core::testing::output_high;
use kudelma_core::{
    Controller, DataKey, ModuleId, Note, Notes, ParamKey, SlotData, TimeSignature, TransportSettings, data, input,
    output, param,
};
use kudelma_modules::lfo::LFO;
use kudelma_modules::logic::{DIVIDE, LOGIC};
use kudelma_modules::math::CONSTANT;
use kudelma_modules::seq::PHRASE_SEQUENCER as TILE;
use kudelma_modules::{io, phase, transport};
use kudelma_test::{Harness, Render, Signal};
use std::sync::Arc;

/// Frames in a beat, and in a bar, at the tempo of these tests: 240 BPM at
/// 48 kHz, in bars of one beat.
const BAR: usize = 12_000;

/// The lengths of the phrases, from A on.
const LENGTHS: [ParamKey; 4] = [
    param!(TILE, "length_a"),
    param!(TILE, "length_b"),
    param!(TILE, "length_c"),
    param!(TILE, "length_d"),
];

/// The clips of the phrases, from A on.
const CLIPS: [DataKey; 4] = [
    data!(TILE, "phrase_a"),
    data!(TILE, "phrase_b"),
    data!(TILE, "phrase_c"),
    data!(TILE, "phrase_d"),
];

/// Notes of a phrase: each a pitch in semitones, a start, and a length in beats.
type Clip = &'static [(f32, f32, f32)];

/// Phrases that say their own name: A is one note of 0 semitones at its start, B
/// of 1, C of 2, and D of 3.
const NAMED: [Clip; 4] = [
    &[(0.0, 0.0, 0.25)],
    &[(1.0, 0.0, 0.25)],
    &[(2.0, 0.0, 0.25)],
    &[(3.0, 0.0, 0.25)],
];

fn clip(notes: Clip) -> SlotData {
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

/// The transport of the bench tests.
fn running() -> TransportSettings {
    TransportSettings {
        tempo: 240.0,
        running: true,
        time_signature: TimeSignature::new(1, 4),
    }
}

/// A Phrase Sequencer of 4 voices on the bench, with these phrases, each so many
/// bars long.
fn bench(phrases: &[(Clip, f32)], frames: usize) -> Harness {
    let tile = Harness::new(&TILE)
        .frames(frames)
        .transport(running())
        .param(param!(TILE, "voices"), 4.0)
        .param(param!(TILE, "phrases"), phrases.len() as f32);
    phrases.iter().enumerate().fold(tile, |tile, (at, &(notes, bars))| {
        tile.param(LENGTHS[at], bars).data(CLIPS[at], clip(notes))
    })
}

/// Adds a Phrase Sequencer of 1 voice to a patch, as [`bench`].
fn tile(c: &mut Controller, phrases: &[(Clip, f32)]) -> ModuleId {
    let count = phrases.len() as f32;
    let tile = add(
        c,
        &TILE,
        &[(param!(TILE, "voices"), 1.0), (param!(TILE, "phrases"), count)],
    );
    for (at, &(notes, bars)) in phrases.iter().enumerate() {
        c.set(tile, LENGTHS[at], bars).unwrap();
        c.set_data(tile, CLIPS[at].index(), clip(notes)).unwrap();
    }
    tile
}

/// Sets the patch's Transport to bars of one beat, at `tempo`.
fn short_bars(c: &mut Controller, tempo: f32) -> ModuleId {
    let transport = match c.transport_module() {
        Some(transport) => transport,
        None => add(c, &transport::TRANSPORT, &[]),
    };
    c.set(transport, param!(transport::TRANSPORT, "tempo"), tempo).unwrap();
    c.set(transport, param!(transport::TRANSPORT, "beats"), 1.0).unwrap();
    transport
}

/// The gate and the pitch of `tile`.
fn notes_of(tile: ModuleId) -> [Port; 2] {
    [(tile, output!(TILE, "gate")), (tile, output!(TILE, "pitch"))]
}

/// The frames where notes are struck, with their pitch in semitones.
fn strikes(gate: &[f32], pitch: &[f32]) -> Vec<(usize, i32)> {
    let struck = |frame: usize| (frame, (pitch[frame] * 120.0).round() as i32);
    rises(gate).into_iter().map(struck).collect()
}

/// The strikes of all voices of a bench render, in order.
fn notes(render: &Render) -> Vec<(usize, i32)> {
    let voice = |voice| {
        strikes(
            render.voice_output(output!(TILE, "gate"), voice, 0),
            render.voice_output(output!(TILE, "pitch"), voice, 0),
        )
    };
    let mut notes: Vec<_> = (0..4).flat_map(voice).collect();
    notes.sort_unstable();
    notes
}

/// The pitches that sound on `frame`, in semitones.
fn sounding(render: &Render, frame: usize) -> Vec<i32> {
    let held = |&voice: &usize| output_high(render.voice_output(output!(TILE, "gate"), voice, 0)[frame]);
    let pitch = |voice| render.voice_output(output!(TILE, "pitch"), voice, 0)[frame];
    let mut held: Vec<_> = (0..4)
        .filter(held)
        .map(|voice| (pitch(voice) * 120.0).round() as i32)
        .collect();
    held.sort_unstable();
    held
}

/// A gate that is high from one frame to another, more than once.
fn gate(spans: &'static [(usize, usize)]) -> Signal {
    Signal::from_fn(move |frame| f32::from(u8::from(spans.iter().any(|&(a, b)| (a..b).contains(&frame)))))
}

/// A trigger on each of `frames`.
fn triggers(frames: &'static [usize]) -> Signal {
    Signal::from_fn(move |frame| f32::from(u8::from(frames.contains(&frame))))
}

/// A frame of the bench tests in seconds.
fn seconds(frame: usize) -> f64 {
    frame as f64 / 48_000.0
}

/// A change in the middle of held notes: with Keep place on, a pitch that both
/// phrases hold there sounds on, the other notes of A end, and those of B start.
/// With Keep place off, B starts from its beginning, so all of it is struck.
#[test]
fn held_notes_change_with_the_phrase() {
    // Each note is held over the change, at bar 1 of 2.
    let phrases: [(Clip, f32); 2] = [
        (&[(0.0, 0.0, 1.9), (4.0, 0.0, 1.9)], 2.0),
        (&[(0.0, 0.0, 1.9), (7.0, 0.0, 1.9)], 2.0),
    ];
    let play = |keep: f32| {
        bench(&phrases, 2 * BAR)
            .param(param!(TILE, "change_at"), 1.0)
            .param(param!(TILE, "keep_place"), keep)
            .input(input!(TILE, "next"), triggers(&[1_000]))
            .check_block_sizes()
    };
    let kept = play(1.0);
    assert_eq!(notes(&kept), [(0, 0), (0, 4), (BAR, 7)]);
    assert_eq!(rises(kept.output(output!(TILE, "start"))), [0], "B is in its middle");
    let begun = play(0.0);
    assert_eq!(rises(begun.output(output!(TILE, "start"))), [0, BAR]);
    assert!(notes(&begun).contains(&(BAR, 7)));
    for render in [kept, begun] {
        assert_eq!(sounding(&render, BAR - 1), [0, 4]);
        assert_eq!(sounding(&render, BAR + 2), [0, 7]);
    }
}

/// What the notes do when the transport or a setting changes under them (rule 4).
/// The phrase is 2 bars with a note from 0 to 0.75 beats and one from 1 to 1.75.
#[test]
fn notes_follow_what_moves_the_count() {
    const TWO: Clip = &[(0.0, 0.0, 0.75), (7.0, 1.0, 0.75)];
    let tile = || bench(&[(TWO, 2.0)], 3 * BAR);
    let settings = |change: fn(&mut TransportSettings)| {
        let mut settings = running();
        change(&mut settings);
        settings
    };
    // A stop ends the note, and it goes on where it was, with what is left of it.
    let stopped = tile()
        .transport_at(seconds(2_000), settings(|set| set.running = false))
        .transport_at(seconds(5_000), running())
        .check_block_sizes();
    assert_eq!(notes(&stopped)[..3], [(0, 0), (5_000, 0), (BAR + 3_000, 7)]);
    assert_eq!(
        (sounding(&stopped, 1_999), sounding(&stopped, 2_000)),
        (vec![0], vec![])
    );
    assert_eq!(
        (sounding(&stopped, 11_990), sounding(&stopped, 12_010)),
        (vec![0], vec![])
    );
    // Half the tempo from the middle of the bar: the note sounds on, and what is
    // left of the bar takes twice as long.
    let slower = tile()
        .transport_at(seconds(BAR / 2), settings(|set| set.tempo = 120.0))
        .check_block_sizes();
    let near = |frame: usize, line: usize| frame.abs_diff(line) <= 1;
    let struck = notes(&slower);
    assert_eq!((struck[0], struck[1].1), ((0, 0), 7));
    assert!(near(struck[1].0, BAR / 2 + BAR), "{struck:?}");
    assert_eq!(sounding(&slower, BAR / 2 + 100), [0]);
    // A reset starts the phrase again, by the tile's input or the transport.
    let reset = tile()
        .input(input!(TILE, "reset"), triggers(&[3_100]))
        .check_block_sizes();
    let home = tile().transport_reset_at(seconds(3_100)).check_block_sizes();
    for render in [&reset, &home] {
        // A pitch that sounds is struck again after one low sample.
        assert_eq!(notes(render)[..3], [(0, 0), (3_101, 0), (3_100 + BAR, 7)]);
    }
    // Play goes low: the notes end, and nothing more starts.
    let closed = tile()
        .input(input!(TILE, "play"), gate(&[(0, 3_000)]))
        .check_block_sizes();
    assert_eq!(notes(&closed), [(0, 0)]);
    assert_eq!((sounding(&closed, 2_999), sounding(&closed, 3_000)), (vec![0], vec![]));
    // Keep place says what a change does. Switched by itself, it does nothing.
    let kept = tile()
        .param_at(seconds(3_000), param!(TILE, "keep_place"), 1.0)
        .check_block_sizes();
    assert!(notes(&kept) == notes(&tile().render()));
}

/// A new length on the way wraps the place by it, as a jump: from beat 1.25 of 2
/// bars to beat 0.25 of 1 bar, where the first note is under the place.
#[test]
fn a_new_length_is_a_jump() {
    const TWO: Clip = &[(0.0, 0.0, 0.75), (7.0, 1.0, 0.75)];
    let at = BAR + BAR / 4;
    let render = bench(&[(TWO, 2.0)], 3 * BAR)
        .param_at(seconds(at), LENGTHS[0], 1.0)
        .check_block_sizes();
    assert_eq!(notes(&render), [(0, 0), (BAR, 7), (at, 0), (2 * BAR, 0)]);
    assert_eq!(sounding(&render, at + 2), [0]);
}

/// The Transport's Bar phase in the cable plays the same samples as no cable, from
/// bar 1 and with a change of phrase on the way.
#[test]
fn the_bar_phase_is_the_same_as_no_cable() {
    let input = vec![0.0; 9 * BAR];
    // The third of a beat has no exact number, so a rounding would show.
    let phrases: [(Clip, f32); 2] = [
        (&[(0.0, 0.0, 0.3), (4.0, 1.0 / 3.0, 0.5), (7.0, 1.7, 1.0)], 3.0),
        (&[(2.0, 0.0, 0.3), (9.0, 0.6, 0.4)], 2.0),
    ];
    let build = |c: &mut Controller, _: ModuleId| {
        let transport = short_bars(c, 240.0);
        let mut outputs = Vec::new();
        for cabled in [false, true] {
            let tile = tile(c, &phrases);
            c.connect_ports(tile, output!(TILE, "start"), tile, input!(TILE, "next"))
                .unwrap();
            if cabled {
                let phase = output!(transport::TRANSPORT, "bar_phase");
                c.connect_ports(transport, phase, tile, input!(TILE, "bar_phase"))
                    .unwrap();
            }
            outputs.extend(notes_of(tile));
            outputs.extend([(tile, output!(TILE, "start")), (tile, output!(TILE, "done"))]);
        }
        outputs
    };
    for block in [1, 77, 512] {
        let out = play_with(block, &input, build, &[], |_, _| {});
        assert!(rises(&out[0]).len() > 9, "{:?}", rises(&out[0]));
        for port in 0..4 {
            assert!(out[port] == out[port + 4], "output {port}, block {block}");
        }
    }
}

/// A stop ends the notes with the Transport's Bar phase in the cable as with none,
/// and a start goes on with the same samples (rule 8). A stop on the very
/// line where a note starts holds no note.
#[test]
fn a_stop_is_the_same_with_the_bar_phase_in_the_cable() {
    const HELD: Clip = &[(0.0, 0.0, 0.75), (7.0, 1.0, 0.75)];
    let build = |c: &mut Controller, _: ModuleId| {
        let transport = short_bars(c, 240.0);
        let (own, cabled) = (tile(c, &[(HELD, 2.0)]), tile(c, &[(HELD, 2.0)]));
        let phase = output!(transport::TRANSPORT, "bar_phase");
        c.connect_ports(transport, phase, cabled, input!(TILE, "bar_phase"))
            .unwrap();
        [own, cabled].into_iter().flat_map(notes_of).collect()
    };
    for (stop, notes) in [
        (2_000, vec![(0, 0), (5_000, 0), (BAR + 3_000, 7), (2 * BAR + 3_000, 0)]),
        (BAR, vec![(0, 0), (BAR + 3_000, 7), (2 * BAR + 3_000, 0)]),
    ] {
        for block in [1, 77, 512] {
            let input = vec![0.0; 2 * BAR + 4_000];
            let out = play_with(block, &input, build, &[stop, stop + 3_000], |frame, c| {
                c.set_running(frame != stop).unwrap();
            });
            assert_eq!(strikes(&out[2], &out[3]), notes, "stop at {stop}, block {block}");
            let rests = &out[2][stop..stop + 3_000];
            assert!(rests.iter().all(|&gate| !output_high(gate)), "stop at {stop}");
            assert!(out[..2] == out[2..], "as with no cable: stop at {stop}, block {block}");
        }
    }
}

/// Three tiles that play `phrases`: one with no cable in Bar phase, one on the
/// Transport's, and one on an LFO that goes on by itself, a little slower than the bars.
/// Gives the tiles and the Transport.
fn own_cabled_and_led(c: &mut Controller, phrases: &[(Clip, f32)], change_at: f32) -> ([ModuleId; 3], ModuleId) {
    let transport = short_bars(c, 240.0);
    let tiles = [(); 3].map(|()| tile(c, phrases));
    let [_, cabled, led] = tiles;
    let phase = output!(transport::TRANSPORT, "bar_phase");
    c.connect_ports(transport, phase, cabled, input!(TILE, "bar_phase"))
        .unwrap();
    let lfo = add(c, &LFO, &[(param!(LFO, "rate"), 3.7)]);
    c.connect_ports(lfo, output!(LFO, "phase"), led, input!(TILE, "bar_phase"))
        .unwrap();
    for tile in tiles {
        c.set(tile, param!(TILE, "change_at"), change_at).unwrap();
    }
    (tiles, transport)
}

/// What a player does while the transport is stopped sounds only when it runs again
/// (rule 8). With the Transport's Bar phase in the cable the samples are those of no
/// cable, and with an LFO that goes on nothing sounds either. A new graph on
/// the way, as a live edit makes, keeps the wait.
#[test]
fn an_edit_while_stopped_waits_for_the_music() {
    const HELD: Clip = &[(0.0, 0.0, 1.9), (7.0, 2.0, 0.9)];
    const OTHER: Clip = &[(4.0, 0.0, 2.9)];
    const STOP: usize = 2 * BAR + 2_000;
    const EDIT: usize = STOP + 1_000;
    const GO: usize = STOP + 3_000;
    type Edit = fn(&mut Controller, ModuleId, ModuleId);
    let edits: [(&str, Edit); 7] = [
        ("another phrase", |c, tile, _| {
            c.set(tile, param!(TILE, "by_hand"), 2.0).unwrap();
        }),
        ("fewer phrases", |c, tile, _| {
            c.set(tile, param!(TILE, "phrases"), 1.0).unwrap();
        }),
        ("a new length", |c, tile, _| {
            c.set(tile, LENGTHS[0], 1.0).unwrap();
        }),
        ("the tile's reset", |c, tile, _| {
            let button = add(c, &CONSTANT, &[(param!(CONSTANT, "value"), 1.0)]);
            c.connect_ports(button, output!(CONSTANT, "out"), tile, input!(TILE, "reset"))
                .unwrap();
        }),
        ("the transport's reset", |c, _, _| c.reset_transport().unwrap()),
        ("a gate in Play", |c, tile, _| {
            let gate = add(c, &CONSTANT, &[(param!(CONSTANT, "value"), 1.0)]);
            c.connect_ports(gate, output!(CONSTANT, "out"), tile, input!(TILE, "play"))
                .unwrap();
        }),
        ("a live edit", |c, _, _| {
            add(c, &CONSTANT, &[]);
        }),
    ];
    let cases = [0.0, 3.0]
        .into_iter()
        .flat_map(|at| edits.map(|(name, edit)| (at, name, edit)));
    // Each block size plays a third of the cases, some with each change.
    for ((change_at, name, edit), block) in cases.zip([1, 77, 512].into_iter().cycle()) {
        let tiles = std::cell::RefCell::new(Vec::new());
        let build = |c: &mut Controller, _: ModuleId| {
            let phrases = [(HELD, 3.0), (OTHER, 3.0)];
            let ([own, cabled, led], transport) = own_cabled_and_led(c, &phrases, change_at);
            *tiles.borrow_mut() = vec![own, cabled, led, transport];
            let outputs = |tile| {
                let more = [(tile, output!(TILE, "start")), (tile, output!(TILE, "done"))];
                notes_of(tile).into_iter().chain(more)
            };
            [own, cabled, led].into_iter().flat_map(outputs).collect()
        };
        let input = vec![0.0; GO + 7 * BAR];
        let out = play_with(block, &input, build, &[STOP, EDIT, GO], |frame, c| match frame {
            EDIT => {
                let tiles = tiles.borrow();
                for &tile in &tiles[..3] {
                    edit(c, tile, tiles[3]);
                }
                c.commit().unwrap();
            }
            _ => c.set_running(frame == GO).unwrap(),
        });
        let case = format!("{name}, change at {change_at}, block {block}");
        for gate in [&out[4], &out[8]] {
            assert!(rises(&gate[..STOP]).len() > 1, "it plays before: {case}");
            assert!(gate[STOP..GO].iter().all(|&gate| !output_high(gate)), "{case}");
            assert!(!rises(&gate[GO - 1..]).is_empty(), "it plays on: {case}");
        }
        for port in 0..4 {
            assert!(out[port] == out[port + 4], "output {port}: {case}");
        }
    }
}

/// While the transport is stopped, a phase that moves on plays nothing (rule 8). The
/// note that sounds at the stop ends. When the transport runs again, a note whose
/// start was passed in silence does not start late, and the next one starts.
#[test]
fn another_phase_plays_nothing_while_stopped() {
    const TWO: Clip = &[(0.0, 0.0, 0.75), (7.0, 1.0, 0.75)];
    let settings = |running| TransportSettings {
        running,
        ..self::running()
    };
    let mut tile = bench(&[(TWO, 2.0)], 3 * BAR).input(
        input!(TILE, "bar_phase"),
        Signal::from_fn(|frame| (frame % BAR) as f32 / BAR as f32),
    );
    for (frame, runs) in [(2_000, false), (11_000, true), (BAR - 500, false), (15_000, true)] {
        tile = tile.transport_at(seconds(frame), settings(runs));
    }
    let render = tile.check_block_sizes();
    assert_eq!(notes(&render), [(0, 0), (2 * BAR, 0)]);
    assert_eq!((sounding(&render, 1_999), sounding(&render, 2_000)), (vec![0], vec![]));
}

/// A press on the tile counts also when it is over before the buffer: two presses
/// of Next go two on, and a letter goes to its phrase. A letter with no phrase does
/// nothing.
#[test]
fn a_press_before_one_buffer_counts() {
    let phrases = NAMED.map(|clip| (clip, 1.0));
    let play = |presses: &[f32]| {
        let hand = param!(TILE, "by_hand");
        let tile = bench(&phrases[..3], 2 * BAR);
        let press = |tile: Harness, &press: &f32| {
            tile.param_at(seconds(1_024), hand, press)
                .param_at(seconds(1_024), hand, 0.0)
        };
        notes(&presses.iter().fold(tile, press).render())[1]
    };
    assert_eq!(play(&[10.0, 10.0]), (BAR, 2), "Next twice");
    assert_eq!(play(&[9.0]), (BAR, 2), "Previous");
    assert_eq!(play(&[2.0]), (BAR, 1), "the letter B");
    assert_eq!(play(&[2.0, 1.0]), (BAR, 0), "B, and then A, which plays");
    assert_eq!(play(&[8.0]), (BAR, 0), "the letter H of three phrases");
}

/// Two tiles that start each other through their Dones, 100 times, with the delay
/// that the compiler places: each ends on the exact frame of its bar line, so no
/// part of a frame adds up, and no first note is lost or struck twice.
#[test]
fn tiles_that_start_each_other_stay_on_the_line() {
    const TURNS: usize = 101;
    for tempo in [120.0_f32, 123.0, 97.3] {
        // A faster song of the same kind, so the test is short.
        let tempo = tempo * 2.0;
        let bar = 48_000.0 * 60.0 / f64::from(tempo);
        let mut input = vec![0.0; (bar * (TURNS as f64 + 0.5)) as usize];
        input[0] = 1.0;
        let build = |c: &mut Controller, source: ModuleId| {
            let tiles = [tile(c, &[(NAMED[0], 1.0)]), tile(c, &[(NAMED[1], 1.0)])];
            let start = add(c, &LOGIC, &[(param!(LOGIC, "mode"), 1.0)]);
            let (done, play) = (output!(TILE, "done"), input!(TILE, "play"));
            c.connect_ports(source, output!(io::AUDIO_IN, "out"), start, input!(LOGIC, "a"))
                .unwrap();
            c.connect_ports(tiles[1], done, start, input!(LOGIC, "b")).unwrap();
            c.connect_ports(start, output!(LOGIC, "out"), tiles[0], play).unwrap();
            c.connect_ports(tiles[0], done, tiles[1], play).unwrap();
            short_bars(c, tempo);
            tiles
                .into_iter()
                .flat_map(|tile| [(tile, done), (tile, output!(TILE, "gate"))])
                .collect()
        };
        let out = play_with(512, &input, build, &[], |_, _| {});
        let both = |at: usize| {
            let mut frames: Vec<usize> = [at, at + 2].iter().flat_map(|&at| rises(&out[at])).collect();
            frames.sort_unstable();
            frames
        };
        let line = |bar_number: usize| (bar_number as f64 * bar).ceil() as usize;
        assert_eq!(both(0), (1..=TURNS).map(line).collect::<Vec<_>>(), "{tempo} BPM");
        let strikes = both(1);
        assert_eq!(strikes.len(), TURNS + 1);
        for (number, frame) in strikes.into_iter().enumerate() {
            assert!(
                (line(number)..=line(number) + 2).contains(&frame),
                "{tempo} BPM: {frame}"
            );
        }
    }
}

/// A block of A and B that ends after two rounds, and hands over to another tile:
/// no note of A sounds after the last round, and the first note of the next block
/// does.
#[test]
fn a_block_hands_over_after_its_rounds() {
    let input = vec![0.0; 6 * BAR];
    let build = |c: &mut Controller, _: ModuleId| {
        let first = tile(c, &[(NAMED[0], 1.0), (NAMED[1], 1.0)]);
        c.set(first, param!(TILE, "stop_after"), 1.0).unwrap();
        c.set(first, param!(TILE, "stop_count"), 2.0).unwrap();
        c.connect_ports(first, output!(TILE, "start"), first, input!(TILE, "next"))
            .unwrap();
        let second = tile(c, &[(NAMED[2], 1.0)]);
        c.connect_ports(first, output!(TILE, "done"), second, input!(TILE, "play"))
            .unwrap();
        short_bars(c, 240.0);
        let mut outputs = notes_of(first).to_vec();
        outputs.extend(notes_of(second));
        outputs
    };
    for block in [77, 512] {
        let out = play_with(block, &input, build, &[], |_, _| {});
        assert_eq!(
            strikes(&out[0], &out[1]),
            [(0, 0), (BAR, 1), (2 * BAR, 0), (3 * BAR, 1)]
        );
        assert_eq!(strikes(&out[2], &out[3]), [(4 * BAR, 2)]);
    }
}

/// A slow phase in Select, forward and through a mirror: the phrases play as in the
/// spec's example, no note of the old phrase is struck at a line where the phrase
/// changes, and Start fires once for each loop.
#[test]
fn a_slow_phase_selects_the_phrase() {
    let input = vec![0.0; 16 * BAR];
    let phrases = NAMED.map(|clip| (clip, 1.0));
    let build = |c: &mut Controller, _: ModuleId| {
        short_bars(c, 240.0);
        let span = add(c, &phase::SPAN, &[(param!(phase::SPAN, "bars"), 8.0)]);
        let mirror = add(c, &phase::MIRROR, &[(param!(phase::MIRROR, "turn"), 0.0)]);
        let slow = (span, output!(phase::SPAN, "phase"));
        c.connect_ports(slow.0, slow.1, mirror, input!(phase::MIRROR, "phase"))
            .unwrap();
        let mut outputs = Vec::new();
        for (module, port) in [slow, (mirror, output!(phase::MIRROR, "phase"))] {
            let tile = tile(c, &phrases);
            c.connect_ports(module, port, tile, input!(TILE, "select")).unwrap();
            outputs.extend(notes_of(tile));
            outputs.push((tile, output!(TILE, "start")));
        }
        outputs
    };
    for block in [77, 512] {
        let out = play_with(block, &input, build, &[], |_, _| {});
        for (row, expected) in [[0, 0, 1, 1, 2, 2, 3, 3], [3, 3, 2, 2, 1, 1, 0, 0]].iter().enumerate() {
            let out = &out[3 * row..];
            let expected: Vec<_> = (0..16).map(|bar| (bar * BAR + 10, expected[bar % 8])).collect();
            assert_eq!(strikes(&out[0], &out[1]), expected, "0.2 ms after each line");
            assert_eq!(rises(&out[2]).len(), 16);
        }
    }
}

/// Start into a Clock Divide, and that into Random: each phrase plays exactly twice
/// and is never followed by itself, whatever the lengths. The draws are the same
/// after a reset, and others with another seed.
#[test]
fn each_one_twice_then_another_at_random() {
    const LOOPS: usize = 40;
    let phrases = [(NAMED[0], 2.0), (NAMED[1], 1.0), (NAMED[2], 4.0), (NAMED[3], 2.0)];
    let play = |seed: f32| {
        let input = vec![0.0; 2 * LOOPS * BAR];
        let build = |c: &mut Controller, _: ModuleId| {
            short_bars(c, 240.0);
            let tile = tile(c, &phrases);
            c.set(tile, param!(TILE, "seed"), seed).unwrap();
            let divide = add(
                c,
                &DIVIDE,
                &[(param!(DIVIDE, "division"), 2.0), (param!(DIVIDE, "offset"), 1.0)],
            );
            c.connect_ports(tile, output!(TILE, "start"), divide, input!(DIVIDE, "clock"))
                .unwrap();
            c.connect_ports(divide, output!(DIVIDE, "trigger"), tile, input!(TILE, "random"))
                .unwrap();
            notes_of(tile).to_vec()
        };
        // The song goes back to bar 1 halfway.
        let half = LOOPS * BAR;
        let out = play_with(512, &input, build, &[half], |_, c| c.reset_transport().unwrap());
        let struck = strikes(&out[0], &out[1]);
        let from = |from: usize| {
            let part = struck
                .iter()
                .filter(move |(frame, _)| (from..from + half).contains(frame));
            part.map(|&(_, phrase)| phrase).collect::<Vec<_>>()
        };
        let (first, second) = (from(0), from(half));
        assert!(
            first.starts_with(&second) && second.len() + 1 >= first.len(),
            "{first:?} {second:?}"
        );
        let pairs = first.as_chunks::<2>().0;
        for [once, twice] in pairs {
            assert_eq!(once, twice, "{first:?}");
        }
        let turns: Vec<i32> = pairs.iter().map(|[phrase, _]| *phrase).collect();
        assert!(
            turns.len() >= 5 && turns.windows(2).all(|two| two[0] != two[1]),
            "{turns:?}"
        );
        turns
    };
    assert_ne!(play(1.0), play(2.0));
}

/// A new Phrase Sequencer holds one phrase of two bars, the tune of a new Note
/// Cycle, so it sounds as soon as it reaches a synth.
#[test]
fn a_new_tile_plays_a_tune() {
    let song = TransportSettings {
        running: true,
        ..TransportSettings::default()
    };
    let render = Harness::new(&TILE).seconds(4.5).transport(song).render();
    let tune = render.voice_output(output!(TILE, "gate"), 0, 0);
    assert!(output_high(tune[10]), "a note sounds from the first beat");
    assert_eq!(rises(render.output(output!(TILE, "start"))), [0, 192_000]);
}
