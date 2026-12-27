use super::*;
use crate::filter::test_support::{amplitude_at, process, sine, spoken};

/// Imaginary is a quarter period behind Real for a 1 kHz sine, and both
/// keep the input's level (rules 41 and 42).
#[test]
fn imaginary_is_a_quarter_period_behind_real() {
    let input = sine(1_000.0, 0.5, 1.0);
    let out = process(&mut Hilbert::new(), &[&input], 3, 512);
    for output in &out[..2] {
        assert!((amplitude_at(output, 1_000.0) - 0.5).abs() < 0.001);
    }
    // 48 frames is one period: Imaginary 12 frames later matches Real.
    let tail = 24_000..47_000;
    let worst = tail.map(|n| (out[0][n] - out[1][n + 12]).abs()).fold(0.0, f32::max);
    assert!(worst < 0.005, "{worst}");
}

/// The envelope of a 1 kHz sine of amplitude 0.5 is 0.5 within 1% after
/// settling.
#[test]
fn the_envelope_is_the_amplitude() {
    let input = sine(1_000.0, 0.5, 1.0);
    let out = process(&mut Hilbert::new(), &[&input], 3, 512);
    assert!(out[2][24_000..].iter().all(|e| (e - 0.5).abs() < 0.005));
}

/// The same output at block sizes 1, 77, and 512.
#[test]
fn block_size_does_not_change_the_output() {
    let input = sine(300.0, 0.5, 0.2);
    let one = process(&mut Hilbert::new(), &[&input], 3, 1);
    assert_eq!(one, process(&mut Hilbert::new(), &[&input], 3, 77));
    assert_eq!(one, process(&mut Hilbert::new(), &[&input], 3, 512));
}

/// The spoken line (rule 45).
#[test]
fn the_spoken_line() {
    assert_eq!(
        spoken(spoken_line, &[]),
        "Quarter-Cycle Pair. 90 degrees from 20 Hz up."
    );
}

/// The two display values after `input`.
fn displays(input: &[f32], block: usize) -> [f32; 2] {
    let mut pair = Hilbert::new();
    process(&mut pair, &[input], 3, block);
    let mut read = [0.0; 2];
    pair.displays(&mut read);
    read
}

/// The picture turns once for every thousand turns of the sound, so a higher
/// note turns faster, and its size is the envelope (rule 45).
#[test]
fn the_picture_turns_a_thousand_times_slower() {
    for (hz, turned) in [(250.0, 0.25), (500.0, 0.5)] {
        let [level, turn] = displays(&sine(hz, 0.5, 1.0), 512);
        assert!((level - 0.5).abs() < 0.005, "{hz} Hz: level {level}");
        // The filter's start may add or lose a turn or two.
        assert!((turn - turned).abs() <= 0.003, "{hz} Hz: turned {turn}");
    }
}

/// Silence neither turns nor has a size, and the values are the same at every
/// block size.
#[test]
fn the_picture_is_the_same_at_every_block_size() {
    assert_eq!(displays(&[0.0; 4_800], 512), [0.0, 0.0]);
    let input = sine(440.0, 0.5, 0.3);
    assert_eq!(displays(&input, 1), displays(&input, 77));
    assert_eq!(displays(&input, 1), displays(&input, 512));
}

/// A point that shakes across the circle's right end counts nothing, and one
/// that goes the other way turns the picture back.
#[test]
fn a_shake_counts_nothing_and_a_way_back_counts_back() {
    let mut pair = Hilbert::new();
    for _ in 0..10 {
        pair.count(1.0, -0.1);
        pair.count(1.0, 0.1);
    }
    assert_eq!(pair.turns, 0);
    for (real, imaginary) in [(1.0, -0.1), (-1.0, -0.1), (-1.0, 0.1), (1.0, 0.1), (1.0, -0.1)] {
        pair.count(real, imaginary);
    }
    assert_eq!(pair.turns, SLOWED - 2);
}
