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
    VIOLA_ENTRY
        .controls
        .iter()
        .position(|control| control.id == id)
        .unwrap()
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
            let (speed, _) = arm.tick(0.5, 0.0, true, turns, 5.0, true);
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
/// high note on smooth hair then has little that is not its own: nothing within
/// 35 dB below it.
#[test]
fn high_notes_are_clean() {
    for k in 24..37 {
        let hz = 130.81 * (k as f32 / 12.0).exp2();
        let sound = played(hz, RATE, &[("hair", 0.0)]);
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
    let mut arm = Arm::new(VIOLA.bow, RATE);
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
    let mut arm = Arm::new(VIOLA.bow, RATE);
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
        let mut arm = Arm::new(VIOLA.bow, RATE);
        (0..960_000)
            .position(|_| {
                arm.tick(speed, 0.0, true, true, 5.0, true);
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
            if control.id == "technique" {
                // A technique is picked up at the next note.
                player.note(0, 220.0);
            }
            let sound = player.play(1.5);
            let cents = off(&sound, 220.0);
            assert!(cents.abs() < 10.0, "{} at {end}: {cents} cents", control.id);
        }
    }
}

/// The number of a technique in the control's list.
fn technique(way: Technique) -> f32 {
    (0..7)
        .map(|number| number as f32)
        .find(|&number| Technique::of(number) == way)
        .unwrap()
}

/// The viola's notes at `hz`, each with its start and its length, in one `way`.
fn notes(way: Technique, rate: f32, notes: &[(f32, f64, f64)], seconds: f64) -> Vec<f32> {
    let index = find("viola").unwrap();
    let mut player = Player::new(index, rate);
    player.set(number("technique"), technique(way));
    (0..(seconds * f64::from(rate)) as u64)
        .map(|frame| {
            let is = |at: f64| (at * f64::from(rate)).round() as u64 == frame;
            for &(hz, start, length) in notes {
                if is(start + length) {
                    player.release(0);
                }
                if is(start) {
                    player.note(0, hz);
                }
            }
            player.tick()
        })
        .collect()
}

/// The size of 10 ms of a sound from `at` seconds on.
fn at(sound: &[f32], at: f64) -> f32 {
    let from = (at * f64::from(RATE)) as usize;
    size(&sound[from..from + 480])
}

/// Every technique that leaves the string a steady pitch is in tune at each
/// rate. A harmonic sounds an octave up.
#[test]
fn techniques_are_in_tune() {
    for rate in [44_100.0, 48_000.0, 96_000.0] {
        for hz in [130.81, 220.0, 440.0, 880.0] {
            for (way, times) in [
                (Technique::Long, 1.0),
                (Technique::Joined, 1.0),
                (Technique::Bounced, 1.0),
                (Technique::Harmonic, 2.0),
                (Technique::Plucked, 1.0),
            ] {
                let sound = notes(way, rate, &[(hz, 0.0, 1.0)], 0.5);
                let wanted = f64::from(hz) * times;
                let from = (0.15 * rate) as usize;
                let found = tone::pitch(
                    &sound[from..from + (0.2 * rate) as usize],
                    f64::from(rate),
                    wanted / 1.7,
                    wanted * 1.7,
                );
                let cents = tone::cents(found.unwrap().hz, wanted);
                assert!(cents.abs() < 5.0, "{way:?} {hz} Hz at {rate}: {cents} cents");
            }
        }
    }
}

/// Hammered, bounced, and plucked notes end by themselves while the key is down,
/// and a long note does not.
#[test]
fn short_notes_end() {
    let left = |way| {
        let sound = notes(way, RATE, &[(220.0, 0.0, 2.0)], 1.0);
        at(&sound, 0.8) / at(&sound, 0.06)
    };
    for way in [Technique::Hammered, Technique::Bounced, Technique::Plucked] {
        assert!(left(way) < 0.1, "{way:?}: {}", left(way));
    }
    assert!(left(Technique::Long) > 0.5);
}

/// A short stroke is played to its end, however short the key was down.
#[test]
fn a_short_key_gives_a_whole_stroke() {
    for way in [Technique::Hammered, Technique::Bounced] {
        let long = notes(way, RATE, &[(220.0, 0.0, 1.0)], 0.2);
        let short = notes(way, RATE, &[(220.0, 0.0, 0.02)], 0.2);
        assert!((at(&short, 0.07) / at(&long, 0.07) - 1.0).abs() < 0.05, "{way:?}");
    }
}

/// A small gap between two joined notes is not heard, and between two long ones
/// the sound falls.
#[test]
fn joined_notes_have_no_gap() {
    let gap = |way| {
        let sound = notes(way, RATE, &[(220.0, 0.0, 0.5), (247.0, 0.56, 0.5)], 1.0);
        at(&sound, 0.55) / at(&sound, 0.4)
    };
    let (joined, long) = (gap(Technique::Joined), gap(Technique::Long));
    assert!(joined > 0.7, "joined: {joined}");
    assert!(long < 0.6 * joined, "long: {long}");
}

/// A trembling bow turns thirteen times a second, and the sound dips each time.
#[test]
fn a_trembling_bow_dips() {
    let sound = notes(Technique::Trembling, RATE, &[(440.0, 0.0, 2.0)], 2.0);
    let sizes: Vec<_> = (50..150).map(|k| at(&sound, f64::from(k) * 0.01)).collect();
    let half = 0.7 * sizes.iter().copied().fold(0.0, f32::max);
    let dips = sizes.windows(2).filter(|two| two[0] >= half && two[1] < half).count();
    assert!((12..=14).contains(&dips), "{dips} dips");
}

/// A technique chosen during a note changes nothing until the next one.
#[test]
fn a_technique_waits_for_the_next_note() {
    let run = |changes: bool| {
        let mut player = Player::new(find("viola").unwrap(), RATE);
        player.note(0, 220.0);
        let mut sound = player.play(0.3);
        if changes {
            player.set(number("technique"), technique(Technique::Plucked));
        }
        sound.extend(player.play(0.3));
        player.note(0, 220.0);
        (sound, player.play(0.5))
    };
    let ((before, after), (same, plucked)) = (run(false), run(true));
    assert_eq!(before, same);
    assert!(at(&plucked, 0.45) < 0.2 * at(&after, 0.45));
}

/// A finger that rocks moves the pitch by as much as it is asked to.
#[test]
fn the_pitch_follows_vibrato() {
    let mut player = Player::new(find("viola").unwrap(), RATE);
    player.note(0, 440.0);
    let sound: Vec<_> = (0..96_000)
        .map(|frame| {
            player.bend_all(0.3 * (TAU * 5.5 * frame as f32 / RATE).sin());
            player.tick()
        })
        .collect();
    let found: Vec<_> = (0..90)
        .map(|k| {
            let from = 48_000 + k * 480;
            tone::cents(
                tone::pitch(&sound[from..from + 960], 48_000.0, 300.0, 600.0)
                    .unwrap()
                    .hz,
                440.0,
            )
        })
        .collect();
    let (low, high) = found.iter().fold((0.0f64, 0.0f64), |(l, h), &c| (l.min(c), h.max(c)));
    assert!(
        (-35.0..-22.0).contains(&low) && (22.0..35.0).contains(&high),
        "{low} to {high}"
    );
}

/// A mute takes the high partials away and leaves the pitch.
#[test]
fn a_mute_darkens() {
    let (open, muted) = (played(220.0, RATE, &[]), played(220.0, RATE, &[("mute", 100.0)]));
    let rough = |sound: &[f32]| {
        let steps: Vec<_> = sound.windows(2).map(|two| two[1] - two[0]).collect();
        size(&steps) / size(sound)
    };
    assert!(rough(&muted) < 0.7 * rough(&open), "{} {}", rough(&muted), rough(&open));
    assert!(off(&muted, 220.0).abs() < 5.0);
}

/// Every technique stays finite and within the limit while all else moves.
#[test]
fn techniques_are_safe() {
    let index = find("viola").unwrap();
    for way in 0..7 {
        let mut player = Player::new(index, RATE);
        for step in 0..60u32 {
            for (i, control) in VIOLA_ENTRY.controls.iter().enumerate() {
                let x = (step * 7919 + i as u32 * 104_729).wrapping_mul(2_654_435_761) >> 16;
                let x = x as f32 / 65_535.0;
                player.set(i, control.min + x * (control.max - control.min));
            }
            player.set(number("technique"), way as f32);
            player.note(0, 130.0 * (step % 25) as f32 / 8.0 + 131.0);
            let _ = player.play(0.1);
            if step % 3 == 0 {
                player.release(0);
            }
            let _ = player.play(0.1);
        }
        let faults = player.faults();
        assert_eq!((faults.limited, faults.not_finite), (0, 0), "technique {way}");
    }
}

/// Fast plucks do not pile up: the finger stops the string first.
#[test]
fn plucks_do_not_pile_up() {
    for hz in [131.0, 220.0, 440.0] {
        let mut player = Player::new(find("viola").unwrap(), RATE);
        player.set(number("technique"), technique(Technique::Plucked));
        let peaks: Vec<_> = (0..12)
            .map(|_| {
                player.note(0, hz);
                player.play(0.1).iter().fold(0.0f32, |most, x| most.max(x.abs()))
            })
            .collect();
        let most = peaks.iter().copied().fold(0.0, f32::max);
        assert!(most < 2.0 * peaks[0], "{hz} Hz: {peaks:?}");
    }
}

/// How far the sound between the partials is below the partials, in decibels.
fn between(hz: f32, rate: f32, hair: f32) -> f32 {
    let sound = played(hz, rate, &[("hair", hair)]);
    let mut spectrum = tone::Spectrum::new(32_768);
    let mut levels = vec![0.0; spectrum.bins()];
    let from = (0.5 * rate) as usize;
    spectrum.read(&sound[from..from + 32_768], &mut levels);
    let (mut on, mut off) = (0.0, 0.0);
    for (k, level) in levels.iter().enumerate() {
        let part = k as f32 * rate / 32_768.0 / hz;
        let power = 10.0f32.powf(level / 10.0);
        if !(0.5..20.0).contains(&part) {
            continue;
        }
        if (part - part.round()).abs() < 0.1 {
            on += power;
        } else {
            off += power;
        }
    }
    10.0 * (off / on).log10()
}

/// Rough hair adds the same noise at every sample rate, and leaves the pitch.
#[test]
fn rough_hair_is_heard() {
    for hz in [131.0, 440.0] {
        let [low, usual, high] = [44_100.0, RATE, 96_000.0].map(|rate| between(hz, rate, 100.0));
        assert!(
            (low - usual).abs() < 2.0 && (high - usual).abs() < 2.0,
            "{low} {usual} {high}"
        );
        let smooth = between(hz, RATE, 0.0);
        assert!(usual > smooth + 15.0, "{hz} Hz: {smooth} to {usual} dB");
        let cents = off(&played(hz, RATE, &[("hair", 100.0)]), hz);
        assert!(cents.abs() < 5.0, "{hz} Hz: {cents} cents");
    }
}

/// Each instrument's number in the catalogue, its lowest note, and how many
/// semitones it plays.
fn family() -> [(usize, f32, i32); 6] {
    [
        ("violin", 196.0, 41),
        ("viola", 130.81, 33),
        ("cello", 65.41, 45),
        ("double-bass", 41.2, 39),
        ("viola-da-gamba", 73.42, 31),
        ("erhu", 293.66, 36),
    ]
    .map(|(id, lowest, notes)| (find(id).unwrap(), lowest, notes))
}

/// The whole family is in tune over its whole range, at each sample rate.
#[test]
fn the_family_is_in_tune() {
    for (index, lowest, notes) in family() {
        // Every other note, and the top one, which may be odd.
        for k in (0..notes).step_by(2).chain([notes]) {
            let hz = lowest * (k as f32 / 12.0).exp2();
            for rate in [44_100.0, 48_000.0, 96_000.0] {
                let sound = Player::of_scene(Scene::of_one_note(index, hz, 1.6, 1.6), rate).play(1.6);
                let h = f64::from(hz);
                let from = rate as usize;
                let part = &sound[from..from + from / 2];
                let found = tone::pitch(part, f64::from(rate), h / 1.7, h * 1.7).unwrap();
                let cents = tone::cents(found.hz, h);
                assert!(cents.abs() < 5.0, "{index}: {hz} Hz at {rate}: {cents} cents");
            }
        }
    }
}

/// A short stroke and a pluck sound on every instrument, and die away.
#[test]
fn the_family_has_its_techniques() {
    for (index, lowest, _) in family() {
        for way in [Technique::Hammered, Technique::Bounced, Technique::Plucked] {
            let mut player = Player::new(index, RATE);
            player.set(number("technique"), technique(way));
            player.note(0, 2.0 * lowest);
            let sound = player.play(3.0);
            let peak = sound.iter().fold(0.0f32, |most, x| most.max(x.abs()));
            assert!((0.04..0.5).contains(&peak), "{index} {way:?}: {peak}");
            assert!(at(&sound, 2.9) < 0.05 * peak, "{index} {way:?} rings on");
        }
    }
}

/// A bow too slow to gather speed for the stroke it is asked for still draws a
/// stroke: it turns at its ends, and not on the way.
#[test]
fn a_heavy_stroke_fits_the_bow() {
    let mut arm = Arm::new(0.55, RATE);
    let mut turns = 0;
    let mut top = 0.0f32;
    let mut way = arm.way;
    for _ in 0..10 * RATE as usize {
        let (speed, _) = arm.tick(0.96, 0.0, true, true, 0.5, true);
        top = top.max(speed.abs());
        turns += usize::from(arm.way != way);
        way = arm.way;
    }
    assert!((1..10).contains(&turns), "{turns} turns in 10 seconds");
    assert!(top > 0.4, "{top} m/s");
}

/// A bowed note that starts while a finger is still on the string takes the
/// finger away.
#[test]
fn a_bowed_note_lifts_the_finger() {
    let fiddle = |taken: Technique| {
        let mut fiddle = Fiddle::new(&VIOLA, RATE);
        let mut controls: Vec<f32> = VIOLA_ENTRY.controls.iter().map(|control| control.default).collect();
        for (way, samples) in [(Technique::Plucked, 96), (taken, 1)] {
            controls[number("technique")] = technique(way);
            for i in 0..samples {
                fiddle.tick(&Play {
                    strike: i == 0,
                    gate: true,
                    hz: 220.0,
                    velocity: 1.0,
                    controls: &controls,
                });
            }
        }
        (fiddle.touching, fiddle.slipping)
    };
    assert_eq!(fiddle(Technique::Long), (0.0, 0.0));
    let (touching, slipping) = fiddle(Technique::Plucked);
    assert!(touching > 0.9 * TOUCHES && slipping == 1.0);
}

/// A strike while the string moves to a new length does not stop it on the
/// way.
#[test]
fn a_strike_lets_the_string_arrive() {
    let mut fiddle = Fiddle::new(&VIOLA, RATE);
    let mut look = |place: f32, samples: u32| {
        fiddle.look(220.0, 0.2, 0.5, place, [true, true]);
        for _ in 0..samples {
            fiddle.nut.read();
            fiddle.bridge.read();
        }
        [&fiddle.nut, &fiddle.bridge].map(|half| half.delay)
    };
    // While the bow moves, the loss is made anew at every fourth look. If the
    // bow stops at that look, nothing is left to do but to arrive.
    let last = 0.2;
    let mut settled = [0.0; 2];
    for _ in 0..12 {
        settled = look(last, LOOK);
    }
    for moves in 0..4 {
        for _ in 0..12 {
            look(0.1, LOOK);
        }
        for step in 0..moves {
            look(0.11 + 0.01 * step as f32, LOOK);
        }
        // The strike comes 5 samples after the bow's last move.
        look(last, 5);
        let mut struck = [0.0; 2];
        for _ in 0..12 {
            struck = look(last, LOOK);
        }
        for (a, b) in struck.iter().zip(settled) {
            assert!((a - b).abs() < 0.01, "after {moves} moves: {struck:?}, not {settled:?}");
        }
    }
}

/// A harmonic that sounds the violin's top note is in tune at the lowest rate the
/// lab takes. Higher harmonics sound above its range, and are flat by up to 20
/// cents at every rate.
#[test]
fn a_harmonic_is_in_tune_up_to_the_top_note() {
    let rate = 44_100.0;
    let mut scene = Scene::of_one_note(find("violin").unwrap(), 1046.5, 1.5, 1.5);
    scene.controls[number("technique")] = technique(Technique::Harmonic);
    let sound = Player::of_scene(scene, rate).play(1.5);
    let found = tone::pitch(&sound[44_100..54_000], f64::from(rate), 1500.0, 2600.0).unwrap();
    let off = tone::cents(found.hz, 2093.0);
    assert!(off.abs() < 5.0, "{off} cents");
}
