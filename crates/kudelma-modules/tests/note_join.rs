//! Note Join acceptance checks (#1468). Spec: `docs/design/note-join.md`.
//! Every render runs at block sizes 1, 77, and 512.
use kudelma_core::{InputKey, OutputKey, input, output, param};
use kudelma_modules::note::JOIN;
use kudelma_modules::voice::ASSIGN;
use kudelma_test::{Harness, Render, Signal};

/// The pitch, gate, and velocity inputs of each side.
const SIDES: [[InputKey; 3]; 2] = [
    [input!(JOIN, "pitch1"), input!(JOIN, "gate1"), input!(JOIN, "velocity1")],
    [input!(JOIN, "pitch2"), input!(JOIN, "gate2"), input!(JOIN, "velocity2")],
];
const PITCH: OutputKey = output!(JOIN, "pitch");
const GATE: OutputKey = output!(JOIN, "gate");
const VELOCITY: OutputKey = output!(JOIN, "velocity");

/// A gate high from `on` up to, not including, `off`.
fn gate(on: usize, off: usize) -> Signal {
    Signal::from_fn(move |f| if (on..off).contains(&f) { 1.0 } else { 0.0 })
}

/// Note Join at `voices` output voices.
fn join(voices: f32) -> Harness {
    Harness::new(&JOIN).frames(1024).param(param!(JOIN, "voices"), voices)
}

/// Adds notes to side `side` (0 or 1): each a pitch, held from the first
/// frame up to the second, on an input voice of its own.
fn notes(harness: Harness, side: usize, notes: &[(f32, usize, usize)]) -> Harness {
    let [pitch, gate_in, _] = SIDES[side];
    harness
        .bundle_input(pitch, notes.iter().map(|&(p, ..)| Signal::constant(p)).collect())
        .bundle_input(gate_in, notes.iter().map(|&(_, on, off)| gate(on, off)).collect())
}

/// The output voices whose gate is high at `frame`.
fn high(render: &Render, voices: usize, frame: usize) -> Vec<usize> {
    (0..voices)
        .filter(|&v| render.voice_output(GATE, v, 0)[frame] > 0.5)
        .collect()
}

/// The pitches of the output voices whose gate is high at `frame`, sorted.
fn sounding(render: &Render, voices: usize, frame: usize) -> Vec<f32> {
    let mut pitches: Vec<f32> = high(render, voices, frame)
        .into_iter()
        .map(|v| render.voice_output(PITCH, v, 0)[frame])
        .collect();
    pitches.sort_by(f32::total_cmp);
    pitches
}

/// A chord on side 1 and a note on side 2 sound together, each at its own
/// pitch and velocity.
#[test]
fn a_chord_and_a_note_sound_together() {
    let render = notes(
        notes(join(8.0), 0, &[(0.0, 100, 900), (0.1, 100, 900), (0.2, 100, 900)]),
        1,
        &[(0.3, 200, 600)],
    )
    .input(SIDES[0][2], Signal::constant(0.4))
    .input(SIDES[1][2], Signal::constant(0.9))
    .check_block_sizes();
    assert_eq!(sounding(&render, 8, 150), vec![0.0, 0.1, 0.2]);
    assert_eq!(sounding(&render, 8, 400), vec![0.0, 0.1, 0.2, 0.3]);
    for voice in high(&render, 8, 400) {
        let velocity = if render.voice_output(PITCH, voice, 0)[400] == 0.3 {
            0.9
        } else {
            0.4
        };
        assert_eq!(render.voice_output(VELOCITY, voice, 0)[400], velocity, "voice {voice}");
    }
    assert_eq!(sounding(&render, 8, 700), vec![0.0, 0.1, 0.2]);
}

