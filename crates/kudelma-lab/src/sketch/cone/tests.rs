//! A moving peak in one turn and the fixed colour of the bore.

use super::*;
use kudelma_analysis::tone;

/// A quarter-period pulse has every fourth harmonic missing.
/// Rounding both edges by the same amount preserves that zero.
#[test]
fn the_missing_tip_sets_the_spacing_of_the_dips() {
    let mut cone = Cone::new(48000.0);
    let note: Vec<_> = (0..24000).map(|_| cone.tick(250.0, 0.22, 0.001, 0.00015)).collect();
    let body = &note[12000..];
    let harmonics = tone::harmonics(body, 48000.0, 250.0, 8);
    assert!(harmonics[1] > harmonics[0] - 4.0);
    assert!(harmonics[3] < harmonics[0] - 60.0);
    assert!(harmonics[7] < harmonics[0] - 60.0);
    let mean = body.iter().sum::<f32>() / body.len() as f32;
    assert!(mean.abs() < 0.0001);
}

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

/// Tilting an even pulse adds an odd component. Its fourth harmonic
/// can now sound, but its mean over complete periods stays at zero.
/// A change of the second mode leaves the third where it was.
#[test]
fn the_sloping_pulse_fills_the_dip_and_keeps_its_area() {
    let measure = |slope, second| {
        let mut cone = Cone::new(48000.0);
        let note: Vec<_> = (0..24_000)
            .map(|_| cone.speak(250.0, 0.22, 0.001, 0.00015, 0.0, [0.7, slope, second]))
            .collect();
        let body = &note[12_480..];
        let mean = body.iter().sum::<f32>() / body.len() as f32;
        assert!(mean.abs() < 0.0001, "{mean}");
        tone::harmonics(body, 48000.0, 250.0, 4)
    };
    let flat = measure(0.0, 0.0);
    let tilted = measure(0.51, 0.0);
    let open = measure(0.51, 0.9);
    assert!(tilted[3] > flat[3] + 30.0);
    assert!(open[1] < tilted[1] - 5.0);
    assert!((open[2] - tilted[2]).abs() < 0.01);
}
