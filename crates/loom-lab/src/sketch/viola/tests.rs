//! What the viola and its arm must do, beside what the lab's report measures.

use super::*;
use crate::instrument::{catalogue, find};
use crate::player::Player;
use crate::scene::Scene;
use loom_analysis::tone;

const RATE: f32 = 48_000.0;

/// The viola plays `hz` for 1.5 seconds. `set` names controls and their values.
fn played(hz: f32, rate: f32, set: &[(&str, f32)]) -> Vec<f32> {
    let index = find("viola").unwrap();
    let mut scene = Scene::of_one_note(index, hz, 1.5, 1.5);
    for (name, value) in set {
        scene.controls[number(name)] = *value;
    }
    Player::of_scene(scene, rate).play(1.5)
}

/// The number of control `id`.
fn number(id: &str) -> usize {
    ENTRY.controls.iter().position(|control| control.id == id).unwrap()
}

/// The size of a sound.
fn size(sound: &[f32]) -> f32 {
    (sound.iter().map(|x| x * x).sum::<f32>() / sound.len() as f32).sqrt()
}

/// How far a steady note is from `hz`, in cents.
fn off(sound: &[f32], hz: f32) -> f64 {
    let hz = f64::from(hz);
    let found = tone::pitch(&sound[57_600..67_200], f64::from(RATE), hz / 5.0, hz * 5.0).unwrap();
    tone::cents(found.hz, hz)
}

/// What each of `samples` samples does to an arm that draws at 0.5 m/s.
fn drawn(arm: &mut Arm, samples: usize, turns: bool) -> Vec<(f32, f32)> {
    (0..samples)
        .map(|_| {
            let (speed, _) = arm.tick(0.5, 0.0, true, turns, 5.0);
            (speed, arm.used)
        })
        .collect()
}

/// A still bow is silent, and one drawn either way plays the same.
#[test]
fn the_bow_works_both_ways() {
    assert!(size(&played(220.0, RATE, &[("speed", 0.0)])) < 1e-4);
    let (there, back) = (
        played(220.0, RATE, &[("speed", 0.2)]),
        played(220.0, RATE, &[("speed", -0.2)]),
    );
    assert!(size(&there) > 0.02);
    assert!(there.iter().zip(&back).all(|(a, b)| (a + b).abs() < 1e-5));
}

/// The weight is a share of what the string bears. Well inside it the note
/// holds on every string, and far past it the note is lost, as Schelleng says.
#[test]
fn the_weight_has_its_limit() {
    for hz in [130.81, 220.0, 330.0, 587.33] {
        for weight in [25.0, 40.0, 55.0] {
            let cents = off(&played(hz, RATE, &[("weight", weight)]), hz);
            assert!(cents.abs() < 10.0, "{hz} Hz at {weight}%: {cents} cents");
        }
        let sound = played(hz, RATE, &[("weight", 150.0)]);
        let (from, to) = (f64::from(hz) / 5.0, f64::from(hz) * 5.0);
        let lost = tone::pitch(&sound[57_600..67_200], f64::from(RATE), from, to)
            .is_none_or(|found| tone::cents(found.hz, f64::from(hz)).abs() > 100.0);
        assert!(lost, "{hz} Hz still holds");
    }
}

/// The friction lags behind the sliding, so no slip falls on a whole sample. A
/// high note then has little that is not its own: nothing within 35 dB below it.
#[test]
fn high_notes_are_clean() {
    for k in 24..37 {
        let hz = 130.81 * (k as f32 / 12.0).exp2();
        let sound = played(hz, RATE, &[]);
        let mut spectrum = tone::Spectrum::new(16_384);
        let mut levels = vec![0.0; spectrum.bins()];
        spectrum.read(&sound[48_000..64_384], &mut levels);
        let most = |from: f32, to: f32| {
            let at = |part: f32| (hz * part / RATE * 16_384.0) as usize;
            levels[at(from)..at(to)].iter().copied().fold(f32::MIN, f32::max)
        };
        let under = most(0.2, 0.8) - most(0.9, 1.1);
        assert!(under < -35.0, "{hz} Hz: {under} dB");
    }
}

