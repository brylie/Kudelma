//! What one bowed string must do. The lab measures its pitch, its loudness, and
//! its sound.

use super::*;
use crate::testing::subnormals;

const RATE: f32 = 48_000.0;

/// A note at `hz` that is held, and does not start in this sample.
fn held(hz: f32) -> Play {
    Play {
        hz,
        gate: true,
        ..Play::default()
    }
}

/// Plays `samples` samples of a note at `hz` that starts now.
fn played(bowed: &mut Bowed, settings: &Settings, hz: f32, samples: usize) -> Vec<f32> {
    (0..samples)
        .map(|i| {
            let strike = (i == 0).then_some(1.0);
            bowed.tick(settings, Play { strike, ..held(hz) })
        })
        .collect()
}

/// `samples` more samples of `play`.
fn more(bowed: &mut Bowed, settings: &Settings, play: Play, samples: usize) -> Vec<f32> {
    (0..samples).map(|_| bowed.tick(settings, play)).collect()
}

/// The size of a sound.
fn size(sound: &[f32]) -> f32 {
    (sound.iter().map(|x| x * x).sum::<f32>() / sound.len() as f32).sqrt()
}

/// The largest step between two samples.
fn step(sound: &[f32]) -> f32 {
    sound.windows(2).map(|two| (two[1] - two[0]).abs()).fold(0.0, f32::max)
}

/// The usual viola.
const VIOLA_PLAYED: Settings = Settings::usual(Instrument::Viola);

/// A string that nobody plays is silent, and so is one under a still bow.
#[test]
fn a_still_bow_is_silent() {
    let mut bowed = Bowed::new(RATE, 1);
    let rest = more(&mut bowed, &VIOLA_PLAYED, Play::default(), 4_800);
    assert!(rest.iter().all(|&x| x == 0.0));
    let still = Settings {
        speed: 0.0,
        ..VIOLA_PLAYED
    };
    assert!(size(&played(&mut bowed, &still, 220.0, 24_000)) < 1e-4);
}

/// Every instrument sounds with every technique at three sample rates, and a
/// note that is let go dies away.
#[test]
fn everything_sounds_and_ends() {
    for rate in [44_100.0, RATE, 96_000.0] {
        for instrument in Instrument::ALL {
            for technique in Technique::ALL {
                let settings = Settings {
                    technique,
                    ..Settings::usual(instrument)
                };
                let mut bowed = Bowed::new(rate, 1);
                let second = rate as usize;
                let sound = played(&mut bowed, &settings, 330.0, second / 2);
                let loudest = sound.iter().fold(0.0f32, |most, x| most.max(x.abs()));
                assert!(
                    (0.03..0.9).contains(&loudest),
                    "{instrument:?} {technique:?}: {loudest}"
                );
                let _ = more(&mut bowed, &settings, Play::default(), 4 * second);
                let after = more(&mut bowed, &settings, Play::default(), second / 10);
                assert!(size(&after) < 1e-3, "{instrument:?} {technique:?} rings on");
            }
        }
    }
}

/// The bow turns when it goes the other way, and only then: at its end, with a
/// new stroke, and with the arm. A joined note and an endless bow go on.
#[test]
fn the_bow_tells_its_turns() {
    let turns = |settings: &Settings, strikes: &[usize], samples: usize| {
        let mut bowed = Bowed::new(RATE, 1);
        (0..samples)
            .filter(|i| {
                let strike = strikes.contains(i).then_some(1.0);
                let _ = bowed.tick(settings, Play { strike, ..held(220.0) });
                bowed.turned()
            })
            .count()
    };
    let second = RATE as usize;
    let fast = Settings {
        speed: 0.4,
        ..VIOLA_PLAYED
    };
    // 0.65 m at 0.4 m/s takes a little over 1.6 s.
    assert_eq!(turns(&fast, &[0], 4 * second), 2);
    let endless = Settings { turns: false, ..fast };
    assert_eq!(turns(&endless, &[0], 4 * second), 0);
    assert_eq!(turns(&fast, &[0, second], second + second / 2), 1);
    let joined = Settings {
        technique: Technique::Joined,
        ..fast
    };
    assert_eq!(turns(&joined, &[0, second], second + second / 2), 0);
    let mut bowed = Bowed::new(RATE, 1);
    let swung = (0..2 * second)
        .filter(|&i| {
            let arm = 0.5 * (TAU * 2.0 * i as f32 / RATE).sin();
            let _ = bowed.tick(&fast, Play { arm, ..Play::default() });
            bowed.turned()
        })
        .count();
    assert_eq!(swung, 8, "twice in each of four swings");
}