/// The same pitch on the same input voice of both sides is two notes on two
/// voices, and the end of either leaves the other.
#[test]
fn one_pitch_from_both_sides_is_two_notes() {
    for (first, second) in [(500, 900), (900, 500)] {
        let render = notes(notes(join(8.0), 0, &[(0.1, 100, first)]), 1, &[(0.1, 100, second)]).check_block_sizes();
        assert_eq!(high(&render, 8, 300), vec![0, 1], "side 1 starts first");
        let left = usize::from(first < second);
        assert_eq!(high(&render, 8, 700), vec![left]);
        // The one that goes on is not struck again.
        let gate = render.voice_output(GATE, left, 0);
        assert!(gate[100..900].iter().all(|v| *v == 1.0));
        assert!(high(&render, 8, 950).is_empty());
    }
}

/// Two sides of 16 voices into 16: the notes steal from each other, and no
/// gate is high after both sides have ended.
#[test]
fn no_note_hangs_after_two_full_sides_end() {
    let side = |first: usize| -> Vec<(f32, usize, usize)> {
        (0..16)
            .map(|v| (v as f32 * 0.01, first + v * 20, 500 + (v * 7 % 16) * 20))
            .collect()
    };
    let render = notes(notes(join(16.0), 0, &side(100)), 1, &side(110)).check_block_sizes();
    assert_eq!(high(&render, 16, 450).len(), 16);
    assert!(high(&render, 16, 850).is_empty());
}

/// With more notes than voices the oldest gives way, whichever side it came
/// from, and it stays silent until its side strikes again.
#[test]
fn the_oldest_gives_way_whichever_side_it_came_from() {
    for old in [0, 1] {
        let render = notes(join(2.0), old, &[(0.1, 100, 900)])
            .bundle_input(SIDES[1 - old][0], vec![Signal::constant(0.2), Signal::constant(0.3)])
            .bundle_input(SIDES[1 - old][1], vec![gate(200, 400), gate(300, 900)])
            .check_block_sizes();
        assert_eq!(sounding(&render, 2, 250), vec![0.1, 0.2]);
        assert_eq!(sounding(&render, 2, 350), vec![0.2, 0.3], "the oldest is stolen");
        assert_eq!(sounding(&render, 2, 450), vec![0.3], "and does not come back");
    }
}

/// On the frame where one side ends a note and the other starts one, the end
/// comes first: the new note takes the free voice, and the oldest goes on.
#[test]
fn ends_come_before_starts_across_the_sides() {
    for ending in [0, 1] {
        let render = notes(join(2.0), ending, &[(0.1, 100, 900), (0.2, 200, 300)])
            .input(SIDES[1 - ending][0], Signal::constant(0.3))
            .input(SIDES[1 - ending][1], gate(300, 900))
            .check_block_sizes();
        assert_eq!(sounding(&render, 2, 250), vec![0.1, 0.2]);
        assert_eq!(sounding(&render, 2, 350), vec![0.1, 0.3]);
    }
}

/// A tail of side 1 keeps its pitch while side 2 starts, with a voice free,
/// also when side 1's cable moves on to another pitch.
#[test]
fn a_tail_keeps_its_pitch_while_the_other_side_starts() {
    let render = notes(join(8.0), 1, &[(0.3, 320, 900)])
        .input(SIDES[0][0], Signal::from_fn(|f| if f < 300 { 0.1 } else { 0.5 }))
        .input(SIDES[0][1], gate(100, 300))
        .check_block_sizes();
    let tail = high(&render, 8, 200)[0];
    assert!(render.voice_output(PITCH, tail, 0)[100..].iter().all(|v| *v == 0.1));
    assert_eq!(sounding(&render, 8, 400), vec![0.3]);
    assert_ne!(high(&render, 8, 400), vec![tail]);
}

/// The pitch of a sounding note follows its input, on both sides, with no
/// second strike.
#[test]
fn a_bend_is_heard_on_either_side() {
    for side in [0, 1] {
        let render = join(8.0)
            .input(SIDES[side][0], Signal::from_fn(|f| f as f32 * 0.0001))
            .input(SIDES[side][1], gate(100, 900))
            .check_block_sizes();
        assert_eq!(render.voice_output(PITCH, 0, 0)[500], 500.0 * 0.0001);
        assert!(render.voice_output(GATE, 0, 0)[100..900].iter().all(|v| *v == 1.0));
    }
}

