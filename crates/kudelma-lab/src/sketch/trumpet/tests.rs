//! Check the valve combinations and the response of the mutes.

use super::*;

/// A loop that lowers the open note by a semitone falls short when
/// added to a longer pipe. Pulling out the third slide can correct it.
#[test]
fn the_third_slide_corrects_combined_valves_only_when_the_third_is_down() {
    let mut valves = Valves::open();
    valves.set([100.0, 0.0, 0.0, 0.0]);
    let first = valves.ratio;
    valves.set([100.0, 0.0, 0.0, 32.0]);
    assert_eq!(valves.ratio, first);
    for (second, semitones, sharp, mm) in [(0.0, 5.0, 30.32, 17.15), (100.0, 6.0, 53.56, 31.88)] {
        valves.set([100.0, second, 100.0, 0.0]);
        let target = (-semitones / 12.0_f32).exp2();
        let cents = 1200.0 * (valves.ratio / target).log2();
        assert!((cents - sharp).abs() < 0.02);
        valves.set([100.0, second, 100.0, mm]);
        assert!((valves.ratio / target - 1.0).abs() < 0.00001);
        assert_eq!(valves.covered, 0.0);
    }
    valves.set([0.0, 50.0, 100.0, 0.0]);
    assert_eq!(valves.covered, 1.0);
}

/// Compare the steady output of a mute for an equal sine at each frequency.
fn power(straight: bool, hz: f32, loud: f32) -> f32 {
    let mut mute = Mute::new(48000.0, if straight { 2000.0 } else { 2500.0 });
    let step = hz * std::f32::consts::TAU / 48000.0;
    (0..4800)
        .map(|frame| mute.response((frame as f32 * step).sin(), straight, loud).powi(2))
        .skip(2400)
        .sum()
}

/// Bertsch (1995) finds a prominent 2 kHz band on the straight mute
/// and two dips on the cup mute. Both lose more sound at high levels.
#[test]
fn the_two_mutes_colour_different_bands() {
    assert!(power(true, 2000.0, 1.0) > 4.0 * power(true, 4000.0, 1.0));
    assert!(power(true, 2000.0, 1.0) > 4.0 * power(true, 500.0, 1.0));
    for hz in [2500.0, 5000.0] {
        assert!(power(false, 1000.0, 1.0) > 3.0 * power(false, hz, 1.0));
    }
    for straight in [false, true] {
        assert!(power(straight, 1000.0, 0.0) > 2.0 * power(straight, 1000.0, 1.0));
    }
}

/// Putting the same mute back in must not bring back its previous note.
#[test]
fn the_mute_falls_silent_when_it_leaves_the_bell() {
    for straight in [false, true] {
        let mut mute = Mute::new(48000.0, 2000.0);
        assert!(mute.change(true, 0.5));
        assert!(mute.response(1.0, straight, 0.7).abs() > 0.01);
        assert!(mute.change(false, 0.25));
        assert!(!mute.change(false, 0.25));
        assert!(mute.change(true, 0.5));
        assert_eq!(mute.response(0.0, straight, 0.7), 0.0);
    }
}
