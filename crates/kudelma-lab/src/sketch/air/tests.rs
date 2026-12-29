//! Amplitude and pitch checks for the small air modes.

use super::*;
use kudelma_analysis::tone;

/// A tiny flow starts a mode above its threshold. The energy settles
/// near the drive in excess of the loss. With a loss it rings down.
#[test]
fn the_mode_grows_to_the_energy_balance_and_fades() {
    let mut mode = Mode::default();
    let speed = 0.02;
    assert_eq!(mode.tick(speed, -0.1), 0.0);
    for _ in 0..4000 {
        mode.tick(speed, 0.25);
    }
    assert!((mode.0 - 0.5).abs() < 0.001);
    for _ in 0..5000 {
        mode.tick(speed, -0.2);
    }
    assert!(mode.0 < 0.001);
}

/// In the first register the fifth stays five times the frequency
/// of the bore. It fades with that register on the way to the octave.
#[test]
fn the_higher_partial_belongs_to_the_lower_register() {
    let mut air = Registers::new(48_000.0);
    let mut fifth = Vec::new();
    for _ in 0..12_000 {
        fifth.push(air.tick(440.0, 0.5, 0.0).fifth());
    }
    let pitch = tone::pitch(&fifth[4800..], 48_000.0, 800.0, 3000.0).unwrap();
    assert!(tone::cents(pitch.hz, 2200.0).abs() < 1.0);
    for _ in 0..12_000 {
        air.tick(440.0, 0.7, 1.0);
    }
    assert!(air.first.0 < 0.001 && air.second.0 > 0.5);
}
