use super::*;
use crate::testing::alias_share;
use std::f32::consts::TAU;

/// A high note that aliases badly when it is naive.
const NOTE: u32 = 3_517;

/// The phase one sample before phase 0 at [`NOTE`], so the first step is the
/// note's.
const BEFORE: f32 = 1.0 - NOTE as f32 / 48_000.0;

/// The table leaves less than a millionth of a naive saw's alias power.
#[test]
fn saw_has_far_less_aliasing_than_a_naive_saw() {
    let naive = alias_share(NOTE, |t| 2.0 * t - 1.0);
    let (table, mut saw) = (SawTable::new(), Saw::new());
    saw.tick(&table, BEFORE);
    let corrected = alias_share(NOTE, |t| saw.tick(&table, t));
    assert!(corrected < naive * 1e-6, "{corrected} against {naive}");
}

/// The table leaves less than a millionth of a naive pulse's alias power.
#[test]
fn pulse_has_far_less_aliasing_than_a_naive_pulse() {
    let naive = alias_share(NOTE, |t| if t < 0.5 { 1.0 } else { -1.0 });
    let (table, mut pulse) = (SawTable::new(), Pulse::new());
    pulse.tick(&table, BEFORE, 0.5);
    let corrected = alias_share(NOTE, |t| pulse.tick(&table, t, 0.5));
    assert!(corrected < naive * 1e-6, "{corrected} against {naive}");
}

/// The correction removes at least 90% of a triangle's alias power.
#[test]
fn triangle_has_far_less_aliasing_than_a_naive_triangle() {
    let naive = alias_share(NOTE, |t| 1.0 - 4.0 * ((t + 0.25).fract() - 0.5).abs());
    let mut triangle = Triangle::new();
    let corrected = alias_share(NOTE, |t| triangle.tick(t));
    assert!(corrected < naive * 0.1, "{corrected} against {naive}");
}

/// The ramp correction only acts near a corner.
#[test]
fn corrections_are_zero_away_from_the_edge() {
    assert_eq!(poly_blamp(0.5, 0.01), 0.0);
}

/// Audio-rate changes of width, at both ends of its range, keep the pulse
/// bounded: the ripples of its two jumps add up to no more than 1.5.
#[test]
fn a_pulse_stays_bounded_with_a_moving_width() {
    let (table, mut pulse) = (SawTable::new(), Pulse::new());
    let mut most = 0.0f32;
    for i in 0..48_000 {
        let t = (i as f32 * 0.021).fract();
        let width = 0.5 + 0.49 * (i as f32 * 0.37).sin();
        most = most.max(pulse.tick(&table, t, width).abs());
    }
    assert!(most <= 1.5, "{most}");
}

/// A width that moves at audio rate moves the pulse's mean with it and
/// aliases far less than a naive pulse with the same width.
#[test]
fn a_moving_width_is_band_limited() {
    let width = |t: f32| 0.5 + 0.3 * (TAU * t).sin();
    let hz = 1_763;
    let naive = alias_share(hz, |t| if t < width(t) { 1.0 } else { -1.0 });
    let (table, mut pulse) = (SawTable::new(), Pulse::new());
    let played = alias_share(hz, |t| pulse.tick(&table, t, width(t)));
    assert!(played < naive * 0.03, "{played} against {naive}");
}

/// A phase that stops reads the plain waves at once, so a still or a stepped
/// phase can use Saw and Pulse as shapes.
#[test]
fn a_still_phase_reads_the_plain_shape() {
    let (table, mut saw, mut pulse) = (SawTable::new(), Saw::new(), Pulse::new());
    for t in [0.0, 0.1, 0.499, 0.75, 0.999] {
        saw.tick(&table, t);
        pulse.tick(&table, t, 0.3);
        assert_eq!(saw.tick(&table, t), 2.0 * t - 1.0);
        assert_eq!(pulse.tick(&table, t, 0.3), if t < 0.3 { 1.0 } else { -1.0 });
    }
}

/// The table works the same on a falling phase: a saw read backward aliases
/// as little (#543).
#[test]
fn descending_saw_has_far_less_aliasing_than_a_naive_saw() {
    let backward = |t: f32| wrap(1.0 - t);
    let naive = alias_share(NOTE, |t| 2.0 * backward(t) - 1.0);
    let (table, mut saw) = (SawTable::new(), Saw::new());
    saw.tick(&table, backward(BEFORE));
    let corrected = alias_share(NOTE, |t| saw.tick(&table, backward(t)));
    assert!(corrected < naive * 1e-6, "{corrected} against {naive}");
}

