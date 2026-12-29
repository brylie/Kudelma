//! Test the reed law and what a player can do with it.

use super::*;
use crate::{Player, Scene, find, sound};
use kudelma_analysis::tone;

/// On a low bass note changing the shelf must leave the
/// fundamental at the same phase. The correction must pass
/// the full level of the shelf, also on the higher harmonics.
#[test]
fn the_bass_shelf_changes_brightness_without_retuning_the_note() {
    const PERIOD: usize = 300;
    for rate in [22_050.0, 24_000.0, 32_000.0] {
        let hz = rate / PERIOD as f32;
        for tint in [0.0, 1.5, 4.0, 8.0, 14.0] {
            for harmonic in [1, 3, 9] {
                let mut bass = Reed::<true>::new(rate);
                let high = bass.high.share;
                let coefficient = Reed::<true>::bell_coefficient(hz, rate, high, tint, 1.0, 0.0);
                let mut before = 0.0;
                let mut after = 0.0;
                let (mut real, mut imag) = (0.0, 0.0);
                let step = std::f64::consts::TAU * f64::from(harmonic) / PERIOD as f64;
                for i in 0..6 * PERIOD {
                    let (sin, cos) = (step * i as f64).sin_cos();
                    let input = cos as f32;
                    let shelf = input + tint * bass.high.tick(input);
                    let out = f64::from(bass.align(shelf, coefficient));
                    // Measure a full cycle once both filters settle.
                    if i >= 5 * PERIOD {
                        before += f64::from(shelf).powi(2);
                        after += out * out;
                        real += cos * out;
                        imag -= sin * out;
                    }
                }
                assert!(
                    (after / before - 1.0).abs() < 0.0001,
                    "{rate} Hz, tint {tint}, harmonic {harmonic}"
                );
                if harmonic == 1 {
                    // Only the fixed pole of the shelf sets the phase.
                    let lag = ((2.0 / f64::from(high) - 1.0) * (step * 0.5).tan()).atan();
                    assert!((imag.atan2(real) + lag).abs() < 0.0001, "{rate} Hz, tint {tint}");
                }
            }
        }
    }
}

/// Put the answer back into the pressure and flow equation, including
/// reverse flow, very small openings, and a reed pressed shut.
#[test]
fn the_pressure_accounts_for_the_flow() {
    for gap in [0.0, 0.02, 0.212, 0.3752, 0.572] {
        for step in -2_000..=1_200 {
            let open = step as f32 * 0.001;
            let drop = drop_across(open, gap);
            let flow = gap * (1.0 - drop).max(0.0) * drop.abs().sqrt().copysign(drop);
            assert!((drop + flow - open).abs() < 3e-6, "gap {gap}, open {open}");
            if open >= 1.0 {
                assert_eq!(drop, open);
            }
        }
    }
}

/// Opening the reed lets the moving air take some of the
/// pressure. More supply still reaches a reed of fixed width.
/// At closure, the mouth sees the full supply again.
#[test]
fn the_pressure_at_a_fixed_opening_keeps_rising() {
    for width in [0.0, 0.212, 0.3752, 0.572] {
        let mut previous = 0.0;
        for step in 1..=1_100 {
            let supply = step as f32 * 0.001;
            let (load, loss) = player::resistance(supply, width);
            let pressure = supply - load;
            assert!(pressure > previous && load >= loss && loss >= 0.0);
            if width == 0.0 {
                assert_eq!(pressure, supply);
            }
            previous = pressure;
        }
    }
}

/// A half-second of the steady part of a keyboard note, in dB per harmonic.
fn partials(id: &str, hz: f32, velocity: f32) -> Vec<f64> {
    let mut scene = Scene::of_one_note(find(id).unwrap(), hz, 1.0, 1.0);
    scene.notes[0].velocity = velocity;
    let sound = Player::of_scene(scene, 48_000.0).play(1.0);
    tone::harmonics(&sound[24_000..], 48_000.0, f64::from(hz), 8)
}

/// The stopped cylinder favours odd harmonics. Playing more strongly
/// brings up the third harmonic, and crossing the break brings up the second.
#[test]
fn velocity_and_register_change_the_tone() {
    let soft = partials(ENTRY.id, 261.63, 0.25);
    let loud = partials(ENTRY.id, 261.63, 1.0);
    let upper = partials(ENTRY.id, 440.0, 1.0);
    assert!(loud[2] - loud[1] > 15.0);
    assert!(loud[2] - loud[0] > soft[2] - soft[0] + 10.0);
    assert!(upper[1] - upper[0] > loud[1] - loud[0] + 10.0);
    let bass = partials(BASS.id, 82.41, 1.0);
    assert!(bass[2] > bass[0] + 2.0);
}

/// A held reed can close and open again, without a new key press.
#[test]
fn easing_off_brings_back_the_same_note() {
    for entry in [ENTRY, BASS] {
        let breath = entry.controls.iter().position(|c| c.id == "breath").unwrap();
        let mut player = Player::new(find(entry.id).unwrap(), 48_000.0);
        player.press(1, 220.0, 1.0);
        let _ = player.play(0.3);
        player.set(breath, 110.0);
        let shut = player.play(0.8);
        assert!(crate::sound::peak(&shut[24_000..]) < 0.001);
        player.set(breath, 50.0);
        let back = player.play(0.6);
        assert!(crate::sound::peak(&back[14_400..]) > 0.1);
        let pitch = tone::pitch(&back[14_400..], 48_000.0, 110.0, 500.0).unwrap();
        assert!(tone::cents(pitch.hz, 220.0).abs() < 5.0);
    }
}

