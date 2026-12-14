//! Unit tests for Markov: learning moves, picking by their counts, takes,
//! the full table, Clear, reset, and silence before learning
//! (generators.md, Markov).

use super::*;
use loom_core::ModuleConfig;
use loom_core::testing::run;

/// Semitone `n` above middle C as a pitch: 0.1 per octave.
fn semi(n: i32) -> f32 {
    n as f32 * 0.1 / 12.0
}

/// A module in Clock mode with Learn on and these extra parameters, as the
/// `Controller` starts one.
fn module(params: &[(usize, f32)]) -> Box<dyn Module> {
    let ModuleRole::Dsp(create) = MARKOV.role else {
        unreachable!()
    };
    let mut m = create(&ModuleConfig {
        sample_rate: 48_000.0,
        max_block: 4_096,
    });
    m.set_param(Markov::SOURCE, 1.0);
    m.set_param(Markov::LEARN, 1.0);
    for &(index, value) in params {
        m.set_param(index, value);
    }
    m.reset();
    m
}

/// The module's own state, to read what it learned.
fn state(m: &dyn Module) -> &Markov {
    m.as_any().downcast_ref::<Markov>().unwrap()
}

/// What the module sent over a render.
struct Outputs {
    pitch: Vec<f32>,
    gate: Vec<f32>,
    trigger: Vec<f32>,
}

/// `m` over the inputs in one block; `phase` has no cable, and the others
/// have cables.
fn process(m: &mut dyn Module, clock: &[f32], reset: &[f32], pitch: &[f32], played: &[f32]) -> Outputs {
    let frames = clock.len();
    let phase = vec![0.0; frames];
    let (mut pitch_out, mut gate, mut trigger) = (vec![0.0; frames], vec![0.0; frames], vec![0.0; frames]);
    run(
        m,
        48_000.0,
        &[&phase, clock, reset, pitch, played],
        &[false, true, true, true, true],
        &mut [&mut pitch_out, &mut gate, &mut trigger],
        &[],
    );
    Outputs {
        pitch: pitch_out,
        gate,
        trigger,
    }
}

/// Plays `notes` into `m`, one every 10 frames, with no clock.
fn teach(m: &mut dyn Module, notes: &[f32]) {
    let frames = notes.len() * 10;
    let pitch: Vec<f32> = (0..frames).map(|i| notes[i / 10]).collect();
    let played: Vec<f32> = (0..frames).map(|i| if i % 10 < 5 { 1.0 } else { 0.0 }).collect();
    let silent = vec![0.0; frames];
    process(m, &silent, &silent, &pitch, &played);
}

/// `count` clocks into `m`, one every 10 frames, with nothing played; the
/// pitch at each trigger, or `None` for a clock that fired nothing.
fn steps(m: &mut dyn Module, count: usize) -> Vec<Option<f32>> {
    let frames = count * 10;
    let clock: Vec<f32> = (0..frames).map(|i| if i % 10 < 5 { 1.0 } else { 0.0 }).collect();
    let silent = vec![0.0; frames];
    let out = process(m, &clock, &silent, &silent, &silent);
    (0..count)
        .map(|step| (out.trigger[step * 10] > 0.5).then_some(out.pitch[step * 10]))
        .collect()
}

/// The pitches of `count` steps, each of which must fire.
fn line(m: &mut dyn Module, count: usize) -> Vec<f32> {
    steps(m, count)
        .into_iter()
        .map(|p| p.expect("every step fires"))
        .collect()
}

/// Before it learns anything, clocks fire no trigger and no gate, and the
/// pitch is 0: no default note is made up (ADR-0043).
#[test]
fn it_is_silent_until_it_learns() {
    let mut m = module(&[]);
    let clock: Vec<f32> = (0..80).map(|i| if i % 10 < 5 { 1.0 } else { 0.0 }).collect();
    let silent = vec![0.0; 80];
    let out = process(&mut *m, &clock, &silent, &silent, &silent);
    assert!(out.trigger.iter().chain(&out.gate).chain(&out.pitch).all(|&v| v == 0.0));
}

