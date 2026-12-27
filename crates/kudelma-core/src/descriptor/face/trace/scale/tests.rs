use super::*;

/// The Slope Detector's scale.
const SLOPE: TraceScale = TraceScale::BothWays { least: 0.001 };

/// A full-scale amplitude stands at 0 dB and half of it 6 dB lower, of
/// either sign, and silence under every plot.
#[test]
fn an_amplitude_stands_at_its_level() {
    let db = TraceScale::Decibels;
    assert_eq!(db.of_line(1.0), 0.0);
    assert!((db.of_line(-0.5) + 6.02).abs() < 0.01);
    assert_eq!(db.of_line(0.0), -120.0);
    assert_eq!(db.of_level(-30.0), -30.0, "a setting is in dB already");
}

/// A sound that crossed 0 was silent and as loud as its larger side; one
/// that kept its sign was never silent.
#[test]
fn a_sound_that_crosses_zero_was_silent() {
    let db = TraceScale::Decibels;
    assert_eq!(db.of_span([-1.0, 0.5]), [-120.0, 0.0]);
    let [low, high] = db.of_span([-1.0, -0.1]);
    assert!((low + 20.0).abs() < 1e-3 && high == 0.0);
}

/// Both ways, each decade is as tall as the next, a fall mirrors a rise,
/// and what is nearer 0 than the least stands on the middle line.
#[test]
fn a_two_way_scale_mirrors_its_decades() {
    assert!((SLOPE.of_line(1.0) - 3.0).abs() < 1e-5);
    assert!((SLOPE.of_line(-100.0) + 5.0).abs() < 1e-5);
    assert_eq!(SLOPE.of_line(0.000_5), 0.0);
    assert_eq!(SLOPE.of_line(0.0), 0.0);
    assert_eq!(SLOPE.reach([0.001, 100.0]).map(f32::round), [-5.0, 5.0]);
}

/// A handle's place gives back its setting, and the lower half of the plot
/// the least one.
#[test]
fn a_place_gives_its_setting_back() {
    for value in [0.001, 0.1, 3.0, 100.0] {
        assert!((SLOPE.level_at(SLOPE.of_level(value)) / value - 1.0).abs() < 1e-4);
    }
    assert_eq!(SLOPE.level_at(-2.0), 0.001);
}

/// The names beside a two-way plot are a hundred times apart, and beside
/// the others its ends.
#[test]
fn the_names_show_the_scale() {
    assert_eq!(SLOPE.named([0.001, 100.0]), [100.0, 1.0, 0.01]);
    assert_eq!(TraceScale::Decibels.named([-60.0, 0.0]), [-60.0, 0.0]);
}
