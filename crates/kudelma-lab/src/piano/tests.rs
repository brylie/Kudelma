//! The string equation, touch, dampers and the playing surface.

use super::hammer::{Hammer, partial, stiffness};
use super::strings::Strings;
use super::{GRAND, Kind, LOW_A, UPRIGHT};
use crate::{Entry, Player, Scene, find};
use kudelma_analysis::tone;

/// The lab's usual playing rate.
const RATE: f32 = 48_000.0;

/// Index of a named setting, even when the controls change order.
fn control(entry: &Entry, name: &str) -> usize {
    entry.controls.iter().position(|c| c.id == name).unwrap()
}

/// Play one blow through the lab with the named settings.
fn note(entry: &Entry, hz: f32, velocity: f32, hold: f64, seconds: f64, settings: &[(&str, f32)]) -> Vec<f32> {
    let mut scene = Scene::of_one_note(find(entry.id).unwrap(), hz, hold, seconds);
    scene.notes[0].velocity = velocity;
    for &(name, value) in settings {
        scene.controls[control(entry, name)] = value;
    }
    Player::of_scene(scene, RATE).play(seconds)
}

/// Level over a window, independent of phase.
fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|s| s * s).sum::<f32>() / x.len() as f32).sqrt()
}

/// Setting the pitch of a stiff string pins the first partial. The
/// fourth lies sharp, and further up on the shorter scale.
#[test]
fn the_two_scales_stretch_the_upper_partials_differently() {
    let grand = stiffness(Kind::Grand, 45.0);
    let upright = stiffness(Kind::Upright, 45.0);
    assert_eq!(partial(110.0, grand, 1.0), 110.0);
    let fourth = partial(110.0, grand, 4.0);
    assert!(fourth > 440.0);
    assert!(partial(110.0, upright, 4.0) > fourth);
    let light = Hammer::new(Kind::Grand, 110.0, 0.2, 0.5, 0.0);
    let heavy = Hammer::new(Kind::Grand, 110.0, 1.0, 0.5, 0.0);
    assert!(heavy.contact < light.contact);
}

/// Even at a slow zero crossing the string keeps its amplitude.
/// Bending changes the phase increment without a jump in displacement.
#[test]
fn a_low_mode_follows_the_damped_sine_through_a_bend() {
    let rate = 96_000.0;
    let step = f64::from(LOW_A) / rate;
    let mut s = Strings::new();
    s.excite(step, 20.0 / rate, 1.0, 0.0, 0.0);
    let mut phase = 0.0_f64;
    for i in 0..48_000 {
        let bend = match i {
            0..13_027 => 1.0,
            13_027..23_149 => 1.08,
            23_149..35_311 => 0.25,
            _ => 4.0,
        };
        if i % 512 == 0 {
            s.rest(1.0);
        }
        s.bend(bend);
        let expected = 10_f64.powf(-f64::from(i) / rate) * phase.sin();
        assert!((f64::from(s.tick()) - expected).abs() < 1.0e-5, "{i}");
        phase += std::f64::consts::TAU * step * bend;
    }
}

/// A damper near a node removes less energy. Moving a surviving
/// mode down over quiet ones must also move its damper and frequency.
#[test]
fn a_damper_follows_its_mode_when_neighbours_die() {
    let mut s = Strings::new();
    let mut reference = Strings::new();
    for _ in 0..11 {
        s.excite(0.1, 0.0, 1.0e-16, 0.7, 1.0);
    }
    for bank in [&mut s, &mut reference] {
        bank.excite(0.005, 0.00005, 0.3, 0.1, 0.0);
        bank.excite(0.021, 0.0001, 0.4, 0.5, 0.6);
    }
    s.rest(1.0);
    for bank in [&mut s, &mut reference] {
        bank.bend(1.02);
        bank.damp(0.45);
    }
    for _ in 0..512 {
        assert_eq!(s.tick().to_bits(), reference.tick().to_bits());
    }
}