/// The hiss over a low note extends above the highest frequency the
/// bore clock could carry. The noise control still reaches this band.
#[test]
fn the_low_bass_keeps_air_above_the_harmonics() {
    let with = |noise| {
        let scene = Scene::parse(&format!(
            "instrument = bass-clarinet\nseconds = 1.6\nnoise = {noise}\nnote = 0 1.6 82.41 0.9"
        ))
        .unwrap();
        let held = Player::of_scene(scene, 48000.0).play(1.6);
        let bands = tone::bands(&held[24000..], 48000.0);
        let high = tone::BANDS.iter().position(|&band| band == 8000.0).unwrap();
        bands[high]
    };
    assert!(with(10) > with(0) + 12.0);
}

/// The tongue can drive the pressure above closure. The first
/// full pulses as the reed reopens still need room for other notes.
#[test]
fn an_accent_near_closure_leaves_headroom() {
    // Keep the full tuning of the low D flat. Rounding the
    // frequency changes the seeded motion of the reed.
    let low = 440.0_f32 * 2.0_f32.powf((37.0 - 69.0) / 12.0);
    for (id, hz, seed, pressure) in [
        ("reed", 349.23, 1433, 92),
        ("reed", 349.23, 1433, 93),
        ("bass-clarinet", low, 359, 88),
    ] {
        let scene = Scene::parse(&format!(
            "instrument = {id}\nseconds = 0.87\nbreath = {pressure}\ntechnique = Accent\nsupply = Endless\nseed = {seed}\nnote = 0 0.87 {hz} 1"
        ))
        .unwrap();
        let samples = Player::of_scene(scene, 48_000.0).play(0.87);
        let peak = sound::peak(&samples);
        assert!((0.2..=0.5).contains(&peak), "{id} {pressure}% gave {peak}");
    }
}

/// A reed can alternate between two cycles under a firm breath.
/// A tuner can miss this when the played pitch is still strong.
/// Read peaks half way between its harmonics with the air turned off.
#[test]
fn the_reed_does_not_double_its_period_on_loud_notes() {
    for (id, hz) in [
        ("reed", 220.0),
        ("reed", 261.63),
        ("bass-clarinet", 82.41),
        ("bass-clarinet", 440.0),
        ("bass-clarinet", 466.16),
    ] {
        for velocity in [0.90, 0.95, 1.0] {
            let scene = Scene::parse(&format!(
                "instrument = {id}\nseconds = 1.4\nnoise = 0\nnote = 0 1.4 {hz} {velocity}"
            ))
            .unwrap();
            let held = Player::of_scene(scene, 48000.0).play(1.4);
            for part in held[19_200..].as_chunks::<9_600>().0 {
                let peaks = tone::harmonics(part, 48000.0, hz * 0.5, 16);
                let loudest = |start| peaks.iter().skip(start).step_by(2).copied().fold(f64::MIN, f64::max);
                let main = loudest(1);
                let between = loudest(0);
                assert!(
                    main > -40.0 && between < main - 36.0,
                    "{id} {hz} Hz, velocity {velocity}, main {main} dB, between {between} dB"
                );
            }
        }
    }
}

/// On the bass the third harmonic comes back at the top of
/// the range. On middle C it gives way to the fundamental.
#[test]
fn the_top_of_the_bass_has_its_own_colour() {
    let balance = |hz| {
        let peaks = partials("bass-clarinet", hz, 0.9);
        peaks[2] - peaks[0]
    };
    assert!(balance(261.63) < -10.0);
    assert!(balance(440.0) > 0.0);
}

/// The third drives the sixth here. The previous clipped pulse
/// put most of that energy into the seventh and eighth instead.
#[test]
fn a_strong_high_a_on_the_bass_keeps_its_sixth_harmonic() {
    let peaks = partials(BASS.id, 440.0, 0.9);
    assert!(peaks[5] > peaks[6].max(peaks[7]) + 6.0, "{peaks:?}");
}

/// The same strong resonance used to bring out a loud A4
/// and swallow a quiet one. Try both sides of that key too.
#[test]
fn the_highest_bass_keys_respond_evenly_to_velocity() {
    let mut previous = [f64::NEG_INFINITY; 3];
    for velocity in [0.25, 0.46, 0.68, 1.0] {
        let levels = [415.3, 440.0, 466.16].map(|hz| {
            let mut scene = Scene::of_one_note(find(BASS.id).unwrap(), hz, 1.5, 1.5);
            scene.notes[0].velocity = velocity;
            let sound = Player::of_scene(scene, 48_000.0).play(1.5);
            tone::loudest(&sound, 48_000.0)
        });
        let (low, high) = levels
            .into_iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), db| {
                (lo.min(db), hi.max(db))
            });
        assert!(high - low < 3.0, "velocity {velocity} gave {levels:?}");
        for (now, before) in levels.into_iter().zip(previous) {
            assert!(now > before, "velocity {velocity} gave {now} dB after {before} dB");
        }
        previous = levels;
    }
}
