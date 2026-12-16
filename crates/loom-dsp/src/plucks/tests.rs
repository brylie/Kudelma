//! The plucked strings against their tables, the losses they are made from, and
//! their promises. The lab measures their sound.

use super::*;

const RATE: f32 = 48_000.0;

/// The level of `sound` near `hz`, in decibels, through a Hann window.
fn level_at(sound: &[f32], hz: f32) -> f32 {
    let turn = f64::from(TAU * hz / RATE);
    let (re, im) = sound.iter().enumerate().fold((0.0, 0.0), |(re, im), (i, x)| {
        let window = 1.0 - (core::f64::consts::TAU * i as f64 / sound.len() as f64).cos();
        let (sin, cos) = (turn * i as f64).sin_cos();
        (re + f64::from(*x) * window * cos, im + f64::from(*x) * window * sin)
    });
    20.0 * re.hypot(im).log10() as f32
}

/// `string` for `count` samples after a pluck that may land on the first.
fn play(string: &mut Plucked, settings: &Settings, pluck: Option<f32>, free: bool, count: usize) -> Vec<f32> {
    (0..count)
        .map(|i| string.tick(settings, pluck.filter(|_| i == 0), free))
        .collect()
}

/// The highest sample of `sound`.
fn top(sound: &[f32]) -> f32 {
    sound.iter().fold(0.0, |top, x| top.max(x.abs()))
}

/// The ring times follow Woodhouse's equation 8. The numbers are worked out by
/// hand from his table 1 for the open B string: 7.6 s for the first partial,
/// 3.0 s for the fifth, and 0.45 s for the twentieth.
#[test]
fn a_string_loses_as_woodhouse_says() {
    let b = GUITAR.string(246.94);
    for (n, seconds) in [(1.0, 7.6), (5.0, 3.0), (10.0, 1.5), (20.0, 0.45)] {
        let ring = b.ring(n);
        assert!((ring / seconds - 1.0).abs() < 0.05, "partial {n}: {ring} s");
    }
    let stiffness = b.make(1.0, 0.0).stiffness;
    assert!((stiffness / 7.0e-5 - 1.0).abs() < 0.03, "{stiffness}");
}

/// A stopped string is the open one made shorter, and a harp's lies between its
/// neighbours.
#[test]
fn every_note_has_a_string() {
    let a = GUITAR.string(130.81);
    assert_eq!(a.tension, 73.9);
    assert!((a.length - 0.65 * 110.0 / 130.81).abs() < 1e-5);
    let d = HARP.string(400.0);
    assert!((0.31..0.542).contains(&d.length) && (129.0..168.0).contains(&d.tension));
    for kind in Instrument::ALL.map(Instrument::kind) {
        for hz in [30.0, 100.0, 1000.0, 4000.0] {
            let string = kind.string(hz);
            assert!(string.length > 0.0 && string.ring(1.0) > 0.1, "{hz}");
        }
    }
}

/// The body answers as its sum of modes says, at and beside its peaks.
#[test]
fn the_body_answers_as_worked_out() {
    let mut body = Body::new(Instrument::NylonGuitar, RATE);
    for hz in [60.0f32, 91.0, 150.0, 205.0, 440.0, 1000.0, 3000.0] {
        body.ring.stop();
        let mut top = 0.0f32;
        for i in 0..48_000 {
            let out = body.tick((TAU * hz * i as f32 / RATE).sin(), 0.75);
            top = if i > 40_000 { top.max(out.abs()) } else { top };
        }
        let said = Instrument::NylonGuitar.voiced().answer(hz, 0.75);
        assert!((top / said - 1.0).abs() < 0.12, "{hz} Hz: {top}, not {said}");
    }
}

/// Each partial of a nylon string rings as long as its losses say, up to the
/// last point of the fit. The wound strings are within a tenth, the middle
/// partials too. The plain ones bend the other way, where the filter is one
/// pole, and are within a fifth or a little more.
#[test]
fn partials_ring_as_the_losses_say() {
    for (hz, near) in [
        (82.41f32, 0.1),
        (110.0, 0.1),
        (146.83, 0.1),
        (246.94, 0.3),
        (329.63, 0.3),
    ] {
        let string = GUITAR.string(hz);
        let make = string.make(1.0, 0.0);
        let mut wire = Wire::new(LOWEST, RATE);
        wire.set(Loop::new(make, RATE), true);
        let sound: Vec<f32> = (0..96_000)
            .map(|i| wire.tick(if i == 0 { 1.0 } else { 0.0 }, 1.0))
            .collect();
        // Long enough to tell neighbouring partials of the lowest string apart.
        let len = 4800;
        for n in (1u8..=30).map(f32::from).filter(|n| n * hz < 2600.0) {
            let stretch = ((1.0 + make.stiffness * n * n) / (1.0 + make.stiffness)).sqrt();
            let level = |from: f32| {
                let from = (from * RATE) as usize;
                level_at(&sound[from..from + len], hz * n * stretch)
            };
            let wants = string.ring(n);
            let later = (wants * 0.2).clamp(0.1, 1.5);
            let gives = 60.0 * later / (level(0.02) - level(0.02 + later));
            assert!(
                (gives / wants - 1.0).abs() < near,
                "{hz} Hz, partial {n}: {gives} s, not {wants} s"
            );
        }
    }
}

