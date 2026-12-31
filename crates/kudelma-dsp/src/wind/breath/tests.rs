//! Test the player without a reed, jet or lip.

use super::*;

/// A key that stays down after its first sample.
fn held(velocity: f32) -> Play {
    Play {
        hz: 220.0,
        gate: true,
        strike: false,
        velocity,
        ..Play::default()
    }
}

/// Air speed sets the length of a phrase. Taking the next breath gives one
/// pulse, a real gap, then a fresh attack on the same held key.
#[test]
fn the_player_can_run_out_of_breath() {
    let length = |pressure, opening, velocity| {
        let mut air = Breath::new(8_000.0);
        let play = held(velocity);
        let tick = |air: &mut Breath| {
            air.tick(&play, pressure, opening);
        };
        let frames = (1..120_000)
            .find(|_| {
                tick(&mut air);
                air.turn
            })
            .expect("one turn");
        assert!(air.used.phase() < 0.001);
        for _ in 0..1_400 {
            tick(&mut air);
            assert!(!air.turn);
        }
        assert!(air.pressure < 1e-5);
        for _ in 0..400 {
            tick(&mut air);
        }
        assert!(air.pressure > 0.7 * pressure);
        frames
    };
    let full = length(1.0, 1.0, 1.0);
    assert!((47_000..49_000).contains(&full));
    assert!(length(1.0, 1.0, 0.25) > full);
    assert!(length(0.25, 1.0, 1.0) > full * 19 / 10);
    assert!(length(1.0, 0.6, 1.0) > full * 3 / 2);
}

/// A short rest leaves a phrase in progress. A longer one refills the lungs.
#[test]
fn a_rest_can_take_the_place_of_a_turn() {
    let mut air = Breath::new(8_000.0);
    let mut play = held(1.0);
    for _ in 0..8_000 {
        air.tick(&play, 1.0, 1.0);
    }
    let spent = air.used.phase();
    assert!(spent > 0.15);
    play.gate = false;
    for _ in 0..800 {
        air.tick(&play, 1.0, 1.0);
    }
    assert_eq!(air.used.phase(), spent);
    for _ in 0..800 {
        air.tick(&play, 1.0, 1.0);
    }
    assert_eq!(air.used.phase(), 0.0);
}

/// An endless breath ignores the end. In Follow, crossing into the last
/// tenth triggers one rest. The phase alone cannot start a second voice.
#[test]
fn a_patch_can_lead_the_player_or_hold_a_drone() {
    let mut air = Breath::new(8_000.0);
    let mut play = held(1.0);
    for _ in 0..56_000 {
        air.tick(
            &Play {
                supply: Supply::Endless,
                ..play
            },
            1.0,
            1.0,
        );
        assert!(!air.turn);
    }
    assert!(air.pressure > 0.98);
    assert_eq!(air.used.phase(), 0.0);
    air.tick(
        &Play {
            supply: Supply::Follow(0.89),
            ..play
        },
        1.0,
        1.0,
    );
    assert!(!air.turn);
    assert_eq!(air.used(), 0.89);
    air.tick(
        &Play {
            supply: Supply::Follow(0.9),
            ..play
        },
        1.0,
        1.0,
    );
    assert!(air.turn);
    for _ in 0..1_600 {
        air.tick(
            &Play {
                supply: Supply::Follow(1.0),
                ..play
            },
            1.0,
            1.0,
        );
        assert!(!air.turn);
    }
    assert!(air.pressure < 1e-5);
    play.gate = false;
    air.tick(
        &Play {
            supply: Supply::Follow(0.0),
            ..play
        },
        1.0,
        1.0,
    );
    assert!(air.pressure < 1e-5);
    play.gate = true;
    air.tick(
        &Play {
            supply: Supply::Follow(0.0),
            ..play
        },
        1.0,
        1.0,
    );
    assert!(air.pressure > 0.01);
}

