//! What each plucked string must do, beside what the lab's report measures.

use super::*;
use crate::instrument::{catalogue, find};
use crate::player::Player;
use crate::scene::Scene;
use loom_analysis::tone;

const RATE: f32 = 48_000.0;

const ALL: [(&str, &Kind); 6] = [
    ("nylon-guitar", &GUITAR),
    ("harp", &HARP),
    ("steel-guitar", &STEEL),
    ("lute", &LUTE),
    ("koto", &KOTO),
    ("kora", &KORA),
];

/// A hard plectrum, in percent, as the lab counts it.
const HARD: f32 = 90.0;

/// `id` plays `hz` for `length` seconds, and is heard for `seconds`. `set`
/// names controls and their values.
fn played(id: &str, hz: f32, [length, seconds]: [f64; 2], set: &[(&str, f32)]) -> Vec<f32> {
    let index = find(id).unwrap();
    let mut scene = Scene::of_one_note(index, hz, length, seconds);
    for (name, value) in set {
        let controls = catalogue()[index].controls;
        let k = controls.iter().position(|control| control.id == *name).unwrap();
        scene.controls[k] = *value;
    }
    Player::of_scene(scene, RATE).play(seconds)
}

/// The size of a part of a sound, from one time to another.
fn size(sound: &[f32], from: f32, to: f32) -> f32 {
    let part = &sound[(from * RATE) as usize..(to * RATE) as usize];
    (part.iter().map(|x| x * x).sum::<f32>() / part.len() as f32).sqrt()
}

/// The ring times follow Woodhouse's equation 8. The numbers are worked out by
/// hand from his table 1 for the open B string: 7.6 s for the first partial,
/// 3.0 s for the fifth, and 0.45 s for the twentieth.
#[test]
fn a_string_loses_as_woodhouse_says() {
    let b = GUITAR.string(246.94);
    for (n, seconds) in [(1.0, 7.6), (5.0, 3.0), (10.0, 1.5), (20.0, 0.45)] {
        let ring = b.ring(n);
        assert!((ring / seconds - 1.0).abs() < 0.05, "partial {n}: {ring} s");
    }
    let stiffness = b.make(1.0, 0.0).stiffness;
    assert!((stiffness / 7.0e-5 - 1.0).abs() < 0.03, "{stiffness}");
}

/// A stopped string is the open one made shorter, and a harp's lies between its
/// neighbours.
#[test]
fn every_note_has_a_string() {
    let a = GUITAR.string(130.81);
    assert_eq!(a.tension, 73.9);
    assert!((a.length - 0.65 * 110.0 / 130.81).abs() < 1e-5);
    let d = HARP.string(400.0);
    assert!((0.31..0.542).contains(&d.length) && (129.0..168.0).contains(&d.tension));
    for (_, kind) in ALL {
        for hz in [30.0, 100.0, 1000.0, 4000.0] {
            let string = kind.string(hz);
            assert!(string.length > 0.0 && string.ring(1.0) > 0.1, "{hz}");
        }
    }
}

/// A string plucked at a fifth of its length has no fifth partial.
#[test]
fn the_place_leaves_partials_out() {
    let set = [("place", 20.0), ("body", 0.0), ("hardness", HARD)];
    let sound = played("nylon-guitar", 110.0, [0.5, 0.5], &set);
    let levels = tone::harmonics(&sound, f64::from(RATE), 110.0, 6);
    assert!(
        levels[4] < levels[3] - 15.0 && levels[4] < levels[5] - 15.0,
        "{levels:?}"
    );
}

/// A harmonic leaves out every odd partial, so it sounds an octave up.
#[test]
fn a_harmonic_is_an_octave_up() {
    for (id, _) in ALL {
        let sound = played(id, 220.0, [0.5, 0.5], &[("technique", 1.0), ("body", 0.0)]);
        let levels = tone::harmonics(&sound, f64::from(RATE), 220.0, 3);
        assert!(
            levels[0] < levels[1] - 25.0 && levels[2] < levels[1] - 10.0,
            "{id}: {levels:?}"
        );
    }
}

/// Letting go stops a guitar's string, and not a harp's, unless the player says
/// otherwise.
#[test]
fn let_ring_lets_it_ring() {
    for (id, kind) in ALL {
        let left = |set: &[(&str, f32)]| {
            let sound = played(id, 220.0, [0.3, 1.2], set);
            size(&sound, 0.9, 1.1) / size(&sound, 0.1, 0.3)
        };
        assert_eq!(left(&[]) > 0.05, kind.rings_on, "{id}");
        assert!(left(&[("let-ring", 0.0)]) < 0.01, "{id}");
        assert!(left(&[("let-ring", 1.0)]) > 0.05, "{id}");
    }
}

/// The body answers as its sum of modes says, at and beside its peaks.
#[test]
fn the_body_answers_as_worked_out() {
    let mut body = Body::new(&GUITAR, RATE);
    for hz in [60.0f32, 91.0, 150.0, 205.0, 440.0, 1000.0, 3000.0] {
        body.ring.stop();
        let mut top = 0.0f32;
        for i in 0..48_000 {
            let out = body.tick((TAU * hz * i as f32 / RATE).sin(), 0.75);
            top = if i > 40_000 { top.max(out.abs()) } else { top };
        }
        let said = body.answer(hz, 0.75);
        assert!((top / said - 1.0).abs() < 0.12, "{hz} Hz: {top}, not {said}");
    }
}

