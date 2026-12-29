//! A centred jet and the sound radiated by the mouth.

use super::*;

/// A centred jet divides equally. Moving past either edge bends the
/// entire jet to that side. Between the edges there is no reversal.
#[test]
fn the_split_is_odd_monotone_and_bounded() {
    let mut last = 0.0;
    for i in 0..=400 {
        let x = i as f32 * 0.01;
        assert_eq!(split(-x), -split(x));
        assert!(split(x) >= last && split(x) <= 1.0);
        last = split(x);
    }
    assert_eq!(last, 1.0);
    assert!((split(0.001) / 0.001 - 1.0).abs() < 0.00001);
    // At one and two jet widths the flow still reaches both sides.
    assert_eq!(split(1.0), 7.0 / 9.0);
    assert_eq!(split(2.0), 62.0 / 63.0);
}

/// Constant air pressure makes a transient but no sustained sound.
#[test]
fn steady_flow_is_inaudible() {
    let mut mouth = Radiation::new(48_000.0, 0.0001, 0.00005);
    assert!(mouth.tick(0.5, 1.0) > 0.01);
    for _ in 0..4800 {
        mouth.tick(0.5, 1.0);
    }
    assert!(mouth.tick(0.5, 1.0).abs() < 1e-5);
}
