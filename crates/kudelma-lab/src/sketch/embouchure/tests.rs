//! The player's adjustments have their own clocks and move smoothly.

use super::*;

/// A cubic with zero end slopes reaches half its distance halfway
/// through. Its derivative there is 1.5 times the mean slope.
#[test]
fn the_lip_returns_without_a_pitch_step() {
    let mut path = Path::new(48_000.0, 10.0);
    path.at = 0.0;
    path.start = -0.75;
    path.end = 0.25;
    assert_eq!(path.step(), (-0.75, 0.0));
    path.at = 0.5;
    assert_eq!(path.step(), (-0.25, 1.5));
    path.at = 1.0;
    assert_eq!(path.step(), (0.25, 0.0));
}

/// At the midpoint the focus is a quarter above rest in both
/// directions. Its slope changes sign. Leave the tension still
/// and check the interpolation halfway to the target and at it.
#[test]
fn the_speed_follows_focus_in_both_directions() {
    let rate = 48_000.0;
    let stride = (rate / gesture_rate(rate)) as usize;
    for (from, to, target) in [(-0.25, 0.75, 1.5), (0.75, -0.25, -1.5)] {
        let mut player = Embouchure::new(rate, 937, [0.0; 3]);
        player.strike(260.0, Some(1));
        player.focus.start = from;
        player.focus.end = to;
        player.focus.at = 0.5;
        player.flex.at = 0.5;
        for fraction in [0.5, 1.0] {
            let mut out = [0.0; 3];
            for _ in 0..stride / 2 {
                out = player.tick_with_speed(|focus, tension, _, _, speed| [focus, tension, speed]);
            }
            assert_eq!(out, [0.25 * fraction, 0.0, target * fraction]);
        }
    }
}

/// Read at the same instants through many turns. The interpolators
/// can differ by one gesture sample. A missed draw would move them
/// much farther apart.
#[test]
fn the_same_player_moves_at_the_same_speed_at_two_rates() {
    let read = |rate, stream| {
        let mut player = Embouchure::new(rate, 937, [0.0; 5]);
        player.strike(260.0, Some(stream));
        (0..rate as usize * 3)
            .map(|_| player.tick_with_speed(|a, b, c, d, speed| [a, b, c, d, speed]))
            .step_by(rate as usize / 100)
            .collect::<Vec<_>>()
    };
    let a = read(48_000.0, 1);
    let b = read(96_000.0, 1);
    let c = read(48_000.0, 2);
    assert_eq!(a, read(48_000.0, 1));
    for path in 0..5 {
        let gap = |other: &[[f32; 5]]| {
            a.iter().zip(other).map(|(x, y)| (x[path] - y[path]).abs()).sum::<f32>() / a.len() as f32
        };
        assert!(gap(&b) < 0.04, "path {path}, different rates {}", gap(&b));
        assert!(gap(&c) > 0.2, "path {path}, different voices {}", gap(&c));
    }
}

/// Pressure and tension sometimes draw the lips in the same
/// direction. Small changes pass through. The slot limits large ones.
#[test]
fn the_slot_holds_against_large_changes_on_either_side() {
    assert_eq!(centred(0.001), 0.001);
    for step in 1..100 {
        let x = step as f32 * 0.0001;
        assert_eq!(centred(-x), -centred(x));
        assert!(centred(x) > centred(x - 0.0001));
        assert!(centred(x) < 0.00305);
    }
}
