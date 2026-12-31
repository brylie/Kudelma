//! Check the valve combinations and the response of the mutes.

use super::*;

/// A loop that lowers the open note by a semitone falls short when
/// added to a longer pipe. Pulling out the third slide can correct it.
#[test]
fn the_third_slide_corrects_combined_valves_only_when_the_third_is_down() {
    let mut valves = Valves::open();
    valves.set([1.0, 0.0, 0.0, 0.0]);
    let first = valves.ratio;
    valves.set([1.0, 0.0, 0.0, 32.0]);
    assert_eq!(valves.ratio, first);
    for (second, semitones, sharp, mm) in [(0.0, 5.0, 30.32, 17.15), (1.0, 6.0, 53.56, 31.88)] {
        valves.set([1.0, second, 1.0, 0.0]);
        let target = (-semitones / 12.0_f32).exp2();
        let cents = 1200.0 * (valves.ratio / target).log2();
        assert!((cents - sharp).abs() < 0.02);
        valves.set([1.0, second, 1.0, mm]);
        assert!((valves.ratio / target - 1.0).abs() < 0.00001);
        assert_eq!(valves.covered, 0.0);
    }
    valves.set([0.0, 0.5, 1.0, 0.0]);
    assert_eq!(valves.covered, 1.0);
}

/// Compare the steady output of a mute for an equal sine at each frequency.
fn power(straight: bool, hz: f32, loud: f32) -> f32 {
    let mut mute = Colour::new(48000.0, if straight { 2000.0 } else { 2500.0 });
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
        let mut mute = Colour::new(48000.0, 2000.0);
        assert!(mute.change(true, 0.5));
        assert!(mute.response(1.0, straight, 0.7).abs() > 0.01);
        assert!(mute.change(false, 0.25));
        assert!(!mute.change(false, 0.25));
        assert!(mute.change(true, 0.5));
        assert_eq!(mute.response(0.0, straight, 0.7), 0.0);
    }
}

/// The quiet and strong ends must still move. An accent can take
/// the pressure above one. The lip must stay below its own limit.
#[test]
fn the_pressure_curve_leaves_room_at_both_ends() {
    for velocity in [0.0, 0.25, 0.68, 1.0] {
        let mut drive = lips::drive(0.0);
        let mut colour = player::intensity(0.0, velocity);
        for percent in 1..=125 {
            let pressure = percent as f32 * 0.01;
            let next = lips::drive(pressure);
            let brighter = player::intensity(pressure, velocity);
            assert!(next > drive && next < Lips::THRESHOLD + 0.39);
            assert!(brighter > colour && brighter < 1.0);
            if pressure <= Lips::THRESHOLD {
                assert_eq!(next, pressure);
            }
            drive = next;
            colour = brighter;
        }
    }
}

/// A lip that has not started yet cannot finish the attack. Holding
/// pressure constant isolates the effect of the vibration itself.
#[test]
fn the_lip_can_start_late_and_brighten_again() {
    for rate in [44_100.0, 48_000.0, 96_000.0] {
        let touch = Touch::new(261.63, 1.0);
        let mut response = Response::new(rate);
        let pressure = DEFAULT_PRESSURE;
        let normal = lips::drive(pressure) - Lips::THRESHOLD;
        let mut hold = |energy, seconds| {
            let steps = (seconds * crate::wind::breath::gesture_rate(rate)) as usize;
            (0..steps)
                .map(|_| response.follow(&touch, pressure, energy, 1.0, 0.0))
                .last()
                .unwrap()
        };
        let still = hold(0.0, 0.6);
        let first = hold(normal, 0.02);
        let settled = hold(normal, 1.0);
        assert!(still.round > first.round && first.round > settled.round);
        assert!(first.shift > still.shift && settled.shift.abs() < 0.001);
        let softer = hold(0.7 * normal, 0.4);
        let second = hold(normal, 0.02);
        assert!(second.shift > softer.shift && second.round < softer.round && second.level > softer.level);
    }
}

/// Constriction reduces the flow smoothly. The correction must
/// vanish at both ends and cannot reverse the direction of flow.
#[test]
fn the_slit_can_only_restrict_the_air_between_the_lips() {
    for closing in [0.0, 0.25, 0.50, 0.75, 1.0] {
        let mut previous = player::constrict(0.0, closing);
        assert_eq!(previous, 0.0);
        for step in 1..=128 {
            let missing = step as f32 / 128.0;
            let lost = player::constrict(missing, closing);
            assert!(lost >= missing && lost > previous && lost <= 1.0);
            if closing > 0.0 && missing < 1.0 {
                assert!(lost > missing);
            } else {
                assert_eq!(lost, missing);
            }
            previous = lost;
        }
    }
}

/// Move a straight mute to a cup during a note. Carry the half-finished
/// fade, the two filters and the returning wave over to another player.
#[test]
fn the_mute_follows_the_hand_across_a_patch_edit() {
    for rate in [44_100, 96_000] {
        let mut trumpet = Trumpet::new(rate as f32);
        let mut next = Trumpet::new(rate as f32);
        let mut settings = Settings {
            mute: Mute::Straight,
            ..Settings::default()
        };
        let mut play = Play {
            hz: 329.63,
            gate: true,
            strike: true,
            ..Play::default()
        };
        for _ in 0..rate / 5 {
            trumpet.tick(&settings, &play);
            play.strike = false;
        }
        assert_eq!(trumpet.player.straight.depth, 1.0);
        settings.mute = Mute::Cup;
        for _ in 0..rate / 100 {
            trumpet.tick(&settings, &play);
        }
        for depth in [trumpet.player.cup.depth, trumpet.player.straight.depth] {
            assert!((depth - 0.5).abs() < 0.001);
        }
        assert!(next.copy_from(&trumpet));
        for _ in 0..rate / 50 {
            assert_eq!(trumpet.tick(&settings, &play), next.tick(&settings, &play));
        }
        assert_eq!(next.player.straight.depth, 0.0);
        assert_eq!(next.player.cup.depth, 1.0);
    }
}
