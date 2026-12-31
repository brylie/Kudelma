//! Tests for which phrase plays and where, frame by frame
//! (`docs/design/phrase-sequencer.md`, Acceptance criteria).

use super::*;
use kudelma_core::{TimeSignature, TransportSettings};

/// Frames a second in most tests: a bar of 4 beats at 240 BPM is 1,000 frames.
const RATE: f32 = 1_000.0;

/// Phrases of these lengths, in bars, with the settings of a new tile.
fn set(bars: &[u32]) -> Settings {
    let mut lengths = [2.0; PHRASES];
    for (length, &bars) in lengths.iter_mut().zip(bars) {
        *length = f64::from(bars);
    }
    Settings {
        phrases: bars.len(),
        bars: lengths,
        change_at: ChangeAt::LoopEnd,
        keep_place: false,
        stop_after: StopAfter::Never,
        rate: RATE,
    }
}

/// The transport from bar 1, at `tempo` and `rate`.
fn transport(tempo: f64, rate: f32) -> TransportInfo {
    let settings = TransportSettings {
        tempo,
        running: true,
        time_signature: TimeSignature::new(4, 4),
    };
    TransportInfo::new(rate, settings, 0.0)
}

/// Play with no cable.
fn open() -> Heard {
    Heard {
        gate: Gate {
            high: true,
            ..Gate::default()
        },
        ..Heard::default()
    }
}

/// Play with a cable that is high from one frame to another.
fn held(frame: usize, from: usize, to: usize) -> Heard {
    Heard {
        gate: Gate {
            cabled: true,
            high: (from..to).contains(&frame),
            rose: frame == from,
            fell: frame == to,
        },
        ..Heard::default()
    }
}

/// Plays `frames` frames at 240 BPM, with what `heard` says on each.
fn run(turns: &mut Turns, set: &Settings, frames: usize, heard: impl Fn(usize) -> Heard) -> Vec<Step> {
    let transport = transport(240.0, RATE);
    let frame = |frame| turns.frame(&transport.later(frame), 0, None, set, heard(frame), || 0.0);
    (0..frames).map(frame).collect()
}

/// The frames where `is` holds.
fn frames(steps: &[Step], is: impl Fn(&Step) -> bool) -> Vec<usize> {
    let of = steps.iter().enumerate().filter(|(_, step)| is(step));
    of.map(|(frame, _)| frame).collect()
}

/// Each phrase that starts to play, with its frame.
fn changes(steps: &[Step]) -> Vec<(usize, usize)> {
    let mut last = None;
    let sounds = steps.iter().enumerate().filter(|(_, step)| step.play != Move::Silent);
    sounds
        .filter_map(|(frame, step)| (last.replace(step.phrase) != Some(step.phrase)).then_some((frame, step.phrase)))
        .collect()
}

/// The table of rule 3: phrases of 8 and 4 bars with Keep place on, a change to B
/// at bar 5 and back at bar 7.
#[test]
fn a_longer_phrase_keeps_its_place() {
    let set = Settings {
        keep_place: true,
        change_at: ChangeAt::Now,
        ..set(&[8, 4])
    };
    let steps = run(&mut Turns::new(), &set, 8_001, |frame| Heard {
        next: frame == 5_000 || frame == 7_000,
        ..open()
    });
    let at = |frame: usize| (steps[frame].phrase, (steps[frame].place / 4.0).floor() as u32 + 1);
    assert_eq!(at(4_999), (0, 5));
    assert_eq!(at(5_000), (1, 2));
    assert_eq!(at(6_999), (1, 3));
    assert_eq!(at(7_000), (0, 8));
    assert_eq!(at(8_000), (0, 1));
    assert_eq!(frames(&steps, |step| step.start), [0, 8_000]);
}

/// Next, with the change at each kind of line. With Keep place off the next
/// phrase starts from its beginning, on the line.
#[test]
fn the_marked_phrase_waits_for_its_line() {
    for (change_at, line) in [
        (ChangeAt::LoopEnd, 2_000),
        (ChangeAt::Bar, 1_000),
        (ChangeAt::Beat, 500),
        (ChangeAt::Now, 300),
    ] {
        let set = Settings {
            change_at,
            ..set(&[2, 1])
        };
        let steps = run(&mut Turns::new(), &set, 3_100, |frame| Heard {
            next: frame == 300,
            ..open()
        });
        assert_eq!(changes(&steps), [(0, 0), (line, 1)], "{change_at:?}");
        assert!(steps[line].start && steps[line].place < 1e-3, "{change_at:?}");
        assert!(steps[line + 1_000].start, "{change_at:?}: its loop is from the line");
    }
}