/// A released middle C dies with the felt down. Raising it halfway
/// removes some energy, and full travel leaves the wire free.
#[test]
fn the_pedal_has_more_than_two_positions() {
    for piano in [&GRAND, &UPRIGHT] {
        let play = |pedal| {
            note(
                piano,
                261.626,
                0.8,
                0.09,
                0.52,
                &[("sustain", pedal), ("action", 0.0), ("resonance", 0.0)],
            )
        };
        let tail = |pedal| rms(&play(pedal)[19_200..]);
        let (dry, half, full) = (tail(0.0), tail(50.0), tail(100.0));
        assert!(
            dry < half * 0.05 && half < full * 0.85 && half > full * 0.08,
            "{}: {dry} {half} {full}",
            piano.id
        );
        let held = note(piano, 261.626, 0.8, 0.52, 0.52, &[("action", 0.0), ("resonance", 0.0)]);
        assert!(held == play(100.0));
    }
}

/// A late pedal catches a fading note. It cannot bring back
/// energy the damper has already taken away.
#[test]
fn the_pedal_can_catch_but_cannot_restart_a_string() {
    let tail = |delay| {
        let mut p = Player::new(find(GRAND.id).unwrap(), RATE);
        p.set(control(&GRAND, "action"), 0.0);
        p.set(control(&GRAND, "resonance"), 0.0);
        p.press(57, 220.0, 0.8);
        let _ = p.play(0.13);
        p.lift(57);
        let _ = p.play(delay);
        p.set(control(&GRAND, "sustain"), 100.0);
        let _ = p.play(0.5 - delay);
        rms(&p.play(0.08))
    };
    let (early, caught, late) = (tail(0.0), tail(0.055), tail(0.46));
    assert!(early > 2.0 * caught && caught > 100.0 * late && caught > 1e-4);
}

/// The highest keys have no damper. Only the return of the action
/// can give away the instant that a finger leaves the key.
#[test]
fn the_treble_rings_freely() {
    for piano in [&GRAND, &UPRIGHT] {
        let sound = |hold| note(piano, 2093.0, 0.75, hold, 0.24, &[("action", 0.0)]);
        assert!(sound(0.05) == sound(0.24));
    }
}

/// With the key still down only the sympathetic wires answer the pedal.
/// With those wires muted, the main strings sound the same either way.
#[test]
fn open_dampers_let_other_strings_answer() {
    let sound = |depth, resonance| {
        note(
            &GRAND,
            220.0,
            0.8,
            0.45,
            0.45,
            &[("sustain", depth), ("resonance", resonance)],
        )
    };
    assert!(sound(0.0, 0.0) == sound(100.0, 0.0));
    let up = sound(0.0, 100.0);
    let down = sound(100.0, 100.0);
    let difference: Vec<_> = up.iter().zip(&down).map(|(a, b)| a - b).collect();
    assert!(rms(&difference[9600..]) > 1.0e-3);
}

/// The upright brings the hammer nearer the strings. The grand
/// strikes fewer strings with softer felt. The same change in speed
/// alone therefore accounts for only one of the two soft pedals.
#[test]
fn each_soft_pedal_works_on_the_next_blow() {
    for piano in [&GRAND, &UPRIGHT] {
        let play = |speed, soft| note(piano, 220.0, speed, 0.22, 0.22, &[("soft", soft)]);
        let full = play(1.0, 0.0);
        let soft = play(1.0, 100.0);
        assert!(rms(&soft) < 0.90 * rms(&full));
        assert_eq!(play(0.72, 0.0) == soft, piano.id == UPRIGHT.id);
    }
}

/// Read the upper partials relative to the fundamental. A gain control
/// alone cannot brighten a hard blow or let the colour change as it rings.
#[test]
fn touch_and_time_both_change_the_colour() {
    for piano in [&GRAND, &UPRIGHT] {
        let play = |velocity| note(piano, 220.0, velocity, 0.66, 0.66, &[]);
        let soft = play(0.25);
        let loud = play(1.0);
        let colour = |x: &[f32]| {
            let partials = tone::harmonics(x, f64::from(RATE), 220.0, 7);
            partials[2..].iter().map(|p| p - partials[0]).collect::<Vec<_>>()
        };
        let light = colour(&soft[1920..6720]);
        let early = colour(&loud[1920..6720]);
        let late = colour(&loud[26000..30800]);
        assert!(early.iter().sum::<f64>() > light.iter().sum::<f64>() + 15.0);
        assert!(early.iter().zip(late).any(|(a, b)| (a - b).abs() > 1.5));
    }
}

