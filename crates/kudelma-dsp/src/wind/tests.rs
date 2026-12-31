//! The common player and filters.

use super::*;

/// Rate in Hz.
const RATE: f32 = 48_000.0;

/// A gesture rises while the note is held, falls after it, and starts at the
/// first note's pitch with no glide.
#[test]
fn a_gesture_follows_the_note() {
    let mut hand = breath::Breath::new(RATE);
    let mut play = Play {
        hz: 300.0,
        gate: true,
        strike: true,
        velocity: 1.0,
        supply: Supply::Endless,
        ..Play::default()
    };
    hand.tick(&play, 1.0, 1.0);
    play.strike = false;
    assert_eq!(hand.hz, 300.0);
    (0..9600).for_each(|_| hand.tick(&play, 1.0, 1.0));
    assert!(hand.pressure > 0.99);
    play.gate = false;
    (0..19_200).for_each(|_| hand.tick(&play, 1.0, 1.0));
    assert!(hand.pressure < 0.01);
}

/// The soprano sax releases over 80 ms. A one-bit change in its pole
/// grows into a different pressure curve after the player lets go.
#[test]
fn the_soprano_release_uses_the_nearest_pole() {
    let pole = (-1.0 / (0.080 * f64::from(RATE))).exp() as f32;
    assert_eq!(per_sample(0.080, RATE), 1.0 - pole);
}

/// A filter set for 48 kHz does the same at another rate.
#[test]
fn a_filter_keeps_its_tone_at_another_rate() {
    assert!((at_rate(0.6, RATE) - 0.6).abs() < 1e-6);
    let seconds = |share: f32, rate: f32| -1.0 / (1.0 - share).ln() / rate;
    let (here, there) = (seconds(0.3, RATE), seconds(at_rate(0.3, 96_000.0), 96_000.0));
    assert!((here / there - 1.0).abs() < 1e-4);
    // At a share of one half, the running mean trails a ramp by one sample.
    let mut filter = Steady {
        mean: 0.0,
        share: at_rate(0.5, RATE),
    };
    for sample in 0..=32 {
        filter.tick(sample as f32);
    }
    assert_eq!(32.0 - filter.mean, 1.0);
    let mut kept = Kept::new();
    assert_eq!(kept.of(2.0, |x| x + 1.0), 3.0);
    assert_eq!(kept.of(2.0, |_| unreachable!()), 3.0);
}

/// A new schedule must inherit everything, down to a partly filled tube,
/// an unfinished ramp and the next sample of air noise.
#[test]
fn a_new_copy_picks_up_the_same_note() {
    macro_rules! hand_over {
        ($name:ident, $instrument:ident, $hz:literal) => {{
            let mut voice = $name::$instrument::new(RATE);
            let mut next = $name::$instrument::new(RATE);
            let settings = $name::Settings::default();
            let mut play = Play {
                hz: $hz,
                gate: true,
                strike: true,
                seed: 483,
                ..Play::default()
            };
            assert!(!voice.copy_from(&$name::$instrument::new(44_100.0)));
            let first: Vec<_> = (0..7603)
                .map(|i| {
                    play.strike = i == 0;
                    voice.tick(&settings, &play)
                })
                .collect();
            assert!(first.iter().any(|s| s.abs() > 0.001), stringify!($instrument));
            assert!(voice.breath().used() > 0.0);
            assert!(next.copy_from(&voice));
            for i in 0..4096 {
                play.gate = i < 2048;
                assert_eq!(
                    voice.tick(&settings, &play),
                    next.tick(&settings, &play),
                    stringify!($instrument)
                );
            }
            voice.reset();
            assert_eq!(voice.breath().used(), 0.0);
            play.gate = true;
            for (i, sample) in first.into_iter().enumerate() {
                play.strike = i == 0;
                assert_eq!(voice.tick(&settings, &play), sample, stringify!($instrument));
            }
        }};
    }
    hand_over!(reed, Clarinet, 220.0);
    hand_over!(reed, BassClarinet, 110.0);
    hand_over!(saxophone, Soprano, 440.0);
    hand_over!(saxophone, Alto, 330.0);
    hand_over!(saxophone, Tenor, 220.0);
    hand_over!(saxophone, Baritone, 110.0);
    hand_over!(flute, Flute, 440.0);
    hand_over!(piccolo, Piccolo, 1175.0);
    hand_over!(recorder, Recorder, 880.0);
    hand_over!(pan_flute, PanFlute, 698.0);
    hand_over!(ocarina, Ocarina, 698.0);
    hand_over!(oboe, Oboe, 440.0);
    hand_over!(bassoon, Bassoon, 196.0);
    hand_over!(duduk, Duduk, 330.0);
    hand_over!(trumpet, Trumpet, 330.0);
    hand_over!(horn, Horn, 196.0);
    hand_over!(trombone, Trombone, 146.0);
    hand_over!(tuba, Tuba, 65.4);
}