/// Two presses of Next go two on, Previous goes round, and marking the phrase
/// that plays takes the mark away.
#[test]
fn requests_move_the_mark() {
    let set = set(&[1, 1, 1]);
    let mut turns = Turns::new();
    let mut frame = 0;
    let mut hear = |turns: &mut Turns, heard: Heard| {
        turns.frame(&transport(240.0, RATE).later(frame), 0, None, &set, heard, || 0.0);
        frame += 1;
        turns.marked()
    };
    let next = Heard { next: true, ..open() };
    let previous = Heard {
        previous: true,
        ..open()
    };
    assert_eq!(hear(&mut turns, open()), None);
    assert_eq!(hear(&mut turns, next), Some(1));
    assert_eq!(hear(&mut turns, next), Some(2));
    assert_eq!(hear(&mut turns, next), None, "round to the one that plays");
    assert_eq!(hear(&mut turns, previous), Some(2));
    turns.press(PhrasePress::Phrase(1));
    assert_eq!(turns.marked(), Some(1));
    turns.press(PhrasePress::Phrase(0));
    assert_eq!(turns.marked(), None);
}

/// The Transport's Bar phase in the cable gives the same steps as no cable, and
/// a phase that runs backward plays a loop of 4 bars backward as a whole.
#[test]
fn a_cable_in_bar_phase_counts_its_turns() {
    let set = set(&[3, 2]);
    let transport = transport(123.0, 48_000.0);
    let (mut own, mut cabled) = (Turns::new(), Turns::new());
    let mut forward = Vec::new();
    for frame in 0..1_000_000 {
        let at = transport.later(frame);
        let heard = Heard {
            next: frame % 170_001 == 170_000,
            ..open()
        };
        let own = own.frame(&at, 0, None, &set, heard, || 0.0);
        let mut cabled = cabled.frame(&at, 0, Some(at.bar_phase_at(0)), &set, heard, || 0.0);
        if own.start {
            forward.push(frame);
        }
        // The step differs in its last bits only, which `Start` does not show.
        cabled.length = own.length;
        assert_eq!(own, cabled, "at {frame}");
    }
    assert!(forward.len() > 3);

    let set = self::set(&[4]);
    let mut turns = Turns::new();
    let mut places = Vec::new();
    for frame in 0..8_001_usize {
        let phase = (1_000 - frame % 1_000) as f32 / 1_000.0;
        places.push(turns.frame(&transport, 0, Some(phase), &set, open(), || 0.0).place / 4.0);
    }
    let falls = places.windows(2).filter(|pair| pair[1] < pair[0]).count();
    assert_eq!(
        (falls, places.len()),
        (7_998, 8_001),
        "it rises only at each end of 4 bars"
    );
}

/// Select asks when its step changes. Held still, or inside one step, it leaves
/// a press of Next alone, and "+" asks for nothing.
#[test]
fn select_asks_when_its_step_changes() {
    let set = set(&[1, 1, 1, 1]);
    let steps = run(&mut Turns::new(), &set, 6_000, |frame| Heard {
        next: frame == 500,
        select: Some(match frame {
            0..3_500 => 0.01 + frame as f32 * 1e-5,
            _ => 0.6,
        }),
        ..open()
    });
    // The rate is low, so the wait at a line is one frame.
    assert_eq!(changes(&steps), [(1, 0), (1_001, 1), (4_001, 2)]);

    let mut turns = Turns::new();
    let more = Settings { phrases: 5, ..set };
    for frame in 0..3_000 {
        let set = if frame < 700 { &set } else { &more };
        let heard = Heard {
            select: Some(0.55),
            ..open()
        };
        let step = turns.frame(&transport(240.0, RATE).later(frame), 0, None, set, heard, || 0.0);
        assert!(frame < 2 || step.phrase == 2, "at {frame}");
        assert_eq!(turns.marked(), None, "at {frame}");
    }
}

/// What stands between a slow phase and Select.
type Shape = fn(f32) -> f32;

