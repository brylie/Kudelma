//! What each drum must do, beside what the lab's report measures.

use super::*;
use crate::instrument::{catalogue, find};
use crate::player::Player;
use crate::scene::Scene;
use loom_analysis::tone;

const RATE: f32 = 48_000.0;

const ALL: [(&str, &Kind); 6] = [
    ("timpani", &TIMPANI),
    ("tom", &TOM),
    ("bass-drum", &BASS_DRUM),
    ("snare-drum", &SNARE_DRUM),
    ("frame-drum", &FRAME_DRUM),
    ("hand-drum", &HAND_DRUM),
];

/// A hard stick, in percent, as the lab counts it.
const HARD: f32 = 80.0;

/// One stroke on `id` at `hz`, heard for `seconds`. `set` names controls and
/// their values.
fn played(id: &str, hz: f32, velocity: f32, seconds: f64, set: &[(&str, f32)]) -> Vec<f32> {
    let index = find(id).unwrap();
    let mut scene = Scene::of_one_note(index, hz, seconds, seconds);
    scene.notes[0].velocity = velocity;
    for (name, value) in set {
        let controls = catalogue()[index].controls;
        let k = controls.iter().position(|control| control.id == *name).unwrap();
        scene.controls[k] = *value;
    }
    Player::of_scene(scene, RATE).play(seconds)
}

/// How high the partial at `hz` stands in `sound`, in decibels.
fn level(sound: &[f32], hz: f32) -> f64 {
    tone::harmonics(sound, f64::from(RATE), f64::from(hz), 1)[0]
}

/// The size of a part of a sound, from one time to another.
fn size(sound: &[f32], from: f32, to: f32) -> f32 {
    let part = &sound[(from * RATE) as usize..(to * RATE) as usize];
    (part.iter().map(|x| x * x).sum::<f32>() / part.len() as f32).sqrt()
}

/// No mode moves at the rim, so every rim is a zero of its Bessel function.
#[test]
fn the_rim_stands_still() {
    for (across, zeros) in ZEROS.iter().enumerate() {
        for &zero in zeros {
            let at = bessel(across as u32, f64::from(zero));
            assert!(at.abs() < 1e-4, "J{across}({zero}) is {at}");
        }
    }
}

/// On the drum that was measured, the timpani's modes ring where and as long as
/// the table says.
#[test]
fn timpani_ring_as_measured() {
    // Played soft, so the pitch does not fall.
    let sound = played("timpani", 172.0, 0.2, 1.5, &[("hardness", HARD)]);
    for (hz, seconds) in [(172.0, 0.8), (258.0, 1.7), (338.84, 2.7), (419.68, 1.7), (500.52, 2.6)] {
        let found = tone::partial_near(&sound[4800..24_000], f64::from(RATE), hz, 40.0).unwrap();
        assert!(tone::cents(found, hz).abs() < 3.0, "{hz} Hz is at {found}");
        let part = |from: usize| level(&sound[from..from + 9600], hz as f32);
        let ring = 60.0 * 0.3 / (part(9600) - part(24_000));
        assert!((ring / seconds - 1.0).abs() < 0.12, "{hz} Hz rings {ring} s");
    }
}

/// A hard blow starts sharp and comes down, and a soft one hardly moves. The tom
/// starts as far up as Dahl measured.
#[test]
fn a_hard_blow_starts_sharp() {
    let mut skin = Skin::new(&TOM, RATE);
    skin.look(116.0, 1.0, 1.0, 0.0);
    for (velocity, from, to) in [(1.0, 300.0, 360.0), (0.25, 5.0, 30.0)] {
        skin.pull = 0.0;
        skin.strike(50.0, 75.0, velocity);
        skin.look(116.0, 1.0, 1.0, 0.0);
        let cents = 1200.0 * skin.sharp.log2();
        assert!((from..to).contains(&cents), "{velocity}: {cents} cents");
        // Dahl's drum is back after about 0.15 s.
        for _ in 0..(0.3 * RATE) as u32 / LOOK {
            skin.look(116.0, 1.0, 1.0, 0.0);
        }
        let cents = 1200.0 * skin.sharp.log2();
        assert!(cents < 0.03 * to, "{velocity}: still {cents} cents");
    }
}