/// A slur carries on. A new tongue stroke interrupts the flow, takes the
/// selected technique and keeps using the same breath.
#[test]
fn a_technique_belongs_to_a_note() {
    let mut air = Breath::new(8_000.0);
    let mut play = held(1.0);
    play.strike = true;
    play.technique = Technique::Accent;
    air.tick(&play, 0.5, 1.0);
    play.strike = false;
    play.technique = Technique::Staccato;
    for _ in 0..240 {
        air.tick(&play, 0.5, 1.0);
    }
    assert!(air.pressure > 0.55);
    play.hz = 330.0;
    for _ in 0..2_000 {
        air.tick(&play, 0.5, 1.0);
    }
    assert!(air.hz > 329.0 && air.pressure > 0.48);
    let used = air.used.phase();
    play.strike = true;
    air.tick(&play, 0.5, 1.0);
    play.strike = false;
    for _ in 0..64 {
        air.tick(&play, 0.5, 1.0);
    }
    assert!(air.pressure < 0.3);
    for _ in 0..400 {
        air.tick(&play, 0.5, 1.0);
    }
    assert!(air.pressure > 0.48);
    for _ in 0..2_500 {
        air.tick(&play, 0.5, 1.0);
    }
    assert!(air.pressure < 1e-5 && air.used.phase() > used);
}

/// Count the pressure pulses in a steady second after the attack.
/// Turn off breath drift so only the tongue moves the pressure.
#[test]
fn flutter_pulses_22_times_a_second() {
    for rate in [8_000, 44_100, 48_000, 96_000] {
        let mut air = Breath::new(rate as f32).with_motion(6.5, 0.0);
        let mut play = Play {
            technique: Technique::Flutter,
            supply: Supply::Endless,
            strike: true,
            ..held(1.0)
        };
        let mut pulses = 0;
        for i in 0..2 * rate {
            let before = air.pressure;
            air.tick(&play, 1.0, 1.0);
            play.strike = false;
            if i >= rate && before < 0.9 && air.pressure >= 0.9 {
                pulses += 1;
            }
        }
        assert_eq!(pulses, 22, "{rate} Hz");
    }
}

/// A fresh key starts at once, even part way through an automatic rest.
/// The leading phase, on the other hand, keeps a whole section together.
#[test]
fn a_new_attack_can_cut_short_only_the_automatic_inhale() {
    let mut air = Breath::new(8_000.0);
    let mut play = held(1.0);
    air.used.set(0.99999);
    air.pressure = 1.0;
    air.tick(&play, 1.0, 1.0);
    assert!(air.turn);
    for _ in 0..800 {
        air.tick(&play, 1.0, 1.0);
    }
    assert!(air.pressure < 0.001);
    play.strike = true;
    air.tick(&play, 1.0, 1.0);
    assert!(!air.turn && air.pressure > 0.01 && air.used.phase() < 0.001);
    air.tick(
        &Play {
            supply: Supply::Follow(0.95),
            ..play
        },
        1.0,
        1.0,
    );
    assert!(air.turn && !air.blowing);
}

/// Very slow controls and a controller that sends seven-bit steps
/// have long flat stretches. Neither breaks a held note into pieces.
#[test]
fn the_external_phase_can_pause_and_advance_in_steps() {
    const RATE: usize = 8000;
    for block in [1, 77, 512] {
        let mut air = Breath::new(RATE as f32);
        let play = held(1.0);
        let mut turns = 0;
        let length = RATE * 50;
        for i in 0..length {
            let value = (i / block * block * 127 / length) as f32 * (100.0 / 127.0);
            air.tick(
                &Play {
                    supply: Supply::Follow(f64::from(value) / 100.0),
                    ..play
                },
                1.0,
                1.0,
            );
            turns += usize::from(air.turn);
            if i > RATE && i < length * 9 / 10 {
                assert!(air.pressure > 0.95);
            }
        }
        assert_eq!(turns, 1);
        assert!(air.pressure < 1e-5);
    }
}

/// A hard and a gentle note can both speak. Partly closing the air
/// passage on the gentle one saves more than a quarter of the supply.
#[test]
fn playing_gently_saves_air() {
    let spent = |velocity| {
        let mut air = Breath::new(8000.0);
        let play = held(velocity);
        for _ in 0..24000 {
            air.tick(&play, 0.5, 1.0);
        }
        assert!(air.pressure > 0.39);
        air.used.phase()
    };
    assert!(spent(0.25) < 0.75 * spent(1.0));
}

