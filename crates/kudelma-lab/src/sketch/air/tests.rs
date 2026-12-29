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

/// A moving peak keeps the same width and gain at a new centre.
/// At rest it must match a fixed band with the same damping. The
/// filter must also ring through a change in frequency.
#[test]
fn the_peak_moves_without_clearing_the_return() {
    for rate in [44_100.0, 48_000.0, 96_000.0] {
        let mut moving = MovingBand::new(rate, 800.0);
        let mut fixed = Band::new(rate, 1000.0, 0.75);
        let higher = moving.warp(0.25);
        for i in 0..64 {
            let input = if i == 0 { 1.0 } else { 0.0 };
            let signal = moving.tick(input, higher, 1.0 / 0.75, 0.2);
            assert!((signal - fixed.with_edge(input, 0.2)).abs() < 1e-6);
        }
        let lower = moving.warp(-0.25);
        let tail = (0..256)
            .map(|_| moving.tick(0.0, lower, 1.0 / 0.75, 0.2).abs())
            .sum::<f32>();
        assert!(tail > 0.0001);
    }
}

/// A fresh push should stand out after a dip on the same note.
/// The slow reading reaches the normal energy at every sample rate.
#[test]
fn the_mode_tracks_a_retreat_and_a_second_push() {
    let energy = 0.23;
    for rate in [44_100.0, 48_000.0, 96_000.0] {
        let mut vibration = Vibration::new(rate, 0.010, 0.073);
        let mut hold = |fraction, seconds| {
            let steps = (seconds * gesture_rate(rate)) as usize;
            (0..steps)
                .map(|_| vibration.relative(fraction * energy, energy))
                .last()
                .unwrap()
        };
        let (body, surge) = hold(1.0, 1.0);
        assert!((body - 1.0).abs() < 0.001 && surge.abs() < 0.001);
        let (falling, dip) = hold(0.5, 0.025);
        assert!(dip < -0.2 && falling < body);
        let (weak, _) = hold(0.5, 0.4);
        let (rising, push) = hold(1.0, 0.025);
        assert!(push > 0.2 && rising > weak && rising < body);
    }
}