/// The lowest key works over MIDI and in a scene. Each route must
/// reach A0 without moving up to the usual lower bound of 30 Hz.
#[test]
fn the_playing_range_includes_the_whole_piano() {
    for piano in [&GRAND, &UPRIGHT] {
        let index = find(piano.id).unwrap();
        let mut p = Player::new(index, RATE);
        p.press(21, LOW_A, 1.0);
        let live = p.play(0.45);
        let text = format!("instrument = {}\nseconds = 0.45\nnote = 0 0.45 27.5", piano.id);
        let scene = Scene::parse(&text).unwrap();
        let from_scene = Player::of_scene(scene, RATE).play(0.45);
        assert!(live == from_scene);
        let hz = tone::partial_near(&live[2400..], f64::from(RATE), 27.5, 100.0).unwrap();
        assert!(tone::cents(hz, 27.5).abs() < 5.0, "{hz}");
        assert!(Scene::parse(&text.replace("27.5", "27.4")).is_err());
    }
    assert!(Scene::parse("instrument = reed\nnote = 0 1 27.5").is_err());
}

/// Repeated blows on the same strings overlap. The third blow can still
/// meet the first. Moving the wheel during a decay must not restart it.
#[test]
fn rapid_blows_and_pedal_moves_ignore_buffer_boundaries() {
    for piano in [&GRAND, &UPRIGHT] {
        let render = |block, seed| {
            let mut player = Player::new(find(piano.id).unwrap(), RATE);
            player.set(control(piano, "seed"), seed);
            player.press(57, 220.0, 0.68);
            let mut audio = vec![0.0; 31_019];
            let mut from = 0;
            for until in [1987, 4221, 5517, 9323, 10_400, 12_109, 20_471, 28_823, 31_019] {
                for slice in audio[from..until].chunks_mut(block) {
                    player.fill(slice);
                }
                from = until;
                match until {
                    1987 | 4221 | 28_823 => player.press(57, 220.0, 0.83),
                    5517 => player.set(control(piano, "sustain"), 74.0),
                    9323 => player.lift(57),
                    10_400 => player.bend_all(1.0),
                    12_109 => player.bend_all(-0.5),
                    20_471 => player.set(control(piano, "sustain"), 0.0),
                    _ => {}
                }
            }
            assert_eq!(player.faults().limited, 0);
            assert_eq!(player.faults().not_finite, 0);
            assert!(rms(&audio[13_000..19_000]) > 0.001);
            assert!(rms(&audio[29_300..]) > 0.005);
            audio
        };
        let single = render(1, 101.0);
        let blocks = render(257, 101.0);
        assert!(single.iter().zip(blocks).all(|(a, b)| a.to_bits() == b.to_bits()));
        assert!(single != render(83, 102.0));
    }
}

/// Check the two leading partials against the total at the same instant.
/// A single envelope would leave both ratios unchanged. Around middle C
/// both sketches transfer some of the weight from the first to the second.
#[test]
fn the_middle_register_changes_colour_as_the_sound_falls() {
    let c4 = 261.625_58;
    for piano in [&GRAND, &UPRIGHT] {
        let sound = note(piano, c4, 0.75, 0.5, 0.5, &[]);
        let balance = |start| {
            let frame = &sound[start..start + 4800];
            let total = 20.0 * f64::from(rms(frame)).log10();
            let parts = tone::harmonics(frame, f64::from(RATE), f64::from(c4), 2);
            (total, parts[0] - total, parts[1] - total)
        };
        let (level, first, second) = balance(4800);
        let (later, one, two) = balance(18240);
        assert!(later < level - 3.0);
        assert!(one < first - 1.0, "{}: {first} to {one}", piano.id);
        assert!(two > second + 1.0, "{}: {second} to {two}", piano.id);
    }
}