/// Every semitone of three octaves is in tune, and not only the notes of the
/// report. A bow whose slips fall on whole samples pulls high notes flat.
#[test]
fn every_semitone_is_in_tune() {
    for rate in [44_100.0, RATE, 96_000.0] {
        for k in 0..37 {
            let hz = 130.81 * (k as f32 / 12.0).exp2();
            let sound = played(hz, rate, &[]);
            let (from, ideal) = (rate as usize, f64::from(hz));
            let steady = &sound[from..from + 9600];
            let found = tone::pitch(steady, f64::from(rate), ideal / 5.0, ideal * 5.0).unwrap();
            let cents = tone::cents(found.hz, ideal);
            assert!(cents.abs() < 5.0, "{hz} Hz at {rate}: {cents} cents");
        }
    }
}

/// A bow that turns uses its whole length, and comes back, over and over. At
/// 0.5 m/s the 0.65 m take 1.3 s.
#[test]
fn the_bow_turns_at_its_end() {
    let mut arm = Arm::new(RATE);
    let all = drawn(&mut arm, 480_000, true);
    assert!(all.iter().all(|(_, used)| (0.0..=1.0).contains(used)));
    let turns = all.windows(2).filter(|x| x[0].0.signum() != x[1].0.signum()).count();
    assert!((6..=8).contains(&turns), "{turns} turns in 10 s");
    let most = all.iter().map(|x| x.1).fold(0.0, f32::max);
    let least = all[96_000..].iter().map(|x| x.1).fold(1.0, f32::min);
    assert!(most > 0.97 && least < 0.03, "{least} to {most}");
}

/// An endless bow never turns, and its phase starts again at each length.
#[test]
fn an_endless_bow_never_turns() {
    let mut arm = Arm::new(RATE);
    let all = drawn(&mut arm, 480_000, false);
    assert!(
        all.iter()
            .all(|(speed, used)| *speed > 0.0 && (0.0..1.0).contains(used))
    );
    let lengths = all.windows(2).filter(|x| x[1].1 < x[0].1).count();
    assert_eq!(lengths, 7);
}

/// A faster bow is used up sooner.
#[test]
fn a_fast_bow_ends_sooner() {
    let first_turn = |speed: f32| {
        let mut arm = Arm::new(RATE);
        (0..960_000)
            .position(|_| {
                arm.tick(speed, 0.0, true, true, 5.0);
                arm.way < 0.0
            })
            .unwrap()
    };
    let ratio = first_turn(0.1) as f32 / first_turn(0.4) as f32;
    assert!((3.5..4.5).contains(&ratio), "{ratio}");
}

/// Moving the arm bows the string with no note held, and a still arm does not.
#[test]
fn the_arm_bows() {
    let swung = |swing: f32| {
        let mut player = Player::new(find("viola").unwrap(), RATE);
        let mut sound = Vec::new();
        for i in 0..200 {
            let place = swing * (TAU * i as f32 / 100.0).sin();
            player.set(number("arm"), place);
            sound.extend(player.play(0.01));
        }
        size(&sound[24_000..])
    };
    assert!(swung(0.0) < 1e-4);
    assert!(swung(60.0) > 0.01);
}

/// The string stops soon after the bow has left it.
#[test]
fn a_note_ends() {
    let mut player = Player::new(find("viola").unwrap(), RATE);
    player.note(0, 440.0);
    let held = size(&player.play(1.0)[24_000..]);
    player.release(0);
    let _ = player.play(1.0);
    assert!(size(&player.play(0.1)) < 0.02 * held);
}

/// No setting of any control stops the viola for good: after each one it plays
/// its usual note again.
#[test]
fn it_never_gets_stuck() {
    let index = find("viola").unwrap();
    for (k, control) in catalogue()[index].controls.iter().enumerate() {
        for end in [0.0, 1.0] {
            let mut player = Player::new(index, RATE);
            player.note(0, 220.0);
            player.set(k, control.at(end));
            let _ = player.play(1.0);
            player.set(k, control.default);
            let sound = player.play(1.5);
            let cents = off(&sound, 220.0);
            assert!(cents.abs() < 10.0, "{} at {end}: {cents} cents", control.id);
        }
    }
}