/// With no pitch drop, nothing is sharp at any strength.
#[test]
fn the_drop_can_be_left_out() {
    let sound = played("tom", 110.0, 1.0, 0.3, &[("drop", 0.0)]);
    let found = tone::partial_near(&sound[..9600], f64::from(RATE), 110.0, 400.0).unwrap();
    assert!(tone::cents(found, 110.0).abs() < 5.0, "{found}");
}

/// In the middle, only the round modes sound. Near the rim, the others do.
#[test]
fn the_place_chooses_the_modes() {
    let at = |place: f32| {
        let sound = played("timpani", 130.81, 0.3, 0.4, &[("place", place)]);
        level(&sound[2400..], 130.81) - level(&sound[2400..], 130.81 * 0.81)
    };
    assert!(at(100.0) < at(25.0) - 12.0, "{} and {}", at(100.0), at(25.0));
    for (_, kind) in ALL {
        let skin = Skin::new(kind, RATE);
        let lines = kind.modes.iter().position(|mode| mode.across > 0).unwrap();
        assert!(skin.takes(lines, from_middle(100.0)).abs() < 0.15);
        assert!(skin.takes(lines, from_middle(50.0)).abs() > 0.4);
    }
}

/// The snares keep still under a soft stroke, rattle under a hard one, and come
/// after the stick.
#[test]
fn snares_need_a_push() {
    let rattle = |velocity: f32, tension: f32| -> Vec<f32> {
        let with = |snares: f32| {
            let set = [("snares", snares), ("tension", tension)];
            played("snare-drum", 185.0, velocity, 0.3, &set)
        };
        with(100.0).iter().zip(with(0.0)).map(|(a, b)| a - b).collect()
    };
    let soft = rattle(0.04, 100.0);
    assert!(soft.iter().all(|x| x.abs() < 1e-4), "a soft stroke rattles");
    let hard = rattle(1.0, 40.0);
    assert!(size(&hard, 0.0, 0.1) > 0.01);
    assert!(size(&hard, 0.0, 0.002) < 0.35 * size(&hard, 0.006, 0.015));
    let tight = rattle(1.0, 100.0);
    assert!(size(&tight, 0.05, 0.1) < 0.5 * size(&hard, 0.05, 0.1));
}

/// A hand on the skin stops it.
#[test]
fn a_hand_stops_the_skin() {
    for (id, kind) in ALL {
        let left = |damp: f32| {
            let sound = played(id, kind.hz, 0.5, 0.5, &[("damp", damp)]);
            size(&sound, 0.1, 0.15)
        };
        assert!(left(80.0) < 0.1 * left(0.0), "{id}");
    }
}

/// A roll at full strength grows to a level and stays there.
#[test]
fn a_roll_does_not_run_away() {
    for (id, kind) in ALL {
        let mut player = Player::new(find(id).unwrap(), RATE);
        let mut tops = Vec::new();
        for _ in 0..60 {
            player.note(0, kind.hz);
            let sound = player.play(0.06);
            tops.push(sound.iter().fold(0.0f32, |a, b| a.max(b.abs())));
        }
        let top = |part: &[f32]| part.iter().fold(0.0f32, |a, b| a.max(*b));
        assert!(top(&tops) < 0.9, "{id} reaches {}", top(&tops));
        assert!(top(&tops[40..]) < 1.15 * top(&tops[10..40]), "{id} still grows");
    }
}

/// A pedal tunes the skin while it rings, and the next note does not cut off
/// the last.
#[test]
fn a_skin_is_tuned_while_it_rings() {
    let mut player = Player::new(find("timpani").unwrap(), RATE);
    player.note(0, 110.0);
    let _ = player.play(0.2);
    player.bend_all(3.0);
    let sound = player.play(0.6);
    let wanted = 110.0 * 2f64.powf(0.25);
    let found = tone::partial_near(&sound[4800..], f64::from(RATE), wanted, 60.0).unwrap();
    assert!(tone::cents(found, wanted).abs() < 5.0, "{found}");
}

/// No control makes a click when it moves while the skin rings.
#[test]
fn moved_controls_do_not_click() {
    let index = find("snare-drum").unwrap();
    for (k, control) in catalogue()[index].controls.iter().enumerate() {
        let step = |moves: bool| {
            let mut player = Player::new(index, RATE);
            // The rattle is noise, and would hide a click.
            player.set(5, 0.0);
            player.note(0, 185.0);
            let _ = player.play(0.1);
            let mut sound = Vec::new();
            for end in [0.0, 1.0] {
                if moves && k != 5 {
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
