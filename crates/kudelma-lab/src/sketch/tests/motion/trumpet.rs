//! Does the player reach the overtones during the attack and on
//! an already sounding key? See docs/research/2026-12-29-trumpet-pressure.md.

use super::{
    Player, RATE, Scene, catalogue, find, frames,
    pressure::{around_peak, balance, response},
};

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
    for pressure in [70.0, 85.0] {
        let mut scene = source.clone();
        scene.controls[pulse.control] = pressure;
        let response = response(scene, [2, 9, 16]);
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
    for (hz, pair) in [(220.0, [5, 7]), (261.63, [4, 6]), (329.63, [3, 5])] {
        let link = around_peak("trumpet", hz, pair);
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

    let [first, quiet, rising, full] = [440, 900, 1120, 1540].map(|ms| balance(&samples, hz, [2, 9], ms));
    assert!(
        rising > quiet + 8.0 && full > rising + 1.0,
        "{quiet} {rising} {full} dB"
    );
    assert!((first - full).abs() < 3.0, "{first} to {full} dB");
}
