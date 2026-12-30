//! Reference renders of the sequencer set's modules.

use super::*;
use kudelma_core::{Lane, Note, Notes, Pattern, SlotData, Step, TimeSignature, TransportSettings, data, input, param};
use kudelma_modules::seq;

/// The pattern of the Multi-lane Sequencer's reference: a gate lane with an
/// accent, a repeat, and a rest; a pitch lane climbing; a value lane with a
/// step at half chance; and a gate lane of offbeats.
fn lanes_pattern() -> SlotData {
    let on = |value: f32| Step {
        on: true,
        value,
        ..Step::DEFAULT
    };
    let gates = vec![
        Step {
            accent: true,
            ..on(1.0)
        },
        Step::DEFAULT,
        Step { repeat: 3, ..on(0.5) },
        on(0.25),
        Step::DEFAULT,
    ];
    let pitches = (0..7).map(|step| on(step as f32 / 14.0)).collect();
    let values = vec![on(0.2), Step { chance: 0.5, ..on(0.8) }, on(0.6)];
    let offbeats = vec![Step::DEFAULT, on(1.0), Step::DEFAULT, Step { repeat: 2, ..on(1.0) }];
    let lanes = [gates, pitches, values, offbeats]
        .into_iter()
        .map(Lane::Steps)
        .collect();
    SlotData::Pattern(std::sync::Arc::new(Pattern::new(lanes, Vec::new()).0))
}

/// Reference render for `core.seq.lanes` in Phase mode: four lanes of 5,
/// 7, 3, and 4 steps at ×1, ×2, ×½, and ×3 on a 20 Hz phase cable, about
/// 13 shared steps, with a reset in the middle, so every rate and
/// attribute lands on the same sample at every block size. Short, as its
/// twelve outputs make each frame large.
#[test]
fn seq_lanes_phase() {
    let harness = Harness::new(&seq::LANES)
        .transport(kudelma_core::TransportSettings::default())
        .seconds(0.08)
        .data(data!(seq::LANES, "pattern"), lanes_pattern())
        .param(param!(seq::LANES, "division"), 8.0)
        .param(param!(seq::LANES, "steps1"), 5.0)
        .param(param!(seq::LANES, "steps2"), 7.0)
        .param(param!(seq::LANES, "rate2"), 4.0)
        .param(param!(seq::LANES, "steps3"), 3.0)
        .param(param!(seq::LANES, "rate3"), 2.0)
        .param(param!(seq::LANES, "steps4"), 4.0)
        .param(param!(seq::LANES, "rate4"), 5.0)
        .param(param!(seq::LANES, "seed"), 7.0)
        .input(input!(seq::LANES, "phase"), Signal::phase(20.0))
        .input(
            input!(seq::LANES, "reset"),
            Signal::from_fn(|frame| trigger(frame == 2_500)),
        );
    harness.check_reset();
    assert!(harness.check_copy_state(1_500));
    harness.check(reference!("seq_lanes_phase"));
}

/// Reference render for `core.seq.lanes` in Clock mode: a clock every 300
/// frames that speeds up to every 200, with lanes at ×1, ×3, ×⅓, and ×4, so
/// the steps between clocks follow the last interval.
#[test]
fn seq_lanes_clock() {
    let harness = Harness::new(&seq::LANES)
        .transport(kudelma_core::TransportSettings::default())
        .seconds(0.1)
        .data(data!(seq::LANES, "pattern"), lanes_pattern())
        .param(param!(seq::LANES, "read"), 1.0)
        .param(param!(seq::LANES, "steps1"), 5.0)
        .param(param!(seq::LANES, "steps2"), 7.0)
        .param(param!(seq::LANES, "rate2"), 5.0)
        .param(param!(seq::LANES, "steps3"), 3.0)
        .param(param!(seq::LANES, "rate3"), 1.0)
        .param(param!(seq::LANES, "steps4"), 4.0)
        .param(param!(seq::LANES, "rate4"), 6.0)
        .param(param!(seq::LANES, "seed"), 3.0)
        .input(
            input!(seq::LANES, "clock"),
            Signal::from_fn(|frame| {
                let at = if frame < 2_400 {
                    frame % 300
                } else {
                    (frame - 2_400) % 200
                };
                trigger(at == 0)
            }),
        );
    harness.check_reset();
    assert!(harness.check_copy_state(2_000));
    harness.check(reference!("seq_lanes_clock"));
}

/// The transport of the Note Cycle's references: 240 BPM, in bars of a beat.
fn short_bars() -> TransportSettings {
    TransportSettings {
        tempo: 240.0,
        running: true,
        time_signature: TimeSignature::new(1, 4),
    }
}