/// Fast repeats of one string, and any jump from note to note, make no click
/// and do not grow.
#[test]
fn a_new_note_does_not_click() {
    let mut player = Player::new(find("nylon-guitar").unwrap(), RATE);
    let mut last = 0.0f32;
    let mut top = 0.0f32;
    for i in 0..40 {
        player.note(0, [110.0, 110.0, 82.41, 246.94][i % 4]);
        // While the finger lands, the old note fades in small steps.
        for _ in 0..90 {
            let now = player.tick();
            assert!((now - last).abs() < 0.12, "{} after {last}", now);
            last = now;
        }
        for _ in 0..4710 {
            last = player.tick();
            top = top.max(last.abs());
        }
    }
    assert!(top < 0.9, "{top}");
}

/// No control makes a click when it moves while the string rings.
#[test]
fn moved_controls_do_not_click() {
    let index = find("nylon-guitar").unwrap();
    for (k, control) in catalogue()[index].controls.iter().enumerate() {
        let step = |moves: bool| {
            let mut player = Player::new(index, RATE);
            player.note(0, 196.0);
            let _ = player.play(0.2);
            let mut sound = Vec::new();
            for end in [0.0, 1.0] {
                if moves {
                    player.set(k, control.at(end));
                }
                sound.extend(player.play(0.06));
            }
            sound
                .windows(3)
                .map(|x| (x[0] - 2.0 * x[1] + x[2]).abs())
                .fold(0.0f32, f32::max)
        };
        let (still, moved) = (step(false), step(true));
        assert!(moved < 2.5 * still + 5e-4, "{}: {moved}, not {still}", control.id);
    }
}

/// A bend while the note rings moves the pitch.
#[test]
fn a_string_bends() {
    let mut player = Player::new(find("koto").unwrap(), RATE);
    player.note(0, 293.66);
    let _ = player.play(0.2);
    player.bend_all(2.0);
    let sound = player.play(0.6);
    let found = tone::partial_near(&sound[4800..], f64::from(RATE), 329.63, 60.0).unwrap();
    assert!(tone::cents(found, 329.63).abs() < 5.0, "{found}");
}

/// Each partial of a nylon string rings as long as its losses say, up to the
/// last point of the fit. The wound strings are within a tenth, the middle
/// partials too. The plain ones bend the other way, where the filter is one
/// pole, and are within a fifth or a little more.
#[test]
fn partials_ring_as_the_losses_say() {
    for (hz, near) in [
        (82.41f32, 0.1),
        (110.0, 0.1),
        (146.83, 0.1),
        (246.94, 0.3),
        (329.63, 0.3),
    ] {
        let string = GUITAR.string(hz);
        let make = string.make(1.0, 0.0);
        let mut wire = Wire::new(LOWEST, RATE);
        wire.set(Loop::new(make, RATE), true);
        let sound: Vec<f32> = (0..96_000)
            .map(|i| wire.tick(if i == 0 { 1.0 } else { 0.0 }, 1.0))
            .collect();
        let len = tone::harmonic_window(f64::from(RATE), 80.0);
        for n in (1u8..=30).map(f32::from).filter(|n| n * hz < 2600.0) {
            let stretch = ((1.0 + make.stiffness * n * n) / (1.0 + make.stiffness)).sqrt();
            let level = |from: f32| {
                let from = (from * RATE) as usize;
                tone::harmonics(
                    &sound[from..from + len],
                    f64::from(RATE),
                    f64::from(hz * n * stretch),
                    1,
                )[0]
            };
            let wants = string.ring(n);
            let later = (wants * 0.2).clamp(0.1, 1.5);
            let gives = 60.0 * later / (level(0.02) - level(0.02 + later)) as f32;
            assert!(
                (gives / wants - 1.0).abs() < near,
                "{hz} Hz, partial {n}: {gives} s, not {wants} s"
            );
        }
    }
}

/// The body is in the pluck and nothing is worked out after the string: once
/// the pluck has gone, the Body control changes nothing.
#[test]
fn the_body_is_in_the_pluck() {
    for (id, _) in ALL {
        let index = find(id).unwrap();
        let body = catalogue()[index].controls.iter().position(|c| c.id == "body").unwrap();
        let late = |at: f32| {
            let mut player = Player::new(index, RATE);
            player.note(0, 220.0);
            let _ = player.play(3.0);
            player.set(body, at);
            player.play(0.2)
        };
        let (without, with) = (late(0.0), late(100.0));
        let moved = without
            .iter()
            .zip(&with)
            .map(|(a, b)| (a - b).abs())
            .fold(0.0f32, f32::max);
        assert!(size(&with, 0.0, 0.2) > 1e-4, "{id} is silent");
        assert!(moved < 1e-5, "{id}: {moved}");
    }
}