/// Two movements travel at different speeds. Both reach the target
/// together and take a new value only at the next update.
#[test]
fn the_slow_gesture_reaches_each_target_on_time() {
    let mut ramp = Ramp::new([0.0, 1.0]);
    let mut updates = 0;
    for frame in 1..=64 {
        let [a, b] = ramp.tick(|| {
            updates += 1;
            if updates == 1 { [1.0, -1.0] } else { [0.0, 1.0] }
        });
        let distance = frame.min(64 - frame) as f32 / 32.0;
        assert_eq!(a, distance);
        assert_eq!(b, 1.0 - 2.0 * distance);
    }
    assert_eq!(updates, 2);
    assert_eq!(gesture_rate(48_000.0), 1500.0);
}

/// Two players see the same sequence of gestures at any sample rate.
/// A smaller movement changes the depth without changing the timing.
#[test]
fn the_pressure_changes_at_the_players_own_pace() {
    let curve = |rate: usize, depth| {
        let mut air = Breath::new(rate as f32).with_motion(2.0, depth);
        let play = held(0.7);
        let mut points = [0.0; 20];
        for point in &mut points {
            for _ in 0..rate / 10 {
                air.tick(&play, 0.6, 1.0);
            }
            *point = air.aim(&play);
        }
        points
    };
    let full = curve(48_000, 1.0);
    assert_eq!(full[0], 0.0);
    // The first glide starts at 150 ms. In the 500 ms it takes
    // to reach the next target, two steps cover twice the distance.
    assert!(full[2].abs() > 0.001);
    assert!((full[5] - 3.0 * full[2]).abs() < 0.001);
    for rate in [44_100, 48_000, 96_000] {
        for (small, big) in curve(rate, 0.5).into_iter().zip(full) {
            assert!((small - big * 0.5).abs() < 0.0001);
        }
    }
}

/// A player eases off as the breath runs out. Refilling the lungs
/// during a rest cannot make a fading note louder.
#[test]
fn the_last_note_keeps_its_level_during_an_inhale() {
    let mut air = Breath::with_release(8_000.0, 0.195);
    let mut play = held(1.0);
    for _ in 0..8_000 {
        air.tick(&play, 1.0, 1.0);
    }
    let level = air.support(0.4);
    assert!((0.7..0.9).contains(&level));
    play.gate = false;
    for _ in 0..1_600 {
        air.tick(&play, 1.0, 1.0);
        assert_eq!(air.support(0.4), level);
    }
    assert!(air.pressure > 0.1);
    play.gate = true;
    air.tick(&play, 1.0, 1.0);
    assert!(air.support(0.4) > 0.99);
    for supply in [Supply::Endless, Supply::Follow(0.8)] {
        air.tick(&Play { supply, ..play }, 1.0, 1.0);
        assert_eq!(air.support(0.4), 1.0);
    }
}

/// A leader starts its own inhale even if the player was close to a turn.
/// Removing the cable restores the air the player had left when it arrived.
#[test]
fn the_external_phase_does_not_spend_the_players_supply() {
    let mut air = Breath::new(48_000.0);
    let mut play = held(1.0);
    air.tick(&play, 0.5, 1.0);
    air.used.set(0.94);
    for (phase, turn) in [(0.9_f32, true), (1.0, false), (0.25, false), (0.90, true)] {
        play.supply = Supply::Follow(f64::from(phase));
        air.tick(&play, 0.5, 1.0);
        assert_eq!(air.turn, turn);
        assert_eq!(air.inhaling(), phase >= 0.9);
        assert_eq!(air.used(), phase.min(crate::phase::LAST));
        assert_eq!(air.remaining(), None);
    }
    play.supply = Supply::Turns;
    air.tick(&play, 0.5, 1.0);
    assert!(!air.inhaling());
    assert!((0.94..0.94001).contains(&air.used()));
    assert!(air.remaining().unwrap().is_finite());
    play.supply = Supply::Endless;
    air.tick(&play, 0.5, 1.0);
    assert_eq!(air.remaining(), None);
}