/// The attack pressure must be the player's choice at the start of the
/// stroke. Repeating a stroke with the same seed continues its noise.
#[test]
fn changing_the_stream_waits_for_the_next_key() {
    let mut reed = reed::BassClarinet::new(RATE);
    let mut other = reed::BassClarinet::new(RATE);
    let controls = reed::Settings::default();
    let mut play = Play {
        hz: 146.83,
        gate: true,
        ..Play::default()
    };
    for i in 0..12000 {
        play.strike = i == 0;
        let change = Play {
            seed: u32::from(i > 120),
            ..play
        };
        assert_eq!(reed.tick(&controls, &play), other.tick(&controls, &change));
    }
    assert!(other.copy_from(&reed));
    let mut difference = 0.0;
    for i in 0..6000 {
        play.strike = i == 0;
        let change = Play { seed: 1, ..play };
        difference += (reed.tick(&controls, &play) - other.tick(&controls, &change)).abs();
    }
    assert!(difference > 0.01);
}

/// A vented attack holds the key's opening even if the player changes
/// the setting, then lets it fall. A low attack never opens the vent.
#[test]
fn the_bassoon_vents_only_the_selected_attacks() {
    let mut bassoon = bassoon::Bassoon::new(RATE);
    let mut settings = bassoon::Settings::default();
    let mut note = Play {
        hz: 220.0,
        gate: true,
        strike: true,
        ..Play::default()
    };
    bassoon.tick(&settings, &note);
    assert_eq!(bassoon.vent(), 1.0);
    note.strike = false;
    settings.vent = 0.2;
    for _ in 0..4800 {
        bassoon.tick(&settings, &note);
    }
    assert!((0.89..0.91).contains(&bassoon.vent()));
    for _ in 0..4800 {
        bassoon.tick(&settings, &note);
    }
    assert_eq!(bassoon.vent(), 0.0);
    note.strike = true;
    bassoon.tick(&settings, &note);
    assert_eq!(bassoon.vent(), 0.2);
    note.hz = 110.0;
    bassoon.tick(&settings, &note);
    assert_eq!(bassoon.vent(), 0.0);
}

/// Changing fingering must not set the jet in motion before a note.
/// The rest position changes, including while the bias interpolates.
#[test]
fn the_two_jets_stay_quiet_before_a_stroke() {
    let mut piccolo = piccolo::Piccolo::new(RATE);
    let mut recorder = recorder::Recorder::new(RATE);
    for hz in [1600.0, 262.0, 880.0, 1770.0] {
        let play = Play { hz, ..Play::default() };
        for _ in 0..2048 {
            assert_eq!(piccolo.tick(&piccolo::Settings::default(), &play), 0.0);
            assert_eq!(recorder.tick(&recorder::Settings::default(), &play), 0.0);
        }
    }
}

/// The jet changes direction 240 times a second. At 48 kHz it must
/// not add a click every 200 samples. Compare the curvature around
/// each change with equal windows halfway between changes.
#[test]
fn the_ocarina_does_not_sound_the_clock_that_moves_the_air() {
    let mut pipe = ocarina::Ocarina::new(RATE);
    let controls = ocarina::Settings {
        pressure: 0.63,
        breath_movement: 1.0,
        wind_noise: 0.0,
        ..ocarina::Settings::default()
    };
    let mut note = Play {
        hz: 659.25,
        gate: true,
        strike: true,
        ..Play::default()
    };
    let mut history = [0.0; 2];
    let (mut edge, mut middle) = (0.0, 0.0);
    for i in 0..96_000 {
        let sample = pipe.tick(&controls, &note);
        note.strike = false;
        let change = (sample - 2.0 * history[0] + history[1]).powi(2);
        history = [sample, history[0]];
        if i >= 9600 {
            match i % 200 {
                199 | 0..=2 => edge += change,
                99..=102 => middle += change,
                _ => (),
            }
        }
    }
    assert!(
        middle > 0.0 && edge < 1.5 * middle,
        "at the edge {edge}, between steps {middle}"
    );
}

/// The natural changes in the air agree for the same player and seed.
/// An extra movement of the jaw enters only after the note has spoken.
#[test]
fn the_baritone_can_add_vibrato_after_the_attack() {
    let mut plain = saxophone::Baritone::new(RATE);
    let mut moving = plain;
    let settings = saxophone::Settings::default();
    assert_eq!(settings.jaw_vibrato, 0.0);
    let vibrato = saxophone::Settings {
        jaw_vibrato: 12.0,
        ..settings
    };
    let mut play = Play {
        hz: 87.31,
        gate: true,
        strike: true,
        ..Play::default()
    };
    let mut difference = 0.0_f32;
    let mut power = 0.0_f32;
    for sample in 0..48_000 {
        let a = plain.tick(&settings, &play);
        let b = moving.tick(&vibrato, &play);
        play.strike = false;
        if sample < 4800 {
            assert_eq!(a, b);
        } else if sample >= 24_000 {
            difference += (a - b).powi(2);
            power += a * a;
        }
    }
    assert!(difference > 0.001 * power);
    assert_eq!(plain.breath().used(), moving.breath().used());
}
