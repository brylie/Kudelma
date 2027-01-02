//! Measurements on the body before the kit's one-shot envelope.
use super::*;
use crate::testing::{level_at, rms, subnormals};

const RATE: f32 = 48000.0;
const VOICES: [Voice; 6] = [
    Voice::Low,
    Voice::High,
    Voice::Cowbell,
    Voice::Claves,
    Voice::ClavesII,
    Voice::Woodblock,
];

/// A full stroke at the usual tuning.
fn strike(voice: Voice) -> Strike {
    Strike {
        voice,
        hz: voice.tune(),
        velocity: 1.0,
        hardness: 0.5,
        position: 0.5,
    }
}

/// The first quarter second of one stroke.
fn play(hit: Strike, mute: f32) -> Vec<f32> {
    let mut body = Body::new(RATE);
    body.strike(hit, mute);
    (0..12000).map(|_| body.tick(mute)).collect()
}

/// A damped mode loses 60 dB in its stated lifetime. Compare two
/// equal windows 128 ms apart on the low bell's 1.28 s first mode.
#[test]
fn the_low_bell_loses_six_db_in_a_tenth_of_its_lifetime() {
    let x = play(strike(Voice::Low), 0.0);
    let loss = level_at(RATE, &x[480..4320], 1047.0) - level_at(RATE, &x[6624..10464], 1047.0);
    assert!((loss - 6.0).abs() < 0.1, "{loss}");
}

/// Both pairs keep their measured intervals under transposition.
#[test]
fn tune_moves_both_bells_and_both_pairs() {
    for (voice, main) in [
        (Voice::Low, 1047.0),
        (Voice::High, 1486.0),
        (Voice::Claves, 2000.0),
        (Voice::ClavesII, 2352.0),
    ] {
        let s = strike(voice);
        let x = play(Strike { hz: s.hz * 1.5, ..s }, 0.0);
        let level = |hz| level_at(RATE, &x[2400..7200], hz);
        // The broad contact also excites the original pitch. Check
        // contrast and locate the peak within a few Hz of the new one.
        let target = main * 1.5;
        assert!(level(target) > level(main) + 24.0, "{voice:?}");
        for offset in [-4.0, 4.0] {
            assert!(level(target) > level(target + offset), "{voice:?}");
        }
    }
}

/// A softer contact attenuates the high modes relative to the body.
#[test]
fn the_contact_and_the_point_change_the_colour() {
    for (voice, low, high) in [
        (Voice::Low, 1047.0, 6811.0),
        (Voice::High, 1486.0, 11066.0),
        (Voice::Cowbell, 460.0, 5860.0),
        (Voice::Claves, 2000.0, 4500.0),
        (Voice::ClavesII, 2352.0, 5660.0),
        (Voice::Woodblock, 1390.0, 3632.0),
    ] {
        let balance = |hardness, position| {
            let sound = play(
                Strike {
                    hardness,
                    position,
                    ..strike(voice)
                },
                0.0,
            );
            let at = |hz| level_at(RATE, &sound[..1920], hz);
            at(high) - at(low)
        };
        let brighter = balance(1.0, 0.5) - balance(0.0, 0.5);
        assert!(brighter > 1.0, "{voice:?} {brighter}");
        if voice == Voice::Woodblock {
            assert!(balance(0.5, 0.0) > balance(0.5, 1.0) + 20.0);
        }
    }
}

/// Mute suppresses the low tone before the metallic contact disappears.
/// Pressure after a strike removes energy even if the player lets go.
#[test]
fn a_muted_bell_keeps_the_stick_over_a_quieter_low_mode() {
    let s = strike(Voice::Cowbell);
    let open = play(s, 0.0);
    let closed = play(s, 1.0);
    let change = |hz| level_at(RATE, &closed[..1920], hz) - level_at(RATE, &open[..1920], hz);
    // The muted stroke keeps some low weight under the tap.
    assert!((-14.0..-10.0).contains(&change(460.0)));
    assert!(change(5860.0) > 6.0);
    let mut body = Body::new(RATE);
    body.strike(s, 0.0);
    let pressed: Vec<_> = (0..open.len())
        .map(|i| body.tick(if (1200..8400).contains(&i) { 1.0 } else { 0.0 }))
        .collect();
    assert_eq!(&open[..1200], &pressed[..1200]);
    assert!(rms(&pressed[8400..]) < 0.25 * rms(&open[8400..]));
}

