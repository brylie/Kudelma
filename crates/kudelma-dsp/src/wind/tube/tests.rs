//! Pulse responses of the tube on its own.

use super::*;

/// Each reflection spreads a pulse about the same instant, also across the
/// ring boundary. The sum is one, so only the separate loss removes energy
/// from a constant signal.
#[test]
fn a_reflection_has_no_extra_delay() {
    for read in [Wave::reflected, Wave::narrow] {
        let mut wave = Wave::new();
        for _ in 0..2 * PERIOD - 3 {
            wave.push(0.0);
        }
        wave.push(1.0);
        let response: Vec<_> = (0..PERIOD - 1)
            .map(|_| {
                let y = read(&wave, PERIOD / 2);
                wave.push(0.0);
                y
            })
            .collect();
        assert_eq!(response.iter().sum::<f32>(), 1.0);
        assert!(response.iter().eq(response.iter().rev()));
        assert!(response[PERIOD / 2 - 1] > response[PERIOD / 2]);
    }
}

/// One acoustic cycle always evaluates the same number of steps. A host
/// sample can straddle several steps or none, even in a glide.
#[test]
fn the_tube_moves_with_pitch() {
    for rate in [44_100, 48_000, 96_000] {
        let mut tube = Tube::<PERIOD>::new(rate as f32);
        let mut steps = 0_usize;
        for hz in [69, 220, 1_047, 4_999] {
            let before = steps;
            for _ in 0..rate {
                let out = tube.tick(hz as f32, |_| {
                    steps += 1;
                    (0.0, 1.0)
                });
                assert!(out.is_finite());
            }
            assert!((steps - before).abs_diff(hz * PERIOD) <= 1);
            assert_eq!(tube.tick(0.0, |_| unreachable!()), 1.0);
        }
    }
}

/// A ramp exposes any step lost or repeated on changing grid.
/// Start with its past in the line. The outgoing value is the one
/// eight cells ago, advanced by eight. The ear stays two cells behind.
#[test]
fn the_clock_keeps_its_delay_across_a_change_of_grid() {
    let mut tube = Tube::<PERIOD>::new(48000.0);
    for age in 1..=tube.wave.samples.len() {
        let index = tube.wave.samples.len() - age;
        tube.wave.samples[index] = 1.0 - age as f32;
    }
    for age in 1..tube.sound.len() {
        let index = tube.sound.len() - age;
        tube.sound[index] = -(age as f32);
    }
    let mut position = 0.0;
    for frame in 0..2000 {
        let hz = 100.0 + 1000_i32.abs_diff(frame) as f32;
        let heard = tube.sing(hz, |wave| {
            let next = wave.at(8) + 8.0;
            (next, next)
        });
        position += Phasor::step_for(hz, 48000.0) * PERIOD as f64;
        assert!((f64::from(heard) - (position - 2.0)).abs() < 0.001, "{frame}");
        assert!(tube.ahead <= 3);
    }
}

/// The high notes fit within a fixed number of mouth calculations
/// per second. Count actual calls, independent of CPU load.
#[test]
fn the_highest_keys_cost_less_than_one_mouth_step_per_sample() {
    let mut tube = Tube::<PERIOD>::new(48000.0);
    for hz in [466.16, 1046.5] {
        let mut steps = 0;
        for _ in 0..48000 {
            tube.sing(hz, |_| {
                steps += 1;
                (0.0, 0.0)
            });
        }
        let expected = if hz < 500.0 { 32.0 } else { 16.0 };
        assert!((steps as f32 - expected * hz).abs() < 2.0);
    }
}

/// Spread an impulse across the wrap of the history ring. One cell
/// every four audio samples makes the four weights directly audible.
#[test]
fn the_jet_can_spread_without_putting_a_tail_in_the_reflection() {
    for outer in [0.0, 0.125, 0.2] {
        let mut tube = Tube::<32, 16>::new(48000.0);
        let mut cell = 0;
        for frame in 1..=4 * 42 {
            let heard = tube.sing_spread(375.0, outer, |wave| {
                cell += 1;
                let impulse = if cell == 31 { 1.0 } else { 0.0 };
                assert_eq!(wave.at(1), if cell == 32 { 1.0 } else { 0.0 });
                (impulse, impulse)
            });
            if frame % 4 == 0 {
                let expected = match cell {
                    33 | 36 => outer,
                    34 | 35 => 0.5 - outer,
                    _ => 0.0,
                };
                assert_eq!(heard, expected);
            }
        }
        assert_eq!(cell, 42);
    }
}
