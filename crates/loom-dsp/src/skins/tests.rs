//! The drums against their tables and their promises. The lab measures their
//! sound: tuning, rings, snares, and rolls.

use super::*;
use crate::testing::{level_at, subnormals};

const RATE: f32 = 48_000.0;

/// `skin` for `count` samples after a strike that may land on the first.
fn play(skin: &mut Skin, settings: &Settings, strike: Option<f32>, count: usize) -> Vec<f32> {
    (0..count)
        .map(|i| skin.tick(settings, strike.filter(|_| i == 0)))
        .collect()
}

/// The highest sample of `sound`.
fn top(sound: &[f32]) -> f32 {
    sound.iter().fold(0.0, |top, x| top.max(x.abs()))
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

/// The first mode of every table carries the note, and the table leaves room
/// for drawn modes above it.
#[test]
fn every_table_fits() {
    for drum in Instrument::ALL {
        let kind = drum.kind();
        assert_eq!(kind.modes[0].ratio, 1.0, "{drum:?}");
        assert!(kind.modes.len() < MODES, "{drum:?}");
        assert!((drum.rings_for(kind.hz) - kind.modes[0].ring).abs() < 1e-6);
        assert!(drum.rings_for(2.0 * kind.hz) < kind.modes[0].ring);
    }
    let snares: Vec<_> = Instrument::ALL.into_iter().filter(|d| d.has_snares()).collect();
    assert_eq!(snares, [Instrument::SnareDrum]);
}

/// Half of a knob is each drum's usual stick and place, and the ends are the
/// ends of what there is.
#[test]
fn half_a_knob_is_the_usual_one() {
    for drum in Instrument::ALL {
        let usual = Settings::usual(drum, drum.usual_hz());
        assert_eq!([0.0, 0.5, 1.0].map(|k| drum.hardness_at(k)), [0.0, usual.hardness, 1.0]);
        assert_eq!([0.0, 0.5, 1.0].map(|k| drum.place_at(k)), [0.0, usual.place, 1.0]);
    }
}

/// A hard blow starts sharp and comes down, and a soft one hardly moves. The tom
/// starts as far up as Dahl measured.
#[test]
fn a_hard_blow_starts_sharp() {
    let mut skin = Skin::new(RATE, 1);
    skin.look(116.0, 1.0, 1.0, 0.0);
    for (velocity, from, to) in [(1.0, 300.0, 360.0), (0.25, 5.0, 30.0)] {
        skin.pull = 0.0;
        skin.strike(0.5, 0.75, velocity);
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

/// A mode with a still line through the middle takes nothing there, and takes
/// its share halfway out.
#[test]
fn the_middle_wakes_only_the_round_modes() {
    for drum in Instrument::ALL {
        let mut skin = Skin::new(RATE, 1);
        skin.become_one(drum);
        let line = drum.kind().modes.iter().position(|mode| mode.across > 0).unwrap();
        assert!(skin.takes(line, from_middle(1.0)).abs() < 0.15, "{drum:?}");
        assert!(skin.takes(line, from_middle(0.5)).abs() > 0.4, "{drum:?}");
    }
}

/// The drum, the stick, and the place wait for the next stroke: until then what
/// rings goes on as it was.
#[test]
fn a_change_waits_for_the_stroke() {
    let tom = Settings::usual(Instrument::Tom, 110.0);
    let other = Settings {
        instrument: Instrument::Timpani,
        hardness: 1.0,
        place: 0.1,
        ..tom
    };
    let (mut one, mut two) = (Skin::new(RATE, 1), Skin::new(RATE, 1));
    let _ = play(&mut one, &tom, Some(1.0), 1000);
    let _ = play(&mut two, &tom, Some(1.0), 1000);
    assert_eq!(play(&mut one, &tom, None, 5000), play(&mut two, &other, None, 5000));
    let _ = play(&mut two, &other, Some(1.0), 1);
    assert_eq!(two.instrument(), Instrument::Timpani);
}

/// After a change, a drum sounds as it does new once the old one has given way,
/// and the change is no step.
#[test]
fn a_changed_drum_is_a_new_one() {
    let bass = Settings::usual(Instrument::BassDrum, 40.0);
    let hand = Settings::usual(Instrument::HandDrum, 313.0);
    let mut used = Skin::new(RATE, 1);
    let before = play(&mut used, &bass, Some(1.0), 9000);
    let after = play(&mut used, &hand, Some(1.0), 9000);
    let new = play(&mut Skin::new(RATE, 1), &hand, Some(1.0), 9000);
    for (a, b) in after[2000..].iter().zip(&new[2000..]) {
        assert!((a - b).abs() < 1e-6);
    }
    let step = (after[0] - before[8999]).abs();
    let usual = new.windows(2).map(|x| (x[1] - x[0]).abs()).fold(0.0f32, f32::max);
    assert!(step <= usual, "{step}, not {usual}");
}

/// One seed gives one rattle, another gives another, and neither changes the
/// skin or a drum with no wires.
#[test]
fn the_seed_picks_the_rattle() {
    let sound = |drum: Instrument, snares: f32, seed: u32| {
        let settings = Settings {
            snares,
            ..Settings::usual(drum, drum.usual_hz())
        };
        play(&mut Skin::new(RATE, seed), &settings, Some(1.0), 4800)
    };
    let snare = Instrument::SnareDrum;
    assert_eq!(sound(snare, 0.6, 7), sound(snare, 0.6, 7));
    assert_ne!(sound(snare, 0.6, 7), sound(snare, 0.6, 8));
    assert_eq!(sound(snare, 0.0, 7), sound(snare, 0.0, 8));
    assert_eq!(sound(Instrument::Tom, 1.0, 7), sound(Instrument::Tom, 1.0, 8));
}

/// What the face shows follows the sound: both stand at 0 at rest, rise with a
/// stroke, and die away. Only wires rattle.
#[test]
fn what_is_shown_follows_the_sound() {
    for drum in Instrument::ALL {
        let mut skin = Skin::new(RATE, 1);
        assert_eq!((skin.swing(), skin.rattles()), (0.0, 0.0));
        let settings = Settings {
            ring: 0.2,
            ..Settings::usual(drum, drum.usual_hz())
        };
        let (mut swing, mut rattle) = (0.0f32, 0.0f32);
        for i in 0..4800 {
            let _ = skin.tick(&settings, (i == 0).then_some(1.0));
            swing = swing.max(skin.swing());
            rattle = rattle.max(skin.rattles());
        }
        assert!((0.15..1.3).contains(&swing), "{drum:?} swings {swing}");
        assert_eq!(rattle > 0.1, drum.has_snares(), "{drum:?} rattles {rattle}");
        let _ = play(&mut skin, &settings, None, 5 * RATE as usize);
        assert!(skin.swing() < 0.01 && skin.rattles() < 1e-3, "{drum:?}");
    }
}

/// One full stroke at the usual wires stays under full scale at any note, place,
/// and stick that a drum is made for, and the loudest, loosest wires at a note
/// far outside it stay under twice that.
#[test]
fn a_stroke_stays_in_range() {
    for drum in Instrument::ALL {
        let usual = drum.usual_hz();
        for hz in [10.0, usual / 2.0, usual, usual * 2.0, 4000.0] {
            let within = (usual / 2.0..=usual * 2.0).contains(&hz);
            for (place, hardness) in [(0.0, 1.0), (0.5, 0.5), (1.0, 0.0)] {
                let mut settings = Settings {
                    place,
                    hardness,
                    ..Settings::usual(drum, hz)
                };
                if !within {
                    (settings.snares, settings.tension) = (1.0, 0.0);
                }
                let high = top(&play(&mut Skin::new(RATE, 1), &settings, Some(1.0), 4800));
                let most = if within { 1.0 } else { 2.0 };
                assert!(high < most, "{drum:?} at {hz} Hz reaches {high}");
            }
        }
    }
}

/// A reset drum is a new one.
#[test]
fn reset_is_new() {
    let mut skin = Skin::new(RATE, 1);
    let snare = Settings::usual(Instrument::SnareDrum, 185.0);
    let _ = play(&mut skin, &snare, Some(1.0), 1000);
    skin.reset(5);
    assert_eq!(skin, Skin::new(RATE, 5));
}

/// When a drum has died away, nothing is left that a processor is slow with.
#[test]
fn silence_is_exact() {
    for drum in Instrument::ALL {
        let settings = Settings::usual(drum, 110.0);
        let mut skin = Skin::new(RATE, 1);
        let _ = play(&mut skin, &settings, Some(1.0), 4_800);
        for second in 0..60 {
            let _ = play(&mut skin, &settings, None, 48_000);
            let slow = subnormals(&skin);
            assert!(slow.is_empty(), "{drum:?} after {second} s: {slow:?}");
        }
    }
}

/// The ring time that [`Settings::rings`] tells is the one that is heard, with a hand
/// on it and without.
#[test]
fn the_ring_time_is_the_one_heard() {
    for (ring, damp) in [(1.0, 0.0), (2.0, 0.0), (1.0, 0.5), (1.0, 1.0)] {
        let settings = Settings {
            ring,
            damp,
            drop: 0.0,
            ..Settings::usual(Instrument::Timpani, 100.0)
        };
        let told = settings.rings();
        let quarter = (0.25 * told * RATE) as usize;
        let sound = play(&mut Skin::new(RATE, 1), &settings, Some(1.0), 4 * quarter);
        let fall = level_at(RATE, &sound[quarter..2 * quarter], 100.0)
            - level_at(RATE, &sound[2 * quarter..3 * quarter], 100.0);
        assert!(
            (fall - 15.0).abs() < 1.5,
            "{ring} {damp}: {fall} dB in a quarter of {told} s"
        );
    }
}