/// The three rows of the Select example, from the first loop: a slow phase
/// forward, backward, and bent.
#[test]
fn a_slow_phase_walks_through_the_phrases() {
    let forward = |phase: f32| phase;
    let backward = |phase: f32| if phase == 0.0 { 0.0 } else { 1.0 - phase };
    // Phase Warp's Bend at 0.5: twice as slow at first.
    let bend = |phase: f32| {
        let x = 7.0 / 9.0 * 0.5;
        let r = (1.0 + x) / (1.0 - x);
        phase / (r + (1.0 - r) * phase)
    };
    let rows: [(Shape, [usize; 8]); 3] = [
        (forward, [0, 0, 1, 1, 2, 2, 3, 3]),
        (backward, [3, 3, 2, 2, 1, 1, 0, 0]),
        (bend, [0, 0, 0, 0, 1, 1, 2, 3]),
    ];
    // The rate, the tempo, and the bars of the span: each phrase is an eighth of it.
    for (rate, tempo, span) in [
        (44_100.0, 97.3, 16),
        (48_000.0, 40.0, 8),
        (48_000.0, 120.0, 16),
        (44_100.0, 300.0, 64),
        (192_000.0, 174.5, 8),
        (192_000.0, 300.0, 16),
    ] {
        for (row, (shape, plays)) in rows.iter().enumerate() {
            let length = f64::from(span / 8);
            let set = Settings {
                rate,
                ..set(&[span / 8; 4])
            };
            let transport = transport(tempo, rate);
            let mut turns = Turns::new();
            let bar = 4.0 / transport.beats_per_sample();
            let mut seen = Vec::new();
            for frame in 0..(8.0 * length * bar) as usize {
                let at = transport.later(frame);
                let heard = Heard {
                    select: Some(shape(at.span_at(0, span).0)),
                    ..open()
                };
                let step = turns.frame(&at, 0, None, &set, heard, || 0.0);
                if step.start {
                    let line = ((frame as f64 / (length * bar)).round() * length * bar).ceil() as usize;
                    let late = frame - line;
                    assert_eq!(late, set.wait() as usize, "row {row} at {tempo} and {rate}");
                    seen.push(step.phrase);
                }
            }
            assert_eq!(seen, plays, "row {row} at {tempo} and {rate}");
        }
    }
}

/// Start into a count of two, and that into Random: each phrase plays exactly
/// twice, and never follows itself, whatever the lengths.
#[test]
fn each_one_twice_then_another() {
    let set = set(&[2, 1, 4, 2]);
    let transport = transport(240.0, RATE);
    let mut turns = Turns::new();
    let (mut starts, mut random, mut seed) = (0, false, 1_u32);
    let mut seen = Vec::new();
    for frame in 0..1_000_000 {
        let heard = Heard { random, ..open() };
        let step = turns.frame(&transport.later(frame), 0, None, &set, heard, || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 8) as f32 / (1 << 24) as f32
        });
        starts += usize::from(step.start);
        // The Clock Divide answers a frame later, as the loop of cables does.
        random = step.start && starts % 2 == 0;
        if step.start {
            seen.push(step.phrase);
        }
    }
    assert!(seen.len() > 400, "{}", seen.len());
    let pairs = seen.as_chunks::<2>().0;
    assert!(pairs.iter().all(|[first, second]| first == second));
    for change in pairs.windows(2) {
        assert_ne!(change[0], change[1]);
    }
}

/// Two tiles of 3 and 4 bars with Keep place on, whose Play gates rise at different
/// times: each is where the transport says, on every frame, for 100 bars.
#[test]
fn tiles_that_keep_their_place_stay_in_step() {
    let transport = transport(299.0, RATE);
    for (bars, rise) in [(3, 777), (4, 5_432)] {
        let set = Settings {
            keep_place: true,
            ..set(&[bars])
        };
        let mut turns = Turns::new();
        let length = 4.0 * f64::from(bars);
        for frame in 0..(400.0 / transport.beats_per_sample()) as usize {
            let at = transport.later(frame);
            let step = turns.frame(&at, 0, None, &set, held(frame, rise, usize::MAX), || 0.0);
            assert_eq!(step.play != Move::Silent, frame >= rise);
            if frame >= rise {
                let off = (step.place - at.position().rem_euclid(length)).abs();
                assert!(off.min(length - off) < 1e-5, "{bars} bars, frame {frame}: {off}");
            }
        }
    }
}

