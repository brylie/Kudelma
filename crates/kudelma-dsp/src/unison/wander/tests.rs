//! The wander against its rules: its speed, soft turns, and a reach it keeps.

use super::*;

/// A tick of the unison at 48 kHz, in seconds.
const STEP: f64 = 32.0 / 48_000.0;

/// The mean of `values`.
fn mean(values: impl Iterator<Item = f64>) -> f64 {
    let (sum, count) = values.fold((0.0, 0.0), |(sum, count), value| (sum + value, count + 1.0));
    sum / count
}

/// The places of `seconds` of a wander.
fn places(wander: &mut Wander, reach: f64, speed: f64, seconds: f64) -> Vec<f64> {
    (0..(seconds / STEP) as usize)
        .map(|_| wander.tick(reach, speed, STEP))
        .collect()
}

/// The speed from each place to the next.
fn speeds(places: &[f64]) -> Vec<f64> {
    places.windows(2).map(|pair| (pair[1] - pair[0]) / STEP).collect()
}

/// Each trip has a speed of its own, from the slowest to the fastest that
/// [`UNEVEN`] allows, and the average is about the speed that is asked for,
/// however far it may go.
#[test]
fn each_trip_has_its_own_speed_around_the_one_asked_for() {
    assert!((UNEVEN.log2() - UNEVEN_OCTAVES).abs() < 1e-15);
    for reach in [6.0, 20.0] {
        let (mut trips, mut all) = (Vec::new(), Vec::new());
        for seed in 1..=8 {
            let speeds = speeds(&places(&mut Wander::new(seed), reach, 5.0, 200.0));
            // A speed that is held is a trip's own.
            let held = speeds
                .windows(20)
                .filter(|run| run.iter().all(|speed| (speed - run[0]).abs() < 1e-9));
            trips.extend(held.map(|run| run[0].abs()));
            all.extend(speeds.iter().map(|speed| speed.abs()));
        }
        let slowest = trips.iter().copied().fold(f64::MAX, f64::min);
        let fastest = all.iter().copied().fold(0.0, f64::max);
        assert!((5.0 / UNEVEN - 1e-6..4.0).contains(&slowest), "{slowest}");
        assert!((6.3..5.0 * UNEVEN + 1e-6).contains(&fastest), "{fastest}");
        let at_full = trips.len() as f64 / all.len() as f64;
        assert!(at_full > 0.5, "reach {reach}: {at_full} of the time");
        let average = mean(all.into_iter());
        assert!((3.7..=5.0).contains(&average), "reach {reach}: {average}");
    }
}

/// It never leaves its reach, and it uses all of it.
#[test]
fn it_keeps_to_its_reach_and_uses_it() {
    for (reach, most) in [(0.2, 50.0), (6.0, 0.5), (6.0, 5.0), (20.0, 5.0), (20.0, 50.0)] {
        let places = places(&mut Wander::new(3), reach, most, 4_000.0 / most);
        let furthest = places.iter().fold(0.0, |far: f64, place| far.max(place.abs()));
        // A tenth of a cent is not heard: one step at the greatest force.
        assert!(furthest <= reach + 0.1, "{furthest} of {reach} at {most}");
        assert!(furthest > 0.9 * reach, "{furthest} of {reach} at {most}");
    }
}

/// Whatever changes, the speed never jumps, so the pitch has no corner. After
/// a change it is back within the new reach in the time the way takes.
#[test]
fn a_change_makes_no_corner() {
    let mut wander = Wander::new(7);
    let (mut last, mut before): (Option<f64>, Option<f64>) = (None, None);
    for n in 0..60_000 {
        // Three seconds of each: wide and fast, narrow, slow, and still.
        let (reach, most) = [(20.0, 50.0), (2.0, 50.0), (20.0, 5.0), (2.0, 5.0), (0.0, 5.0)][n / 4_500 % 5];
        if n % 15_000 == 7_000 {
            wander.reseed(n as u32);
        }
        let place = wander.tick(reach, most, STEP);
        if let Some(from) = last.replace(place) {
            let speed = (place - from) / STEP;
            if let Some(before) = before.replace(speed) {
                let change = (speed - before).abs();
                assert!(change <= force(2.0, 50.0) * STEP * 1.001, "frame {n}: {change}");
            }
        }
        // From 20 to 2 at 5 a second takes 3.6 s; from 2 to 0 less than one.
        if reach == 0.0 && n % 4_500 > 4_000 {
            assert!(place.abs() < 3.0, "frame {n}: {place}");
        }
    }
}

/// With no reach it goes home and rests there, at exactly 0. With none from
/// the start it never moves.
#[test]
fn with_no_reach_it_rests_at_nothing() {
    for most in [0.5, 5.0, 50.0] {
        let mut wander = Wander::new(2);
        assert!(places(&mut wander, 0.0, most, 1.0).iter().all(|&place| place == 0.0));
        places(&mut wander, 6.0, most, 20.0);
        let home = places(&mut wander, 0.0, most, 6.0 / most + 1.0);
        assert_eq!(home.last(), Some(&0.0), "at {most}");
    }
}

/// A turn down from the fastest to the slowest does not run on past the reach.
#[test]
fn a_slower_speed_still_stops_in_time() {
    for seed in 1..=20 {
        let mut wander = Wander::new(seed);
        places(&mut wander, 20.0, 50.0, 1.0 + f64::from(seed) / 7.0);
        let after = places(&mut wander, 20.0, 0.5, 30.0);
        assert!(after.iter().all(|place| place.abs() <= 20.1), "seed {seed}");
        let late = speeds(&after[1_500..]);
        assert!(
            late.iter().all(|speed| speed.abs() <= 0.5 * UNEVEN + 1e-6),
            "seed {seed}"
        );
    }
}

/// The same seed wanders the same way. A new one shows from the next goal on.
#[test]
fn the_seed_picks_the_goals() {
    let (mut one, mut same, mut other) = (Wander::new(5), Wander::new(5), Wander::new(6));
    let first = places(&mut one, 6.0, 5.0, 10.0);
    assert_eq!(first, places(&mut same, 6.0, 5.0, 10.0));
    assert_ne!(first, places(&mut other, 6.0, 5.0, 10.0));
    same.reseed(9);
    assert_eq!(one.tick(6.0, 5.0, STEP), same.tick(6.0, 5.0, STEP), "no jump");
    assert_ne!(places(&mut one, 6.0, 5.0, 10.0), places(&mut same, 6.0, 5.0, 10.0));
}