/// A line where each note has one move out plays back exactly, from the
/// first note learned.
#[test]
fn single_moves_play_back_exactly() {
    let mut m = module(&[]);
    let taught = [semi(0), semi(2), semi(4), semi(0), semi(2), semi(4), semi(0)];
    teach(&mut *m, &taught);
    assert_eq!(state(&*m).learned, 3);
    assert_eq!(state(&*m).chain.moves(), 6);
    assert_eq!(line(&mut *m, 7), taught);
}

/// From a note with moves counted 3 to 1, the picks come out near 3 to 1,
/// and the gate follows each step.
#[test]
fn picks_follow_the_counts() {
    let mut m = module(&[]);
    // C to D three times, C to E once; D and E go back to C.
    let c = semi(0);
    let (d, e) = (semi(2), semi(4));
    teach(&mut *m, &[c, d, c, d, c, d, c, e, c]);
    let played = line(&mut *m, 8_001);
    let after_c: Vec<f32> = played.windows(2).filter(|w| w[0] == c).map(|w| w[1]).collect();
    let to_d = after_c.iter().filter(|&&p| p == d).count() as f32;
    let to_e = after_c.iter().filter(|&&p| p == e).count() as f32;
    assert_eq!(to_d + to_e, after_c.len() as f32, "C only moves to D or E");
    let ratio = to_d / to_e;
    assert!((2.6..3.4).contains(&ratio), "D to E is {ratio}, not near 3");
}

/// A note with no move out, the last of a take, repeats.
#[test]
fn a_note_with_no_move_out_repeats() {
    let mut m = module(&[]);
    teach(&mut *m, &[semi(0), semi(7)]);
    assert_eq!(line(&mut *m, 4), [semi(0), semi(7), semi(7), semi(7)]);
}

/// Turning Learn off and on starts a new take: no move joins the last note
/// of one take to the first of the next.
#[test]
fn a_new_take_does_not_join_the_last() {
    let mut m = module(&[]);
    teach(&mut *m, &[semi(0), semi(2)]);
    m.set_param(Markov::LEARN, 0.0);
    steps(&mut *m, 1);
    m.set_param(Markov::LEARN, 1.0);
    teach(&mut *m, &[semi(4), semi(0)]);
    let markov = state(&*m);
    assert_eq!(markov.learned, 3);
    assert_eq!(markov.chain.count(1, 2), 0, "D to E would join the takes");
    assert_eq!(markov.chain.moves(), 2);
}

/// While Learn is off, played notes teach nothing.
#[test]
fn learn_off_learns_nothing() {
    let mut m = module(&[(Markov::LEARN, 0.0)]);
    teach(&mut *m, &[semi(0), semi(2)]);
    assert_eq!(state(&*m).learned, 0);
}

/// A 17th new note is not learned and breaks the chain; the readout starts
/// with "Full:".
#[test]
fn a_full_table_refuses_a_new_note_and_breaks_the_chain() {
    let mut m = module(&[]);
    let mut taught: Vec<f32> = (0..17).map(semi).collect();
    taught.push(semi(0));
    teach(&mut *m, &taught);
    let markov = state(&*m);
    assert_eq!(markov.learned, MAX_STATES);
    assert_eq!(markov.chain.count(15, 0), 0, "no move over the refused note");
    assert_eq!(markov.chain.moves(), 15);
    let mut values = [0.0; 4];
    m.displays(&mut values);
    let read = loom_core::PanelRead {
        data: &[],
        params: &[],
        displays: &values,
        tempo: 120.0,
        quarters_per_bar: 4.0,
        inputs_cabled: 0,
        link: None,
    };
    assert_eq!(learned_text(&read), "Full: 16 notes, 15 moves");
    assert_eq!(saved_text(&read), "Learned, not saved yet");
}

/// Clear forgets everything once per press, and goes silent; notes learned
/// while it is still held are kept.
#[test]
fn clear_forgets_once_per_press() {
    let mut m = module(&[]);
    teach(&mut *m, &[semi(0), semi(2)]);
    m.set_param(Markov::CLEAR, 1.0);
    assert_eq!(steps(&mut *m, 2), [None, None]);
    assert_eq!(state(&*m).learned, 0);
    teach(&mut *m, &[semi(5), semi(7)]);
    assert_eq!(state(&*m).learned, 2, "a held Clear forgets once");
    m.set_param(Markov::CLEAR, 0.0);
    assert_eq!(line(&mut *m, 2), [semi(5), semi(7)]);
}

