//! The plucked strings against their tables, the losses they are made from, and
//! their promises. The lab measures their sound.

use super::*;
use crate::testing::{level_at, subnormals};

const RATE: f32 = 48_000.0;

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

/// The body answers as its sum of modes says, at its peaks and next to them.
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
                level_at(RATE, &sound[from..from + len], hz * n * stretch)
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

/// A pluck that comes while the finger of the last one still lands makes no step
/// larger than that landing does, and the string is let go once.
#[test]
fn a_pluck_while_the_finger_lands_does_not_click() {
    let guitar = Settings::usual(Instrument::NylonGuitar, 110.0);
    let step = |sound: &[f32]| sound.windows(2).map(|x| (x[1] - x[0]).abs()).fold(0.0f32, f32::max);
    let landing = (LANDS * RATE) as usize;
    for from in 0..20 {
        let mut string = Plucked::new(RATE);
        let mut before = play(&mut string, &guitar, Some(1.0), true, 4_800 + 37 * from);
        let mut other = string.clone();
        let last = before.split_off(before.len() - 1);
        let once = [last.clone(), play(&mut other, &guitar, Some(1.0), true, landing - 1)].concat();
        let mut twice = last;
        twice.extend(play(&mut string, &guitar, Some(1.0), true, 60));
        twice.extend(play(&mut string, &guitar, Some(1.0), true, landing - 61));
        assert!(
            step(&twice) <= step(&once) + 1e-6,
            "{}, not {}",
            step(&twice),
            step(&once)
        );
        assert_eq!(twice, once);
        assert_eq!(string.landing, 1);
    }
}

/// When a note has died away, nothing is left that a processor is slow with.
#[test]
fn silence_is_exact() {
    for free in [true, false] {
        let lute = Settings::usual(Instrument::Lute, 440.0);
        let mut string = Plucked::new(RATE);
        let _ = play(&mut string, &lute, Some(1.0), true, 4_800);
        for second in 0..60 {
            let _ = play(&mut string, &lute, None, free, 48_000);
            let slow = subnormals(&string);
            assert!(slow.is_empty(), "{second} s: {slow:?}");
        }
    }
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

/// The string stays finite and in range at the ends of its notes and past them, with
/// every ring and every hand, at each rate, while they jump.
#[test]
fn extremes_stay_in_range() {
    for rate in [44_100.0, 48_000.0, 96_000.0] {
        for instrument in Instrument::ALL {
            let mut string = Plucked::new(rate);
            let mut highest = 0.0f32;
            for (k, hz) in [1.0, LOWEST, 440.0, HIGHEST, 30_000.0, LOWEST, HIGHEST, 60.0]
                .into_iter()
                .enumerate()
            {
                for (ring, damp) in [(0.1, 0.0), (3.0, 0.0), (3.0, 1.0), (0.1, 1.0)] {
                    let settings = Settings {
                        ring,
                        damp,
                        ..Settings::usual(instrument, hz)
                    };
                    let sound = play(&mut string, &settings, (k % 3 != 2).then_some(1.0), true, 2400);
                    assert!(sound.iter().all(|x| x.is_finite()), "{instrument:?} {hz} at {rate}");
                    highest = highest.max(top(&sound));
                }
            }

            // Far above its range a lute goes a little past 1.
            assert!((0.05..1.2).contains(&highest), "{instrument:?} at {rate}: {highest}");
        }
    }
}

/// The ring time that [`Settings::rings`] tells is the one that is heard, with a hand
/// on the string and without. The string also swings along the body, where it rings
/// longer, so late in the note it falls up to a fifth slower.
#[test]
fn the_ring_time_is_the_one_heard() {
    for (ring, damp) in [(1.0, 0.0), (0.3, 0.0), (1.0, 0.5), (1.0, 1.0)] {
        let settings = Settings {
            ring,
            damp,
            body: 0.0,
            ..Settings::usual(Instrument::NylonGuitar, 220.0)
        };
        let told = settings.rings();
        let mut string = Plucked::new(RATE);
        let quarter = (0.25 * told * RATE) as usize;
        // Long enough to tell the first partial from the second, and short enough that a
        // cent off the note does not matter.
        let long = quarter.min(9600);
        let sound = play(&mut string, &settings, Some(1.0), true, 4 * quarter);
        let fall =
            level_at(RATE, &sound[quarter..][..long], 220.0) - level_at(RATE, &sound[2 * quarter..][..long], 220.0);
        assert!(
            (12.0..16.0).contains(&fall),
            "{ring} {damp}: {fall} dB in a quarter of {told} s"
        );
    }
}

/// A new pluck forgets how hard the last one was.
#[test]
fn a_pluck_forgets_the_last() {
    for instrument in Instrument::ALL {
        let settings = Settings::usual(instrument, 220.0);
        let after = |first: f32| {
            let mut string = Plucked::new(RATE);
            let _ = play(&mut string, &settings, Some(first), true, 4800);
            play(&mut string, &settings, Some(0.5), true, 9600).split_off((LANDS * RATE) as usize)
        };
        assert_eq!(after(0.1), after(1.0), "{instrument:?}");
    }
}

/// A string pulls its bridge as much one way as the other, so a held note has no
/// steady part: less than a hundredth of its level, for each instrument and
/// technique, over its whole range.
#[test]
fn a_note_has_no_steady_part() {
    const RATE: f32 = 48_000.0;
    for instrument in [
        Instrument::NylonGuitar,
        Instrument::SteelGuitar,
        Instrument::Harp,
        Instrument::Lute,
        Instrument::Koto,
        Instrument::Kora,
    ] {
        for technique in [Technique::Normal, Technique::Harmonic, Technique::Snap] {
            for hz in [82.4, 261.6, 1046.5] {
                let settings = Settings {
                    technique,
                    ..Settings::usual(instrument, hz)
                };
                let mut string = Plucked::new(RATE);
                let sound = play(&mut string, &settings, Some(1.0), true, 24_000);
                // From the first tenth of a second, over half a second less that.
                let sound = &sound[4_800..];
                let count = sound.len() as f32;
                let mean = sound.iter().sum::<f32>() / count;
                let level = (sound.iter().map(|x| x * x).sum::<f32>() / count).sqrt();
                assert!(
                    mean.abs() < 0.01 * level,
                    "{instrument:?} {technique:?} at {hz} Hz: mean {mean}, level {level}"
                );
            }
        }
    }
}