/// The clip of the Note Cycle's references: a chord held over the loop point, a
/// pitch struck again, a note with no length, and one with half a chance.
fn phrase() -> SlotData {
    let note = |semitones: f32, start: f32, length: f32, velocity: f32| Note {
        pitch: semitones / 120.0,
        start,
        length,
        velocity,
        chance: 1.0,
    };
    let notes = vec![
        note(0.0, 0.0, 0.125, 0.9),
        note(0.0, 0.125, 0.125, 0.4),
        note(4.0, 0.3, 0.0, 1.0),
        Note {
            chance: 0.5,
            ..note(7.0, 0.4, 0.2, 0.7)
        },
        note(-12.0, 0.75, 0.5, 0.6),
        note(-5.0, 0.75, 0.5, 0.5),
    ];
    SlotData::Notes(std::sync::Arc::new(Notes::new(notes).0))
}

/// Reference render for `core.seq.note-cycle` by its own phase: a phrase of one
/// beat on 3 voices, played by a gate over the loop point, then by a trigger, with
/// a reset between.
#[test]
fn seq_note_cycle_own_phase() {
    let harness = Harness::new(&seq::NOTE_CYCLE)
        .seconds(0.5)
        .transport(short_bars())
        .data(data!(seq::NOTE_CYCLE, "clip"), phrase())
        .param(param!(seq::NOTE_CYCLE, "length"), 1.0)
        .param(param!(seq::NOTE_CYCLE, "voices"), 3.0)
        .input(
            input!(seq::NOTE_CYCLE, "play"),
            Signal::from_fn(|frame| trigger((100..15_000).contains(&frame) || frame == 17_000)),
        )
        .input(
            input!(seq::NOTE_CYCLE, "reset"),
            Signal::from_fn(|frame| trigger(frame == 13_500)),
        );
    harness.check_reset();
    assert!(harness.check_copy_state(13_000));
    harness.check(reference!("seq_note_cycle_own_phase"));
}

/// Reference render for `core.seq.note-cycle` with a cable in Phase: up through
/// two loops and back, on one voice that strikes each note.
#[test]
fn seq_note_cycle_swept() {
    let harness = Harness::new(&seq::NOTE_CYCLE)
        .seconds(0.4)
        .transport(short_bars())
        .data(data!(seq::NOTE_CYCLE, "clip"), phrase())
        .param(param!(seq::NOTE_CYCLE, "length"), 1.0)
        .param(param!(seq::NOTE_CYCLE, "voices"), 1.0)
        .param(param!(seq::NOTE_CYCLE, "mode"), 2.0)
        .input(
            input!(seq::NOTE_CYCLE, "phase"),
            Signal::from_fn(|frame| {
                let way = if frame < 9_600 { frame } else { 19_200 - frame };
                (way as f32 / 5_000.0).fract()
            }),
        );
    harness.check_reset();
    assert!(harness.check_copy_state(9_000));
    harness.check(reference!("seq_note_cycle_swept"));
}

/// Reference render for `core.seq.phrases`: three phrases of one, two, and one
/// beats on 3 voices, with Keep place on. Next, Random, and a slow phase in Select
/// ask for them, a reset comes on the way, and Stop after ends it. A low rate keeps
/// the file of 11 channels small: a beat is 2,000 frames.
#[test]
fn seq_phrases() {
    let harness = Harness::new(&seq::PHRASE_SEQUENCER)
        .sample_rate(8_000.0)
        .seconds(2.5)
        .transport(short_bars())
        .data(data!(seq::PHRASE_SEQUENCER, "phrase_a"), phrase())
        .data(data!(seq::PHRASE_SEQUENCER, "phrase_c"), phrase())
        .param(param!(seq::PHRASE_SEQUENCER, "phrases"), 3.0)
        .param(param!(seq::PHRASE_SEQUENCER, "length_a"), 1.0)
        .param(param!(seq::PHRASE_SEQUENCER, "length_c"), 1.0)
        .param(param!(seq::PHRASE_SEQUENCER, "keep_place"), 1.0)
        .param(param!(seq::PHRASE_SEQUENCER, "stop_after"), 2.0)
        .param(param!(seq::PHRASE_SEQUENCER, "stop_count"), 6.0)
        .param(param!(seq::PHRASE_SEQUENCER, "voices"), 3.0)
        .input(
            input!(seq::PHRASE_SEQUENCER, "next"),
            Signal::from_fn(|frame| trigger(frame == 800)),
        )
        .input(
            input!(seq::PHRASE_SEQUENCER, "random"),
            Signal::from_fn(|frame| trigger([5_000, 9_700, 15_000].contains(&frame))),
        )
        .input(
            input!(seq::PHRASE_SEQUENCER, "reset"),
            Signal::from_fn(|frame| trigger(frame == 6_700)),
        )
        .input(
            input!(seq::PHRASE_SEQUENCER, "select"),
            Signal::from_fn(|frame| (frame as f32 / 16_700.0).fract()),
        );
    harness.check_reset();
    // With Next marked, and in the 2 frames that a line waits for Select.
    for at in [1_000, 2_001] {
        assert!(harness.check_copy_state(at));
    }
    harness.check(reference!("seq_phrases"));
}