/// No mode above the common band survives a new tuning. Clearing the
/// body also clears an unfinished contact.
#[test]
fn upper_modes_are_removed_and_reset_forgets_the_stick() {
    for rate in [44100.0, 48000.0, 96000.0] {
        let mut body = Body::new(rate);
        let s = strike(Voice::High);
        body.strike(s, 0.0);
        for _ in 0..50 {
            body.tick(0.0);
        }
        assert!(body.ring.height(7) > 0.001);
        body.strike(Strike { hz: s.hz * 2.0, ..s }, 0.0);
        assert_eq!(body.ring.height(7), 0.0);
        body.reset();
        assert_eq!(body, Body::new(rate));
        assert_eq!(body.tick(0.0), 0.0);
    }
}

/// Ending a stroke clears all motion but keeps the next noise draw.
#[test]
fn silence_keeps_the_contact_stream_at_its_current_position() {
    let mut body = Body::new(RATE);
    body.reseed(11537);
    body.strike(strike(Voice::Claves), 0.0);
    for _ in 0..48 {
        body.tick(0.0);
    }
    let mut expected = Body::new(RATE);
    assert_ne!(body.contact.seed, 11537);
    expected.reseed(body.contact.seed);
    body.silence();
    assert_eq!(body, expected);
}

/// A rapid roll stays finite and a long silence leaves exact zero.
#[test]
fn repeated_strikes_die_away() {
    for voice in VOICES {
        let mut body = Body::new(RATE);
        for i in 0..4800 {
            if i % 96 == 0 {
                body.strike(strike(voice), 0.0);
            }
            assert!(body.tick(0.0).abs() < 2.0);
        }
        for _ in 0..200000 {
            body.tick(0.0);
        }
        assert!(body.ring.is_still(), "{voice:?}");
        assert!(subnormals(&body).is_empty());
    }
}

/// Only the short, broad contact depends on the stream. Let it die
/// away and compare the tonal motion sample for sample.
#[test]
fn the_stick_attack_has_a_seeded_contact() {
    for voice in VOICES {
        let render = |seed| {
            let mut body = Body::new(RATE);
            body.reseed(seed);
            let mute = if voice == Voice::Cowbell { 1.0 } else { 0.0 };
            body.strike(strike(voice), mute);
            let audio: Vec<_> = (0..67200).map(|_| body.tick(mute)).collect();
            body.reset();
            assert_eq!(body, Body::new(RATE));
            audio
        };
        let a = render(1);
        assert_eq!(a, render(1));
        let b = render(11537);
        if voice != Voice::Low {
            let residual = |offset| {
                let difference: Vec<_> = (offset..offset + 480).map(|i| a[i] - b[i]).collect();
                rms(&difference)
            };
            assert!(residual(0) > 0.01 && residual(0) > 10.0 * residual(7200), "{voice:?}");
            assert_eq!(&a[62400..], &b[62400..]);
        } else {
            assert_eq!(a, b);
        }
    }
}

/// Preserve the longer high bell without changing the low one.
#[test]
fn the_high_bell_keeps_its_tone_after_the_stick() {
    let x = play(strike(Voice::High), 0.0);
    let loss = level_at(RATE, &x[2880..5760], 1486.0) - level_at(RATE, &x[8640..11520], 1486.0);
    assert!((7.9..9.3).contains(&loss), "{loss}");
}

/// Compare absolute partial levels in equal 24 ms windows. A shared
/// volume change cannot lift one tone while another falls away.
#[test]
fn the_high_bell_opens_up_on_the_two_lighter_strokes() {
    for velocity in [1.0 / 3.0, 2.0 / 3.0, 1.0] {
        let x = play(
            Strike {
                velocity,
                ..strike(Voice::High)
            },
            0.0,
        );
        let at = |ms: usize, hz| level_at(RATE, &x[48 * ms..48 * (ms + 24)], hz);
        if velocity < 1.0 {
            assert!(at(20, 3280.0) > at(0, 3280.0) + 2.0);
            assert!(at(20, 1486.0) < at(0, 1486.0));
            assert!(at(210, 3280.0) > at(210, 1486.0));
        } else {
            assert!(at(210, 3280.0) < at(210, 1486.0) - 30.0);
        }
    }
}

/// A higher tone of the open cowbell takes time to reach full strength.
#[test]
fn the_open_cowbell_rings_after_the_stick() {
    let x = play(strike(Voice::Cowbell), 0.0);
    let at = |ms: usize| level_at(RATE, &x[48 * ms..48 * (ms + 24)], 4145.0);
    assert!(at(20) > at(0) + 2.0);
    assert!(at(120) < at(20) - 5.0);
}