/// The place follows the position when it jumps, and wraps by the new bar when the
/// time signature changes. Both are jumps, and the anchor stays.
#[test]
fn the_place_follows_the_position() {
    let set = set(&[2]);
    let settings = |beats| TransportSettings {
        tempo: 240.0,
        running: true,
        time_signature: TimeSignature::new(beats, 4),
    };
    let at = |beats, position| TransportInfo::new(RATE, settings(beats), position);
    // The settings and the position after beat 7, and the place there.
    for (then, place) in [(at(4, 21.0).with_jump(true), 5.0), (at(3, 7.0), 1.0)] {
        let mut turns = Turns::new();
        for frame in 0..1_750 {
            turns.frame(&at(4, 0.0).later(frame), 0, None, &set, open(), || 0.0);
        }
        let step = turns.frame(&then, 0, None, &set, open(), || 0.0);
        assert!(matches!(step.play, Move::Start { .. }), "a jump: {step:?}");
        assert!((step.place - place).abs() < 1e-5, "{step:?}");
        assert!(!step.start);
    }
}

/// A trigger in Play plays the marked phrase once, with Never, and fires Done at
/// its end. A gate goes round, and its fall ends it with no Done.
#[test]
fn a_trigger_plays_one_phrase() {
    let set = set(&[1, 2]);
    let once = run(&mut Turns::new(), &set, 4_000, |frame| held(frame, 500, 501));
    assert_eq!(frames(&once, |step| step.start), [500]);
    assert_eq!(frames(&once, |step| step.done), [1_500]);
    assert!(once[1_500..].iter().all(|step| step.play == Move::Silent));
    let gate = run(&mut Turns::new(), &set, 4_000, |frame| held(frame, 500, 2_800));
    assert_eq!(frames(&gate, |step| step.start), [500, 1_500, 2_500]);
    assert!(gate.iter().all(|step| !step.done));
    assert!(gate[2_800..].iter().all(|step| step.play == Move::Silent));
}

/// Stop after Rounds counts the returns to A, and Bars the bars from the rise of
/// Play, also from the middle of a bar.
#[test]
fn stop_after_ends_the_tile() {
    let rounds = Settings {
        stop_after: StopAfter::Rounds(2),
        ..set(&[1, 1, 1])
    };
    let always = |frame: usize| Heard {
        next: frame % 1_000 == 100,
        ..held(frame, 0, usize::MAX)
    };
    let steps = run(&mut Turns::new(), &rounds, 9_000, always);
    assert_eq!(frames(&steps, |step| step.done), [6_000]);
    let one = Settings {
        stop_after: StopAfter::Rounds(3),
        ..set(&[2])
    };
    let steps = run(&mut Turns::new(), &one, 9_000, |frame| held(frame, 250, 251));
    assert_eq!(frames(&steps, |step| step.done), [6_250]);
    let bars = Settings {
        stop_after: StopAfter::Bars(5),
        ..set(&[2])
    };
    for to in [301, usize::MAX] {
        let steps = run(&mut Turns::new(), &bars, 9_000, |frame| held(frame, 300, to));
        assert_eq!(frames(&steps, |step| step.done), [5_300]);
    }
}

/// A tile that is done starts again on a reset while Play is high, and stays
/// silent on one while Play is low, for its own Reset and the Transport's.
#[test]
fn a_reset_starts_a_tile_that_is_done() {
    let set = Settings {
        stop_after: StopAfter::Bars(1),
        ..set(&[2])
    };
    for song in [false, true] {
        for (to, sounds) in [(usize::MAX, true), (1, false)] {
            let mut turns = Turns::new();
            let start = transport(240.0, RATE);
            for frame in 0..1_500 {
                turns.frame(&start.later(frame), 0, None, &set, held(frame, 0, to), || 0.0);
            }
            let at = if song {
                start.with_reset(true)
            } else {
                start.later(1_500)
            };
            let heard = Heard {
                reset: !song,
                ..held(1_500, 0, to)
            };
            let step = turns.frame(&at, 0, None, &set, heard, || 0.0);
            assert_eq!((step.play != Move::Silent, step.start), (sounds, sounds), "song {song}");
            assert!(!step.done);
        }
    }
}

