//! The reed and its bore. The lab tests the pulse spectrum.

use super::*;

/// The bore still rings just after the reed shuts. An unchanged
/// fingering speaks again as soon as the drive returns.
#[test]
fn the_air_rings_down_and_the_reed_can_restart() {
    let mut cone = Cone::new(48000.0);
    let mut sound = |drive| {
        (0..2400)
            .map(|_| cone.tick(440.0, drive, 0.0004, 0.00013).abs())
            .fold(0.0, f32::max)
    };
    assert_eq!(sound(-0.2), 0.0);
    assert!(sound(0.2) > 0.25);
    assert!(sound(-0.3) > 0.1);
    for _ in 0..6 {
        sound(-0.3);
    }
    assert!(sound(-0.3) < 0.0001);
    assert!(sound(0.2) > 0.25);
}

/// With width 1/4 and edge length 1/8 the reed opens at 5/16 of a
/// period and closes at 11/16. Check the flat part, both corners
/// and the area removed from the whole cycle to keep the mean at zero.
#[test]
fn the_rounded_pulse_joins_its_quiet_part_at_both_ends() {
    let cone = Cone::new(48000.0);
    let at = |phase: f32, slope: f32| {
        let mut sample = cone;
        sample.phase.set(f64::from(phase));
        let mut mode = cone.amplitude;
        let amplitude = mode.tick(cone.speed, 0.25);
        sample.speak(512.0, 0.25, 1.0 / 2048.0, 1.0 / 4096.0, 0.0, [0.0, slope, 0.0]) / amplitude
    };
    for edge in [5.0_f32 / 16.0, 11.0 / 16.0] {
        for phase in [edge.next_down(), edge, edge.next_up()] {
            assert_eq!(at(phase, 0.5), -0.25);
        }
    }
    assert!((at(0.5, 0.5) - 0.75).abs() < 1e-6);
    for slope in [0.0, 0.5, -0.5] {
        let sum: f64 = (0..4096).map(|i| f64::from(at(i as f32 / 4096.0, slope))).sum();
        assert!(sum.abs() < 0.001, "slope {slope}, sum {sum}");
    }
}