/// Every new note turns the bow, after a rest of any length too. The first one
/// does not, nor does a joined one or a pluck.
#[test]
fn a_new_note_turns_the_bow_after_a_rest() {
    let second = RATE as usize;
    let ways = |technique: Technique, rest: usize| {
        let settings = Settings {
            technique,
            ..VIOLA_PLAYED
        };
        let mut bowed = Bowed::new(RATE, 1);
        [0; 4].map(|_| {
            let _ = played(&mut bowed, &settings, 220.0, second / 2);
            let way = bowed.state.arm.way;
            let _ = more(&mut bowed, &settings, Play::default(), rest);
            way
        })
    };
    for rest in [0, 480, 2 * second] {
        assert_eq!(ways(Technique::Long, rest), [1.0, -1.0, 1.0, -1.0], "{rest}");
        assert_eq!(ways(Technique::Joined, rest), [1.0; 4], "{rest}");
        assert_eq!(ways(Technique::Plucked, rest), [1.0; 4], "{rest}");
    }
}

/// A trembling bow is as fast after two minutes as at the start.
#[test]
fn a_trembling_bow_keeps_its_time() {
    let settings = Settings {
        technique: Technique::Trembling,
        ..VIOLA_PLAYED
    };
    let second = RATE as usize;
    let mut bowed = Bowed::new(RATE, 1);
    let _ = played(&mut bowed, &settings, 220.0, 1);
    let mut turns = |after: usize| {
        let _ = more(&mut bowed, &settings, held(220.0), after * second);
        (0..4 * second)
            .filter(|_| {
                let _ = bowed.tick(&settings, held(220.0));
                bowed.turned()
            })
            .count()
    };
    // Two turns at 6.5 times in a second, for four seconds.
    for after in [0, 64, 60] {
        let found = turns(after);
        assert!((51..=53).contains(&found), "{after} s later: {found}");
    }
}

/// An arm that moves with no note held is as loud after a short stroke as after
/// a long one.
#[test]
fn an_arm_bows_with_its_whole_weight_after_any_stroke() {
    let after = |technique: Technique| {
        let settings = Settings {
            technique,
            ..VIOLA_PLAYED
        };
        let mut bowed = Bowed::new(RATE, 1);
        let _ = played(&mut bowed, &settings, 220.0, 24_000);
        let _ = more(
            &mut bowed,
            &settings,
            Play {
                hz: 220.0,
                ..Play::default()
            },
            48_000,
        );
        let sound: Vec<f32> = (0..96_000)
            .map(|i| {
                let arm = 0.5 * (TAU * i as f32 / RATE).sin();
                let play = Play {
                    hz: 220.0,
                    arm,
                    ..Play::default()
                };
                bowed.tick(&settings, play)
            })
            .collect();
        size(&sound[48_000..])
    };
    let long = after(Technique::Long);
    assert!(long > 0.02, "{long}");
    for short in [Technique::Hammered, Technique::Bounced] {
        let ratio = after(short) / long;
        assert!((0.9..1.1).contains(&ratio), "{short:?}: {ratio}");
    }
}

/// A short stroke that ends while the arm moves hands the string to it with no
/// step larger than the sound's own.
#[test]
fn a_stroke_hands_over_to_the_arm() {
    for technique in [Technique::Hammered, Technique::Bounced] {
        let settings = Settings {
            technique,
            ..VIOLA_PLAYED
        };
        let mut bowed = Bowed::new(RATE, 1);
        let sound: Vec<f32> = (0..96_000)
            .map(|i| {
                let arm = 0.5 * (TAU * i as f32 / RATE).sin();
                let strike = (i == 12_000).then_some(1.0);
                let play = Play {
                    hz: 220.0,
                    gate: i == 12_000,
                    strike,
                    arm,
                };
                bowed.tick(&settings, play)
            })
            .collect();
        let own = step(&sound[48_000..]);
        let found = step(&sound[12_000..24_000]);
        assert!(found < 2.0 * own, "{technique:?}: {found} against {own}");
    }
}

/// When a note has died away, nothing is left that a processor is slow with.
#[test]
fn silence_is_exact() {
    for technique in Technique::ALL {
        let settings = Settings {
            technique,
            mute: 0.5,
            ..VIOLA_PLAYED
        };
        let mut bowed = Bowed::new(RATE, 1);
        let _ = played(&mut bowed, &settings, 880.0, 4_800);
        // The arm moves, and then rests.
        let _ = more(
            &mut bowed,
            &settings,
            Play {
                hz: 880.0,
                arm: 0.1,
                ..Play::default()
            },
            4_800,
        );
        for second in 0..30 {
            let rest = Play {
                hz: 880.0,
                arm: 0.1,
                ..Play::default()
            };
            let _ = more(&mut bowed, &settings, rest, 48_000);
            let slow = subnormals(&bowed);
            assert!(slow.is_empty(), "{technique:?} after {second} s: {slow:?}");
        }
    }
}

/// A pluck is as loud as it is pulled.
#[test]
fn a_pluck_is_as_loud_as_its_pull() {
    let settings = Settings {
        technique: Technique::Plucked,
        ..VIOLA_PLAYED
    };
    let loud = |pull: f32| {
        let mut bowed = Bowed::new(RATE, 1);
        let strike = Some(pull);
        let first = bowed.tick(&settings, Play { strike, ..held(220.0) });
        let mut sound = vec![first];
        sound.extend(more(&mut bowed, &settings, held(220.0), 24_000));
        size(&sound)
    };
    let ratio = loud(0.5) / loud(1.0);
    assert!((ratio - 0.5).abs() < 0.02, "{ratio}");
    assert!(loud(0.0) < 1e-4);
}

