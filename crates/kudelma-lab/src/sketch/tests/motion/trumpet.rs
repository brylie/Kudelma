//! Does the player reach the overtones during the attack and on
//! an already sounding key? See docs/research/2026-12-29-trumpet-pressure.md.

use super::{HOP, Player, RATE, Scene, catalogue, find, frames};

/// Level and three individual partials in dB. Use the same playing
/// gestures twice so only the change in pressure survives subtraction.
fn levels(samples: &[f32], hz: f64) -> impl Iterator<Item = [f64; 4]> + '_ {
    frames(samples, hz, [2, 9, 16]).map(|frame| {
        let [low, middle, high] = frame.band_power.map(|p| 10.0 * p.log10());
        assert!(
            frame.shares().iter().all(|&part| part > 0.0001),
            "missing trumpet partial"
        );
        [frame.level_db(), low, middle, high]
    })
}

/// Measure the part of each change in step with the pressure wave.
/// An unrelated wobble, a steady gain or a reversal should fail.
#[test]
fn a_small_push_brightens_a_strong_note_even_above_normal_pressure() {
    let source = Scene::parse(include_str!("../../../../scenes/trumpet-pressure.scene")).unwrap();
    let pulse = source.lfo.unwrap();
    let entry = catalogue()[source.instrument];
    assert_eq!(entry.id, "trumpet");
    assert_eq!(entry.controls[pulse.control].id, "breath");
    assert_eq!(source.controls[pulse.control], 70.0);
    assert_eq!((pulse.hz, pulse.depth), (4.0, 0.012));
    let hz = f64::from(source.notes[0].hz);
    for pressure in [70.0, 85.0] {
        let mut scene = source.clone();
        scene.controls[pulse.control] = pressure;
        let pushed = Player::of_scene(scene.clone(), RATE).play(2.6);
        scene.lfo = None;
        let plain = Player::of_scene(scene, RATE).play(2.6);

        // Skip the attack, then take exactly eight cycles at 4 Hz.
        // Use the time at the centre of each analysis window.
        let skip = RATE as usize / 2;
        let count = 2 * RATE as usize / HOP;
        let centre = skip + super::window(hz).samples() / 2;
        let mut response = [0.0; 4];
        let pairs = levels(&pushed[skip..], hz).zip(levels(&plain[skip..], hz));
        for (i, (a, b)) in pairs.take(count).enumerate() {
            let time = (centre + i * HOP) as f64 / f64::from(RATE);
            let weight = 2.0 * (std::f64::consts::TAU * f64::from(pulse.hz) * time).sin() / count as f64;
            for (sum, (p, q)) in response.iter_mut().zip(a.into_iter().zip(b)) {
                *sum += weight * (p - q);
            }
        }
        let [level, low, middle, high] = response;
        assert!((0.020..0.15).contains(&level), "{pressure}% gave {response:?} dB");
        assert!(
            low > 0.010 && middle > low + 0.02 && high > middle + 0.015,
            "{pressure}% gave {response:?} dB"
        );
    }
}

/// On each key, choose two harmonics on either side of the
/// 1.32 kHz peak. A short swell should bring the upper one forward
/// even when the lower one sits on a strong return from the bell.
#[test]
fn the_peak_moves_past_the_middle_harmonics_on_a_swell() {
    let trumpet = find("trumpet").unwrap();
    for (hz, pair) in [(220.0, [5, 7]), (261.63, [4, 6]), (329.63, [3, 5])] {
        let mut scene = Scene::of_one_note(trumpet, hz, 2.5, 2.5);
        scene.notes[0].velocity = 0.68;
        let samples = Player::of_scene(scene, RATE).play(2.5);
        let trace = frames(&samples[RATE as usize / 2..], f64::from(hz), pair)
            .map(|frame| {
                let [below, above] = frame.shares();
                assert!(below > 0.01 && above > 0.01, "weak harmonic at {hz} Hz");
                [frame.level_db(), 10.0 * (above / below).log10()]
            })
            .collect::<Vec<_>>();
        let link = super::direction(&trace);
        assert!(link > 0.0, "{hz} Hz, swell against {pair:?} balance {link:.2}");
    }
}

/// A lower note catches, eases, then gains its full edge. On a
/// forceful high note the upper ring can arrive much sooner.
#[test]
fn the_early_burst_and_the_sustained_edge_have_different_timing() {
    let attack = |hz: f32, harmonics| {
        let scene = Scene::of_one_note(find("trumpet").unwrap(), hz, 0.7, 0.7);
        let samples = Player::of_scene(scene, RATE).play(0.7);
        [20, 60, 340].map(|ms| {
            let start = ms * RATE as usize / 1000;
            let frame = frames(&samples[start..], f64::from(hz), harmonics).next().unwrap();
            let [body, upper] = frame.shares();
            assert!(body > 0.001 && upper > 0.0001);
            (frame.level_db(), 10.0 * (upper / body).log10())
        })
    };
    let [(early, burst), (later, dip), (_, full)] = attack(261.63, [2, 9]);
    assert!(early > later + 0.25, "lost the early swell of middle C");
    assert!(burst > dip + 2.0 && full > burst + 1.0, "{burst} {dip} {full} dB");
    let [_, (_, bright), (_, held)] = attack(880.0, [1, 4]);
    assert!((held - bright).abs() < 2.0, "upper A still {bright} against {held} dB");
}

/// Keep the gate up. As the player returns to the original
/// pressure, the upper ring still takes time to follow.
#[test]
fn the_colour_returns_after_a_dip_without_another_strike() {
    let source = Scene::parse(include_str!("../../../../scenes/trumpet-pressure.scene")).unwrap();
    let breath = source.lfo.unwrap().control;
    let hz = source.notes[0].hz;
    let mut player = Player::of_scene(source, RATE);
    player.set_lfo(None);
    player.set(breath, 60.0);
    let mut samples = player.play(0.6);
    player.set(breath, 40.0);
    samples.extend(player.play(0.5));
    player.set(breath, 60.0);
    samples.extend(player.play(0.6));

    let [first, quiet, rising, full] = [440, 900, 1120, 1540].map(|ms| {
        let start = ms * RATE as usize / 1000;
        let [body, upper] = frames(&samples[start..], f64::from(hz), [2, 9])
            .next()
            .unwrap()
            .shares();
        assert!(body > 0.001 && upper > 0.0001);
        10.0 * (upper / body).log10()
    });
    assert!(
        rising > quiet + 8.0 && full > rising + 1.0,
        "{quiet} {rising} {full} dB"
    );
    assert!((first - full).abs() < 3.0, "{first} to {full} dB");
}
