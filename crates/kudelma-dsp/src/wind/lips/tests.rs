//! Check the lip flow apart from the choice of bore and bell.

use super::*;

/// In pressure units where the flow at full opening is one,
/// Fletcher's equation 7.2 gives u² = x² (1 - u).
#[test]
fn the_lip_flow_solves_the_pressure_equation() {
    assert_eq!(deficit(0.0), 1.0);
    let mut previous = 1.0;
    for opening in [0.001, 0.1, 0.5, 1.0, 3.0, 50.0, 4000.0] {
        let missing = deficit(opening);
        let flow = 1.0 - missing;
        assert!(missing > 0.0 && missing < previous);
        assert!((flow * flow - opening * opening * missing).abs() < 1e-6);
        previous = missing;
    }
}

/// A slur leaves the previous resonance gradually. A wider gap
/// between partials on low notes gives a bigger jump in pitch.
#[test]
fn slurring_changes_the_partial_without_a_step() {
    for number in [2.0, 4.0, 6.0, 12.0] {
        let mut lips = Lips::new(48000.0, 900.0);
        let mut before = 1.0;
        for side in [1.0, -1.0, 0.0] {
            for _ in 0..2400 {
                let ratio = lips.slur(side, number, false);
                assert!((ratio - before).abs() < 0.007);
                before = ratio;
            }
            assert!((before - (1.0 + side / number)).abs() < 1e-5);
        }
    }
}

/// Without enough pressure to beat the loss, a still lip cannot start.
#[test]
fn pressure_starts_the_lip_and_relaxing_lets_it_stop() {
    let mut lips = Lips::new(48000.0, 900.0);
    for _ in 0..4800 {
        assert_eq!(lips.buzz(220.0, 0.25, 500.0, 0.0), 0.0);
    }
    let mut measure = |pressure| {
        (0..4800)
            .map(|_| lips.buzz(220.0, pressure, 500.0, 0.0))
            .fold(0.0, f32::max)
    };
    assert!(measure(0.55) > 0.4);
    for _ in 0..7 {
        measure(0.0);
    }
    assert!(measure(0.0) < 1e-5);
}

/// Moving back a little after a slur leaves the lip on the new
/// partial. Going further back or starting again frees it.
#[test]
fn a_wavering_lip_crosses_once_in_either_direction() {
    for rate in [44_100.0, 48_000.0, 96_000.0] {
        for side in [-1.0, 1.0] {
            let mut lips = Lips::new(rate, 900.0);
            let mut move_to = |amount: f32, strike| {
                lips.slur(side * amount, 4.0, strike);
                let mut ratio = 1.0;
                for _ in 0..(rate * 0.06) as usize {
                    ratio = lips.slur(side * amount, 4.0, false);
                }
                (ratio - 1.0) * side * 4.0
            };
            assert!(move_to(0.72, true) < 0.2);
            for amount in [0.74, 0.7, 0.73, 0.71, 0.69] {
                assert!((move_to(amount, false) - 1.0).abs() < 0.001);
            }
            assert!(move_to(0.68, false) < 0.2);
            assert!(move_to(0.7, false) < 0.2);
            assert!(move_to(0.73, false) > 0.99);
            assert!(move_to(0.7, true) < 0.2);
            assert!(move_to(0.73, false) > 0.99);
            assert!(move_to(-0.7, false) > -0.2);
        }
    }
}

/// The first echo travels one round trip. A fractional extension
/// splits the impulse between two samples before the loss filter.
#[test]
fn extending_the_tube_delays_the_return() {
    let rate = 48_000.0;
    let cutoff = 2400.0;
    let retained = (-std::f32::consts::TAU * cutoff / rate).exp();
    for length in [1.0_f32, 1.25, 1.50125] {
        let mut bore = Return::new(rate, 120.0, cutoff);
        let at = 400.0 * length;
        let first = at as usize;
        let late = at.fract();
        let response = (0..first + 2)
            .map(|i| bore.ring(if i == 0 { 1.0 } else { 0.0 }, length, 0.2))
            .collect::<Vec<_>>();
        assert_eq!(response[0], 1.0);
        assert!(response[1..first].iter().all(|&x| x == 0.0));
        let out = 0.2 * (1.0 - retained);
        assert!((response[first] - out * (1.0 - late)).abs() < 1e-6);
        assert!((response[first + 1] - out * (late + retained * (1.0 - late))).abs() < 1e-6);
    }
}

/// A valve must leave a stop before it can hit it again. A piston
/// that stays on the seat makes one small thud and then falls quiet.
#[test]
fn a_valve_contacts_both_stops_once() {
    let mut stops = Stops::new(48_000.0, 0.01);
    assert_eq!(stops.contact([0.0, 0.0]), 0.0);
    assert_eq!(stops.contact([0.0, 75.0]), 0.0);
    assert_eq!(stops.contact([0.0, 100.0]), 1.0);
    for _ in 0..14 {
        stops.contact([0.0, 98.0]);
    }
    let down = stops.contact([0.0, 100.0]);
    assert!((down - (-1.0_f32).exp()).abs() < 1e-5);
    assert_eq!(stops.contact([0.0, 0.0]), 1.0);
    assert!(stops.contact([10.0, 0.0]) < 1.0);
    assert_eq!(stops.contact([0.0, 0.0]), 1.0);
}

/// A linear pressure pulse p has (p²)' = 2 p p'. The five-point
/// difference reads the middle of the window, two samples back.
#[test]
fn the_outgoing_wave_steepens_in_seconds() {
    let delay = 42.5e-6;
    let slope = 480.0;
    for rate in [44_100.0, 48_000.0, 96_000.0] {
        for pressure in [0.0, 0.6, 1.0] {
            let mut wave = Wavefront::new(rate, delay);
            for i in 0..32 {
                let at = |step: i32| 0.2 + slope * step as f32 / rate;
                let output = wave.tick(at(i), pressure);
                if i >= 4 {
                    let centre = at(i - 2);
                    let expected = centre - delay * pressure * 2.0 * centre * slope;
                    assert!((output - expected).abs() < 1e-6);
                }
            }
        }
    }
}
