//! The parts the sketches share, and what each model must do.

use super::*;
use crate::instrument::{Play, catalogue, find};
use crate::player::Player;
use crate::scene::Scene;
use loom_analysis::tone;

/// The rate of every test.
const RATE: f32 = 48_000.0;

/// A mode rings at its pitch and falls by 60 dB in its time. One too high for
/// the rate is silent.
#[test]
fn a_mode_rings_as_set() {
    let mut modes: Modes<2> = Modes::new(RATE);
    modes.set(0, 500.0, 0.5, 1.0);
    modes.set(1, 23_000.0, 0.5, 1.0);
    let sound: Vec<f32> = (0..24_000)
        .map(|i| modes.tick(if i == 0 { 1.0 } else { 0.0 }))
        .collect();
    let rate = f64::from(RATE);
    let found = tone::pitch(&sound[..4800], rate, 200.0, 2000.0).unwrap();
    assert!(tone::cents(found.hz, 500.0).abs() < 1.0);
    let read = tone::envelopes(&sound, rate, 500.0, 1, 0.01);
    let decay = tone::decay_seconds(&read.harmonics[0], read.step).unwrap();
    assert!((decay - 0.5).abs() < 0.01, "{decay}");
    assert_eq!(modes.gain[1], 0.0);
    modes.stop();
    assert_eq!(modes.tick(0.0), 0.0);
}

/// A gesture rises while the note is held, falls after it, and starts at the
/// first note's pitch with no glide.
#[test]
fn a_gesture_follows_the_note() {
    let mut hand = Gesture::new(RATE);
    let mut play = Play {
        hz: 300.0,
        gate: true,
        strike: true,
        velocity: 1.0,
        controls: &[0.0; 4],
    };
    hand.tick(&play);
    assert_eq!(hand.hz, 300.0);
    (0..9600).for_each(|_| hand.tick(&play));
    assert!(hand.level > 0.99);
    play.gate = false;
    (0..19_200).for_each(|_| hand.tick(&play));
    assert!(hand.level < 0.01);
}

/// The sound of `id` at 220 Hz with control `index` at `value`, after it has
/// settled.
fn settled(id: &str, index: usize, value: f32) -> Vec<f32> {
    let mut scene = Scene::of_one_note(find(id).unwrap(), 220.0, 1.5, 1.5);
    scene.controls[index] = value;
    Player::of_scene(scene, RATE).play(1.5)[57_600..].to_vec()
}

/// The size of a sound.
fn rms(sound: &[f32]) -> f32 {
    (sound.iter().map(|x| x * x).sum::<f32>() / sound.len() as f32).sqrt()
}

/// A still bow is silent, and a bow drawn either way plays the same note as
/// loudly.
#[test]
fn the_bow_works_both_ways() {
    assert!(rms(&settled("bowed-string", 0, 0.0)) < 1e-3);
    let (there, back) = (settled("bowed-string", 0, 0.2), settled("bowed-string", 0, -0.2));
    assert!(rms(&there) > 0.05);
    assert!((rms(&there) / rms(&back) - 1.0).abs() < 0.02);
}

/// The reed is silent below a third of the pressure that shuts it and speaks
/// above, as the theory says (Fletcher, section 6).
#[test]
fn the_reed_needs_a_third_of_the_closing_pressure() {
    assert!(rms(&settled("reed", 0, 25.0)) < 0.02);
    assert!(rms(&settled("reed", 0, 45.0)) > 0.1);
}

/// A still player makes no sound on a flute or a brass.
#[test]
fn no_breath_is_silence() {
    for id in ["flute", "brass"] {
        assert!(rms(&settled(id, 0, 0.0)) < 1e-3, "{id}");
    }
}

/// Every sketch counts its buffers in its size.
#[test]
fn a_copy_knows_its_size() {
    for entry in catalogue() {
        let bytes = (entry.make)(RATE).bytes();
        assert!((64..64 * 1024).contains(&bytes), "{}: {bytes}", entry.id);
    }
    assert!((find("bowed-string").map(|i| (catalogue()[i].make)(RATE).bytes())) > Some(16_000));
}

/// A filter set for 48 kHz does the same at another rate.
#[test]
fn a_filter_keeps_its_tone_at_another_rate() {
    assert!((at_rate(0.6, RATE) - 0.6).abs() < 1e-6);
    let seconds = |share: f32, rate: f32| -1.0 / (1.0 - share).ln() / rate;
    let (here, there) = (seconds(0.3, RATE), seconds(at_rate(0.3, 96_000.0), 96_000.0));
    assert!((here / there - 1.0).abs() < 1e-4);
    assert_eq!(lag(0.5), 1.0);
    let mut kept = Kept::new();
    assert_eq!(kept.of(2.0, |x| x + 1.0), 3.0);
    assert_eq!(kept.of(2.0, |_| unreachable!()), 3.0);
}