/// A fast initial decay used to let one of the slow motions dominate
/// the pitch estimate. Keep the exposed notes with the pedal down.
#[test]
fn a_quiet_grand_keeps_its_pitch_as_the_other_strings_join_in() {
    for (hz, seed) in [(207.652_34, 1027.0), (261.625_58, 13.0), (587.329_5, 1.0)] {
        let sound = note(&GRAND, hz, 0.25, 0.46, 0.46, &[("sustain", 100.0), ("seed", seed)]);
        let pitch = tone::partial_near(&sound[2400..21600], f64::from(RATE), f64::from(hz), 100.0).unwrap();
        let cents = tone::cents(pitch, f64::from(hz));
        assert!(cents.abs() < 5.0, "{hz} Hz, seed {seed}: {cents} cents");
    }
}

/// A wheel can travel two octaves either way. A return to a held
/// key in one-note playing also changes pitch without a new blow.
#[test]
fn the_pitch_follows_wide_bends_and_the_held_key() {
    for piano in [&GRAND, &UPRIGHT] {
        for (semitones, want) in [(12.0, 440.0), (-24.0, 55.0), (24.0, 880.0), (0.0, 440.0)] {
            // Compare the same part of the decay on each trial.
            let mut p = Player::new(find(piano.id).unwrap(), RATE);
            p.set_one_note(true);
            p.press(69, 440.0, 0.7);
            let _ = p.play(0.10);
            p.press(57, 220.0, 0.8);
            let _ = p.play(0.10);
            if semitones == 0.0 {
                p.lift(57);
            }
            p.bend_all(semitones);
            let audio = p.play(0.44);
            let part = &audio[960..];
            let found = tone::partial_near(part, f64::from(RATE), want, 100.0).unwrap();
            let level = tone::harmonics(part, f64::from(RATE), want, 1)[0];
            assert!(
                tone::cents(found, want).abs() < 5.0 && level > -50.0,
                "{want}: {found} Hz at {level} dB"
            );
            assert_eq!(p.faults().not_finite, 0);
        }
    }
}

/// A soft second strike exposes the fading strings of the first.
/// Moving the wheel before and after that strike must move both sets.
#[test]
fn the_ringing_overlap_follows_the_wheel() {
    for piano in [&GRAND, &UPRIGHT] {
        for first_bend in [0.0, 1.0] {
            let mut p = Player::new(find(piano.id).unwrap(), RATE);
            p.press(57, 220.0, 1.0);
            let _ = p.play(0.08);
            p.bend_all(first_bend);
            let _ = p.play(0.02);
            p.press(57, 220.0, 0.08);
            let _ = p.play(0.01);
            p.bend_all(2.0);
            let audio = p.play(0.18);
            let level = |hz| tone::harmonics(&audio[480..], f64::from(RATE), hz, 1)[0];
            let target = level(246.94165);
            let left = level(220.0).max(level(233.08188));
            assert!(
                target > -50.0 && left < target - 17.0,
                "{first_bend}: {target} dB against {left} dB"
            );
        }
    }
}

/// A partial at or above Nyquist contributes no folded pitch. The
/// wire continues to lose energy and can sound again below the ceiling.
#[test]
fn a_high_mode_can_leave_the_band_and_come_back() {
    let mut both = Strings::new();
    let mut low = Strings::new();
    for s in [&mut both, &mut low] {
        s.excite(0.012, 0.0, 0.3, 0.4, 0.0);
    }
    both.excite(0.125, 0.001, 0.4, 0.2, 0.0);
    for bend in [4.0, 8.0, 5.0] {
        both.bend(bend);
        low.bend(bend);
        both.rest(1.0);
        for _ in 0..512 {
            assert_eq!(both.tick().to_bits(), low.tick().to_bits());
        }
    }
    // Halfway through the transition the high mode has half its amplitude.
    let middle = 0.475 / 0.125;
    both.bend(middle);
    low.bend(middle);
    let halfway: Vec<_> = (0..160).map(|_| both.tick() - low.tick()).collect();
    assert!((0.11..0.13).contains(&rms(&halfway)));
    both.bend(1.0);
    low.bend(1.0);
    let returned: Vec<_> = (0..256).map(|_| both.tick() - low.tick()).collect();
    assert!((0.20..0.26).contains(&rms(&returned)));
}