/// The middle of both knobs is each instrument's usual pluck, and their ends
/// are the softest and the hardest, and the bridge and the middle of the string.
#[test]
fn the_middle_of_a_knob_is_the_usual() {
    for instrument in Instrument::ALL {
        assert_eq!(instrument.hardness_at(0.5), instrument.usual_hardness());
        assert_eq!(instrument.place_at(0.5), instrument.usual_place());
        assert_eq!([instrument.hardness_at(0.0), instrument.place_at(0.0)], [0.0, NEAREST]);
        assert!((instrument.hardness_at(1.0) - 1.0).abs() < 1e-6);
        assert!((instrument.place_at(1.0) - 0.5).abs() < 1e-6);
    }
}

/// The instrument, the technique, the pluck, its place, and the body wait for the
/// next pluck: until then what rings goes on as it was.
#[test]
fn a_change_waits_for_the_pluck() {
    let guitar = Settings::usual(Instrument::NylonGuitar, 220.0);
    let kora = Settings {
        technique: Technique::Harmonic,
        hardness: 1.0,
        place: 0.5,
        body: 0.0,
        ..Settings::usual(Instrument::Kora, 220.0)
    };
    let mut still = Plucked::new(RATE);
    let _ = play(&mut still, &guitar, Some(1.0), true, 4800);
    let mut moved = still.clone();
    assert_eq!(
        play(&mut still, &guitar, None, true, 4800),
        play(&mut moved, &kora, None, true, 4800)
    );
    assert_eq!(moved.instrument(), Instrument::NylonGuitar);
    let plucked = play(&mut moved, &kora, Some(1.0), true, 4800);
    assert_eq!(moved.instrument(), Instrument::Kora);
    let mut fresh = Plucked::new(RATE);
    assert_eq!(plucked[200..], play(&mut fresh, &kora, Some(1.0), true, 4800)[200..]);
}

/// A string that was reset is a new one, and a copy goes on as the first does.
/// A string for another rate takes nothing.
#[test]
fn a_reset_string_is_new_and_a_copy_goes_on() {
    let harp = Settings::usual(Instrument::Harp, 330.0);
    let mut string = Plucked::new(RATE);
    let first = play(&mut string, &harp, Some(0.8), true, 3000);
    let mut copy = Plucked::new(RATE);
    assert!(copy.copy_from(&string));
    assert_eq!(copy, string);
    assert_eq!(
        play(&mut copy, &harp, None, true, 3000),
        play(&mut string, &harp, None, true, 3000)
    );
    string.reset();
    assert_eq!(string, Plucked::new(RATE));
    assert_eq!(play(&mut string, &harp, Some(0.8), true, 3000), first);
    let mut other = Plucked::new(2.0 * RATE);
    assert!(!other.copy_from(&string));
    assert_eq!(other, Plucked::new(2.0 * RATE));
}

/// The swing rises with a pluck, more for a harder one, and falls as it rings
/// out. A still string does not swing.
#[test]
fn the_swing_follows_the_string() {
    let swing = |velocity: f32, seconds: f32| {
        let mut string = Plucked::new(RATE);
        assert_eq!(string.swing(), 0.0);
        let guitar = Settings::usual(Instrument::NylonGuitar, 220.0);
        let _ = play(&mut string, &guitar, Some(velocity), true, (seconds * RATE) as usize);
        string.swing()
    };
    let [soft, hard, later] = [swing(0.3, 0.05), swing(1.0, 0.05), swing(1.0, 2.0)];
    assert!(
        soft > 0.0 && hard > 2.0 * soft && later < 0.5 * hard,
        "{soft} {hard} {later}"
    );
    for instrument in Instrument::ALL {
        let mut string = Plucked::new(RATE);
        let settings = Settings::usual(instrument, 220.0);
        assert!(
            top(&play(&mut string, &settings, Some(1.0), true, 4800)) > 0.01,
            "{instrument:?}"
        );
        assert!(
            (0.1..1.6).contains(&string.swing()),
            "{instrument:?}: {}",
            string.swing()
        );
    }
}