/// The readouts with nothing learned, and with one note and no moves.
#[test]
fn the_readouts_say_what_it_learned() {
    let read = |notes: f32, moves: f32| {
        let displays = [notes, moves, 0.0, 0.0];
        let read = loom_core::PanelRead {
            data: &[],
            params: &[],
            displays: &displays,
            tempo: 120.0,
            quarters_per_bar: 4.0,
            inputs_cabled: 0,
            link: None,
        };
        (learned_text(&read), saved_text(&read))
    };
    assert_eq!(
        read(0.0, 0.0),
        ("Nothing learned".into(), "Turn on Learn and play".into())
    );
    assert_eq!(
        read(1.0, 0.0),
        ("1 note, 0 moves".into(), "Learned, not saved yet".into())
    );
    assert_eq!(
        read(5.0, 1.0),
        ("5 notes, 1 move".into(), "Learned, not saved yet".into())
    );
}

/// The reset input goes back to the first note learned and forgets
/// nothing; `reset()`, as Panic calls it, forgets everything.
#[test]
fn the_reset_input_keeps_what_it_learned_and_panic_forgets() {
    let mut m = module(&[]);
    let taught = [semi(0), semi(2), semi(4), semi(0)];
    teach(&mut *m, &taught);
    line(&mut *m, 2);
    let reset: Vec<f32> = (0..10).map(|i| if i < 5 { 1.0 } else { 0.0 }).collect();
    let silent = vec![0.0; 10];
    process(&mut *m, &silent, &reset, &silent, &silent);
    assert_eq!(line(&mut *m, 3), [semi(0), semi(2), semi(4)]);
    m.reset();
    assert_eq!(state(&*m).learned, 0);
    assert_eq!(steps(&mut *m, 1), [None]);
}

/// A pitch that is not finite is not learned, and does not break the take.
#[test]
fn a_non_finite_pitch_is_not_learned() {
    let mut m = module(&[]);
    teach(&mut *m, &[semi(0), f32::NAN, f32::INFINITY, semi(2)]);
    let markov = state(&*m);
    assert_eq!(markov.learned, 2);
    assert_eq!(markov.chain.count(0, 1), 1);
}

/// Notes within half a cent are one note; a cent apart, two.
#[test]
fn notes_are_learned_to_the_cent() {
    let mut m = module(&[]);
    let cent = 0.1 / 1200.0;
    teach(&mut *m, &[semi(0), semi(0) + 0.4 * cent, semi(0) + cent]);
    assert_eq!(state(&*m).learned, 2);
}

/// The same seed and moves give the same line; another seed, another.
#[test]
fn the_seed_picks_the_line() {
    let taught = [semi(0), semi(2), semi(0), semi(4), semi(0), semi(5), semi(0)];
    let play = |seed: f32| {
        let mut m = module(&[(Markov::SEED, seed)]);
        teach(&mut *m, &taught);
        line(&mut *m, 64)
    };
    assert_eq!(play(3.0), play(3.0));
    assert_ne!(play(3.0), play(4.0));
}

/// The output is the same whether the clocks come in one block or one
/// frame at a time (hard rule 2).
#[test]
fn one_frame_at_a_time_plays_the_same() {
    let taught = [semi(0), semi(2), semi(0), semi(4), semi(0)];
    let frames = 400;
    let clock: Vec<f32> = (0..frames).map(|i| if i % 10 < 5 { 1.0 } else { 0.0 }).collect();
    let silent = vec![0.0; frames];
    let mut whole = module(&[]);
    teach(&mut *whole, &taught);
    let whole = process(&mut *whole, &clock, &silent, &silent, &silent);
    let mut framed = module(&[]);
    teach(&mut *framed, &taught);
    let (mut pitch, mut gate) = (Vec::new(), Vec::new());
    for i in 0..frames {
        let out = process(
            &mut *framed,
            &clock[i..=i],
            &silent[i..=i],
            &silent[i..=i],
            &silent[i..=i],
        );
        pitch.extend(out.pitch);
        gate.extend(out.gate);
    }
    assert_eq!(whole.pitch, pitch);
    assert_eq!(whole.gate, gate);
}
