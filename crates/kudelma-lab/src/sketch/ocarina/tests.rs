//! An ocarina wavers even while the player holds a key.

use crate::instrument::find;
use crate::player::Player;
use crate::scene::Scene;
use kudelma_analysis::tone;

/// A sustained A with a chosen amount of movement and hiss.
fn hold(movement: u32, noise: u32) -> Vec<f32> {
    let index = find("ocarina").unwrap();
    let mut scene = Scene::of_one_note(index, 440.0, 3.0, 3.0);
    for (name, value) in [("movement", movement), ("noise", noise)] {
        let control = super::ENTRY.controls.iter().position(|c| c.id == name).unwrap();
        scene.controls[control] = value as f32;
    }
    Player::of_scene(scene, 48_000.0).play(3.0)
}

/// Level span excluding the highest and lowest 5% of the windows.
/// The window covers 22 whole cycles of an unbent A.
fn span(sound: &[f32]) -> f64 {
    let (windows, _) = sound[19_200..].as_chunks::<2400>();
    let mut db: Vec<_> = windows
        .iter()
        .map(|part| {
            let square: f64 = part.iter().map(|&x| f64::from(x).powi(2)).sum();
            tone::level((square / part.len() as f64).sqrt())
        })
        .collect();
    db.sort_by(f64::total_cmp);
    db[db.len() * 95 / 100] - db[db.len() * 5 / 100]
}

/// A still finger leaves irregular changes of level. The movement
/// can be reduced independently of the noise and repeats exactly.
#[test]
fn the_held_note_breathes() {
    let still = span(&hold(0, 0));
    let live = hold(50, 0);
    assert_eq!(live, hold(50, 0));
    let moving = span(&live);
    assert!(
        still < 0.5 && (1.0..4.5).contains(&moving),
        "level spans {still} and {moving} dB"
    );
    let pitch = tone::pitch(&live[57_600..67_200], 48_000.0, 175.0, 1100.0).unwrap();
    assert!(tone::cents(pitch.hz, 440.0).abs() < 5.0);
}

/// A broad quiver can reach the deeper dips in the recorded notes.
/// Even at full travel the held key keeps sounding through the dips.
#[test]
fn a_player_can_let_the_air_fall_away_and_recover() {
    let ordinary = span(&hold(50, 0));
    let wide = hold(100, 0);
    let depth = span(&wide);
    assert!(depth > 2.0 * ordinary && depth > 6.0, "{depth} dB");
    let (windows, _) = wide[19_200..].as_chunks::<2400>();
    for window in windows {
        assert!(window.iter().any(|x| x.abs() > 0.01));
    }
}

/// Residual energy grows in the band above the tone with Wind noise.
/// Even with the extra air the pitched component still stands out.
#[test]
fn the_hiss_can_be_moved_on_its_own() {
    let band = |noise| {
        let held = hold(0, noise);
        // A cut through a loud sine leaks into the test band. Taper
        // the ends so we measure the hiss and not the cut.
        let mut tail = held[19_200..].to_vec();
        let step = std::f32::consts::TAU / tail.len() as f32;
        for (i, sample) in tail.iter_mut().enumerate() {
            *sample *= 0.5 - 0.5 * (step * i as f32).cos();
        }
        let bands = tone::bands(&tail, 48_000.0);
        let at = |hz: f64| bands[tone::BANDS.iter().position(|&b| b == hz).unwrap()];
        at(4000.0) - at(500.0)
    };
    let air = band(18);
    assert!(air > band(0) + 10.0 && air < -20.0, "{air} dB");
    assert!(band(75) > air + 6.0);
}