/// A descending phase reads the ramp backward. This looks only away from the
/// edge.
#[test]
fn descending_phase_reads_the_ramp_backward() {
    let (table, mut saw) = (SawTable::new(), Saw::new());
    saw.tick(&table, 0.5);
    assert!((saw.tick(&table, 0.499) - -0.002).abs() < 2e-3);
}

/// Each struct gives what its function gives for the true step. The phases are
/// exact in binary, so the step it works out is exact too.
#[test]
fn structs_match_their_functions() {
    let step = 1.0 / 64.0;
    let width = 0.25;
    let table = SawTable::new();
    let (mut saw_tick, mut pulse_tick, mut triangle_tick) = (Saw::new(), Pulse::new(), Triangle::new());
    pulse_tick.reset(width);
    for i in 0..256 {
        let t = (i % 64) as f32 * step;
        let (s, p, tri) = (
            saw_tick.tick(&table, t),
            pulse_tick.tick(&table, t, width),
            triangle_tick.tick(t),
        );
        // The first frame has no earlier phase to compare with.
        if i > 0 {
            assert_eq!(s, table.saw(t, step), "saw frame {i}");
            assert_eq!(p, table.pulse(t, width, step), "pulse frame {i}");
            assert_eq!(tri, triangle(t, step), "triangle frame {i}");
        }
    }
}

/// A jump in the phase, as from a reset. The struct reads the jump as one
/// large step, so it plays that sample with too few harmonics. The table knows
/// the true step and gets it right. This is why both layers exist.
#[test]
fn a_known_step_is_not_fooled_by_a_phase_jump() {
    let (step, t) = (0.01, 0.07);
    let table = SawTable::new();
    let mut inferred = Saw::new();
    inferred.tick(&table, 0.6);
    let ramp = 2.0 * t - 1.0;
    assert!((inferred.tick(&table, t) - ramp).abs() > 0.05);
    assert!((table.saw(t, step) - ramp).abs() < 0.03);
}

/// The sine crosses 0 going up at phase 0, peaks at a quarter, and wraps.
#[test]
fn the_sine_lines_up_with_its_phase() {
    assert_eq!(sine(0.0), 0.0);
    assert!((sine(0.25) - 1.0).abs() < 1e-6);
    assert!((sine(0.75) + 1.0).abs() < 1e-6);
    assert_eq!(sine(1.25), sine(0.25));
    assert_eq!(sine(-0.75), sine(0.25));
}

/// Every slow wave crosses 0 going up at phase 0, except the square, which
/// starts high.
#[test]
fn slow_waves_line_up() {
    let waves = [SlowWave::Sine, SlowWave::Triangle, SlowWave::RampUp];
    for wave in waves {
        assert!(wave.value(0.0).abs() < 1e-6, "{wave:?}");
        assert!(wave.value(0.01) > 0.0, "{wave:?}");
    }
    assert!(SlowWave::RampDown.value(0.0).abs() < 1e-6);
    assert!(SlowWave::RampDown.value(0.01) < 0.0);
    assert_eq!(SlowWave::Square.value(0.25), 1.0);
    assert_eq!(SlowWave::Square.value(0.75), -1.0);
}

/// `reset` returns each shape to phase 0, so the next sample is as new.
#[test]
fn reset_returns_to_the_start() {
    let (table, mut saw) = (SawTable::new(), Saw::new());
    saw.tick(&table, 0.3);
    saw.reset();
    assert_eq!(saw, Saw::new());
    let mut triangle = Triangle::new();
    triangle.tick(0.3);
    triangle.reset();
    assert_eq!(triangle, Triangle::new());
    let mut pulse = Pulse::new();
    pulse.tick(&table, 0.3, 0.5);
    pulse.reset(0.5);
    assert_eq!(pulse, Pulse::new());
}

/// A phase running backward is band limited with the size of its step, so a
/// negative step from a `Phasor` needs only its absolute value.
#[test]
fn a_backward_phase_is_band_limited_with_the_step_size() {
    let step = 0.01;
    let mut backward = Triangle::new();
    backward.tick(0.26);
    assert!((backward.tick(0.25) - triangle(0.25, step)).abs() < 1e-5);
    assert_ne!(triangle(0.25, step), triangle(0.25, -step));
}