/// A new instrument plays at once, with no step larger than the sound's own.
#[test]
fn a_new_instrument_makes_no_click() {
    for (from, to) in [
        (Instrument::Viola, Instrument::Cello),
        (Instrument::DoubleBass, Instrument::Erhu),
    ] {
        let [from, to] = [from, to].map(Settings::usual);
        let mut bowed = Bowed::new(RATE, 1);
        let before = played(&mut bowed, &from, 220.0, 48_000);
        let after = more(&mut bowed, &to, held(220.0), 48_000);
        let own = step(&before[24_000..]).max(step(&after[24_000..]));
        let at = [&before[47_999..], &after[..2_400]].concat();
        assert!(step(&at) < 1.5 * own, "{} against {own}", step(&at));
        assert!(size(&after[24_000..]) > 0.02);
    }
}

/// Reset is the same as new, with the seed it is given.
#[test]
fn reset_is_new() {
    let mut bowed = Bowed::new(RATE, 1);
    let erhu = Settings::usual(Instrument::Erhu);
    let _ = played(&mut bowed, &erhu, 440.0, 4_800);
    bowed.reset(7);
    assert_eq!(bowed, Bowed::new(RATE, 7));
}

/// A copy goes on as the first one does, and one for another rate is refused.
#[test]
fn a_copy_goes_on() {
    let mut first = Bowed::new(RATE, 1);
    let _ = played(&mut first, &VIOLA_PLAYED, 220.0, 9_600);
    let mut second = Bowed::new(RATE, 5);
    assert!(second.copy_from(&first));
    let same = |bowed: &mut Bowed| more(bowed, &VIOLA_PLAYED, held(220.0), 9_600);
    assert_eq!(same(&mut first), same(&mut second));
    let mut other = Bowed::new(44_100.0, 1);
    assert!(!other.copy_from(&first));
    assert_eq!(other, Bowed::new(44_100.0, 1));
}

/// Another seed is another noise of the hair.
#[test]
fn the_seed_picks_the_noise() {
    let rough = Settings {
        hair: 1.0,
        ..VIOLA_PLAYED
    };
    let sound = |seed: u32| played(&mut Bowed::new(RATE, seed), &rough, 220.0, 24_000);
    assert_eq!(sound(1), sound(1));
    assert_ne!(sound(1), sound(2));
}

/// A note far outside any instrument's range stays finite and quiet enough.
#[test]
fn any_note_is_safe() {
    for rate in [44_100.0, RATE, 192_000.0] {
        for hz in [0.0, 8.0, 30.0, 3_000.0, 4_500.0, 20_000.0] {
            for weight in [0.08, 1.5] {
                for place in [0.04, 0.25] {
                    let settings = Settings {
                        speed: 0.6,
                        weight,
                        place,
                        ..Settings::usual(Instrument::Violin)
                    };
                    let mut bowed = Bowed::new(rate, 1);
                    let sound = played(&mut bowed, &settings, hz, 24_000);
                    assert!(
                        sound.iter().all(|x| x.abs() < 1.0),
                        "{hz} Hz at {rate}, {weight} at {place}"
                    );
                }
            }
        }
    }
}

/// How long a bow and a string last is told from their own numbers.
#[test]
fn the_times_are_told() {
    assert!((Instrument::Viola.bow_for(0.2) - 3.25).abs() < 1e-5);
    assert!((Instrument::Viola.bow_for(-0.2) - 3.25).abs() < 1e-5);
    assert!(Instrument::Viola.bow_for(0.0).is_infinite());
    assert!((Instrument::DoubleBass.rings_for() - 4.0).abs() < 1e-6);
}

/// A bowed note that starts while a finger is still on the string takes the
/// finger away.
#[test]
fn a_bowed_note_lifts_the_finger() {
    let after = |technique: Technique| {
        let mut bowed = Bowed::new(RATE, 1);
        for (technique, samples) in [(Technique::Plucked, 96), (technique, 1)] {
            let settings = Settings {
                technique,
                ..VIOLA_PLAYED
            };
            let _ = played(&mut bowed, &settings, 220.0, samples);
        }
        (bowed.state.touching, bowed.state.slipping)
    };
    assert_eq!(after(Technique::Long), (0.0, 0.0));
    let (touching, slipping) = after(Technique::Plucked);
    assert!(touching > 0.9 * TOUCHES && slipping == 1.0);
}

/// A strike while the string moves to a new length does not stop it on the
/// way.
#[test]
fn a_strike_lets_the_string_arrive() {
    let mut bowed = Bowed::new(RATE, 1);
    let mut look = |place: f32, samples: u32| {
        let Bowed { state, lines } = &mut bowed;
        state.look(220.0, 0.2, 0.5, place, [true, true]);
        for _ in 0..samples {
            state.nut.read(&lines[0]);
            state.bridge.read(&lines[1]);
        }
        [state.nut.delay, state.bridge.delay]
    };
    // While the bow moves, the loss is made anew at every eighth look. If the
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