/// A mark that waits for its line is dropped by a reset, so A starts. One that came
/// while Play was low, or after the tile was done, is what starts.
#[test]
fn a_reset_drops_a_mark_that_waits_for_its_line() {
    let starts = |stop_after: StopAfter, from: usize, press: usize| {
        let set = Settings {
            stop_after,
            ..set(&[2, 2])
        };
        let steps = run(&mut Turns::new(), &set, 3_100, |frame| Heard {
            next: frame == press,
            reset: from == 0 && frame == 3_000,
            ..held(frame, from, usize::MAX)
        });
        steps[3_000].phrase
    };
    assert_eq!(starts(StopAfter::Never, 0, 2_500), 0, "while A plays");
    assert_eq!(starts(StopAfter::Never, 3_000, 2_500), 1, "while Play is low");
    assert_eq!(starts(StopAfter::Bars(1), 0, 500), 0, "before the tile was done");
    assert_eq!(starts(StopAfter::Bars(1), 0, 2_500), 1, "after it was done");
}

/// Two tiles, each with Done into the other's Play, a frame late: each ends on
/// the exact frame of its bar line, 100 times, at tempos with no whole frames. A
/// phrase of a bar ends by itself, and a block of 32 bars by Stop after.
fn tiles_hand_over((rate, bars, stop_after): (f32, u32, StopAfter), tempo: f64) {
    let set = Settings {
        rate,
        stop_after,
        ..set(&[1])
    };
    let transport = transport(tempo, rate);
    let mut tiles = [Turns::new(), Turns::new()];
    let mut plays = [true, false];
    let mut were = [false; 2];
    let mut ends = Vec::new();
    let bar = f64::from(bars) * 4.0 / transport.beats_per_sample();
    for frame in 0..(100.5 * bar) as usize {
        let mut done = [false; 2];
        for (tile, turns) in tiles.iter_mut().enumerate() {
            let gate = Gate {
                cabled: true,
                high: plays[tile],
                rose: plays[tile] && !were[tile],
                fell: !plays[tile] && were[tile],
            };
            let heard = Heard {
                gate,
                ..Heard::default()
            };
            done[tile] = turns.frame(&transport.later(frame), 0, None, &set, heard, || 0.0).done;
        }
        were = plays;
        plays = [done[1], done[0]];
        if done[0] || done[1] {
            ends.push(frame);
        }
    }
    let lines: Vec<usize> = (1..=100).map(|n| (f64::from(n) * bar - 1e-6).ceil() as usize).collect();
    assert_eq!(ends, lines, "{bars} bars at {tempo}");
}

/// A phrase of a bar, which ends by itself.
const ONE_BAR: (f32, u32, StopAfter) = (8_000.0, 1, StopAfter::Never);

/// A block of 32 bars, which ends by Stop after.
const BLOCK_OF_32: (f32, u32, StopAfter) = (2_000.0, 32, StopAfter::Bars(32));

kudelma_test::in_cases!(
    /// [`tiles_hand_over`] for both, at three tempos.
    tiles_hand_over_on_the_line,
    |(block, tempo)| tiles_hand_over(block, tempo),
    {
        a_bar_at_120 = (ONE_BAR, 120.0),
        a_bar_at_123 = (ONE_BAR, 123.0),
        a_bar_at_97_3 = (ONE_BAR, 97.3),
        a_block_at_120 = (BLOCK_OF_32, 120.0),
        a_block_at_123 = (BLOCK_OF_32, 123.0),
        a_block_at_97_3 = (BLOCK_OF_32, 97.3),
    }
);

/// After 1,000 changes at the loop end, the loop still starts on its bar line.
#[test]
fn changes_do_not_add_up() {
    let set = Settings {
        rate: 8_000.0,
        ..set(&[1, 1])
    };
    let transport = transport(299.0, 8_000.0);
    let bar = 4.0 / transport.beats_per_sample();
    let mut turns = Turns::new();
    let mut starts = Vec::new();
    let mut next = false;
    for frame in 0..(1_000.5 * bar) as usize {
        let heard = Heard { next, ..open() };
        let step = turns.frame(&transport.later(frame), 0, None, &set, heard, || 0.0);
        next = step.start;
        if step.start {
            starts.push((frame, step.phrase));
        }
    }
    let lines: Vec<_> = (0..=1_000)
        .map(|n| ((n as f64 * bar - 1e-6).ceil() as usize, n % 2))
        .collect();
    assert_eq!(starts, lines);
}