/// With one side unplugged, the notes are those of a Voice Assigner with the
/// same voices, on every voice and frame: with voices free, with notes that
/// steal, and at one voice in Legato and in Retrigger.
#[test]
fn with_one_side_unplugged_it_plays_as_a_voice_assigner() {
    let pitches = || -> Vec<Signal> {
        (0..6)
            .map(|v| Signal::from_fn(move |f| v as f32 * 0.05 + (f / 250) as f32 * 0.01))
            .collect()
    };
    let gates = || -> Vec<Signal> {
        (0..6)
            .map(|v| Signal::from_fn(move |f| if (f + v * 37) % (180 + v * 11) < 120 { 1.0 } else { 0.0 }))
            .collect()
    };
    let velocities = || -> Vec<Signal> { (0..6).map(|v| Signal::constant(0.3 + v as f32 * 0.1)).collect() };
    // Voices, then the same mode on Note Join and on Voice Assigner.
    for (voices, mode, assigner_mode) in [(8.0, 0.0, 0.0), (3.0, 0.0, 0.0), (1.0, 1.0, 2.0), (1.0, 2.0, 3.0)] {
        let assigner = Harness::new(&ASSIGN)
            .frames(1024)
            .param(param!(ASSIGN, "voices"), voices)
            .param(param!(ASSIGN, "mode"), assigner_mode)
            .bundle_input(input!(ASSIGN, "pitch"), pitches())
            .bundle_input(input!(ASSIGN, "gate"), gates())
            .bundle_input(input!(ASSIGN, "velocity"), velocities())
            .check_block_sizes();
        for [pitch, gate, velocity] in SIDES {
            let joined = join(voices)
                .param(param!(JOIN, "mode"), mode)
                .bundle_input(pitch, pitches())
                .bundle_input(gate, gates())
                .bundle_input(velocity, velocities())
                .check_block_sizes();
            for (ours, theirs) in [
                (PITCH, output!(ASSIGN, "pitch")),
                (GATE, output!(ASSIGN, "gate")),
                (VELOCITY, output!(ASSIGN, "velocity")),
            ] {
                for voice in 0..voices as usize {
                    assert_eq!(
                        joined.voice_output(ours, voice, 0),
                        assigner.voice_output(theirs, voice, 0),
                        "{} of voice {voice} at {voices} voices",
                        ours.name()
                    );
                }
            }
        }
    }
}

/// At one voice the last note of either side plays. In Legato, the default,
/// the gate stays high; in Retrigger it drops for one frame at each note.
#[test]
fn at_one_voice_the_mode_says_how_the_sides_meet() {
    for (mode, struck_again) in [(None, false), (Some(1.0), false), (Some(2.0), true)] {
        let mut harness = notes(notes(join(1.0), 0, &[(0.1, 100, 900)]), 1, &[(0.2, 300, 500)]);
        if let Some(mode) = mode {
            harness = harness.param(param!(JOIN, "mode"), mode);
        }
        let render = harness.check_block_sizes();
        let (pitch, gate) = (render.voice_output(PITCH, 0, 0), render.voice_output(GATE, 0, 0));
        assert_eq!((pitch[200], pitch[400], pitch[600]), (0.1, 0.2, 0.1));
        assert_eq!(gate[300] < 0.5, struck_again, "mode {mode:?}");
        assert!(gate[301..900].iter().all(|v| *v == 1.0));
    }
}

/// The module recovers from non-finite inputs, and a copy takes over its
/// running state.
#[test]
fn the_harness_checks_recovery_and_copied_state() {
    let steps = |offset: usize| Signal::from_fn(move |f| if (f + offset) % 100 < 50 { 1.0 } else { 0.0 });
    let harness = join(4.0)
        .frames(4096)
        .input(SIDES[0][0], Signal::from_fn(|f| (f / 100) as f32 * 0.01))
        .input(SIDES[0][1], steps(0))
        .input(SIDES[1][0], Signal::from_fn(|f| (f / 130) as f32 * 0.02))
        .input(SIDES[1][1], steps(30));
    harness.check_non_finite_recovery();
    harness.check_copy_state(389);
}