/// The marked phrase says how many bars or beats are left, rounded up, forward and
/// backward. While nothing runs, or the run ends first, it says none.
#[test]
fn a_mark_says_how_long_it_waits() {
    let coming = |change_at, gate: fn(usize) -> Heard, frames: usize| {
        let set = Settings {
            change_at,
            ..set(&[4, 1])
        };
        let mut turns = Turns::new();
        run(&mut turns, &set, frames, |frame| Heard {
            next: frame == 10,
            ..gate(frame)
        });
        turns.coming(&set).map(|next| (next.phrase, next.wait))
    };
    let on = |_| open();
    assert_eq!(coming(ChangeAt::LoopEnd, on, 5), None);
    for (frames, bars) in [(20, 4), (1_002, 3), (2_999, 2), (3_999, 1)] {
        assert_eq!(
            coming(ChangeAt::LoopEnd, on, frames),
            Some((1, PhraseWait::Bars(bars))),
            "{frames}"
        );
    }
    assert_eq!(coming(ChangeAt::LoopEnd, on, 4_002), None, "B plays");
    assert_eq!(coming(ChangeAt::Bar, on, 20), Some((1, PhraseWait::Bars(1))));
    assert_eq!(coming(ChangeAt::Beat, on, 20), Some((1, PhraseWait::Beats(1))));
    let unknown = Some((1, PhraseWait::Unknown));
    let low = |frame| held(frame, usize::MAX, usize::MAX);
    assert_eq!(coming(ChangeAt::LoopEnd, low, 20), unknown, "Play is low");
    let once = |frame| held(frame, 0, 1);
    assert_eq!(coming(ChangeAt::LoopEnd, once, 20), unknown, "it ends first");
    let stops = |stop_after, count: usize, frames: usize| {
        let set = Settings {
            stop_after,
            ..set(&[4, 1][..count.min(2)])
        };
        let mut turns = Turns::new();
        run(&mut turns, &set, frames, |frame| Heard {
            next: frame == 10 || frame == 4_010,
            ..open()
        });
        turns.coming(&set).map(|next| (next.phrase, next.wait))
    };
    assert_eq!(stops(StopAfter::Bars(4), 2, 20), unknown, "the bars end first");
    assert_eq!(stops(StopAfter::Bars(5), 2, 20), Some((1, PhraseWait::Bars(4))));
    // Back to A after B is the end of the round.
    assert_eq!(
        stops(StopAfter::Rounds(1), 2, 4_020),
        Some((0, PhraseWait::Unknown)),
        "the round ends the tile"
    );
    assert_eq!(stops(StopAfter::Rounds(2), 2, 4_020), Some((0, PhraseWait::Bars(1))));
}

/// To take a phrase out leaves the one that plays, also where its number changes.
/// A mark on the phrase that is gone is gone, and what takes the place of the one
/// that played joins at the same place.
#[test]
fn a_phrase_taken_out_leaves_what_plays() {
    let all = set(&[1, 1, 1]);
    let less = Settings { phrases: 2, ..all };
    // Plays B, with C marked, and takes `gone` out.
    let after = |gone: usize, marked: usize| {
        let mut turns = Turns::new();
        run(&mut turns, &all, 1_500, |frame| Heard {
            next: frame == 100,
            ..open()
        });
        assert_eq!(turns.phrase(), 1);
        turns.press(PhrasePress::Phrase(marked));
        turns.press(PhrasePress::Removed(gone));
        let at = transport(240.0, RATE).later(1_500);
        let step = turns.frame(&at, 0, None, &less, open(), || 0.0);
        assert!((step.place - 2.0).abs() < 1e-5, "{step:?}");
        (step.phrase, matches!(step.play, Move::Start { .. }), turns.marked())
    };
    assert_eq!(after(0, 2), (0, false, Some(1)));
    assert_eq!(after(2, 2), (1, false, None));
    assert_eq!(after(2, 0), (1, false, Some(0)));
    assert_eq!(after(1, 2), (1, true, Some(1)));
    // The last phrase plays and goes: the one before it takes over.
    let mut turns = Turns::new();
    run(&mut turns, &less, 1_500, |frame| Heard {
        next: frame == 100,
        ..open()
    });
    turns.press(PhrasePress::Removed(1));
    let one = Settings { phrases: 1, ..all };
    let at = transport(240.0, RATE).later(1_500);
    let step = turns.frame(&at, 0, None, &one, open(), || 0.0);
    assert_eq!(step.phrase, 0);
    assert!(matches!(step.play, Move::Start { .. }));
    // The only one stays.
    turns.press(PhrasePress::Removed(0));
    assert_eq!(turns.phrase(), 0);
}
