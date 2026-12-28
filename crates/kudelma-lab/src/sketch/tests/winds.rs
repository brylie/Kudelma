//! Check the stricter wind limits at notes where the models can go wrong.
//! The lab report and the studies cover the rest of the range.

use super::*;
use crate::{report, sound};
use kudelma_analysis::tone;

/// Check a keyboard note at both strengths. The rate comparison uses the
/// same window and octave bands as the lab report.
fn check_note(id: &str, hz: f32) {
    for velocity in [report::SOFT, 1.0] {
        let mut scene = Scene::of_one_note(find(id).unwrap(), hz, 1.5, 1.5);
        scene.notes[0].velocity = velocity;
        let render = |rate| {
            let sound = Player::of_scene(scene.clone(), rate).play(1.5);
            let rate = f64::from(rate);
            let case = format!("{id} {hz} Hz, velocity {velocity} at {rate} Hz");
            let body = &sound[(1.2 * rate) as usize..(1.4 * rate) as usize];
            let wanted = f64::from(hz);
            let pitch = tone::pitch(body, rate, wanted / 2.5, wanted * 2.5).expect(&case);
            assert!(tone::cents(pitch.hz, wanted).abs() < 5.0, "{case} at {} Hz", pitch.hz);
            let peak = sound::peak(&sound);
            assert!(peak > 0.001 && peak <= 0.5, "{case} peak {peak}");
            if hz >= 261.63 {
                assert!(tone::onset_seconds(&sound, rate).expect(&case) < 0.1, "{case}");
            }
            tone::bands(&sound, rate)
        };
        let reference = render(RATE);
        let top = reference.iter().copied().fold(f64::MIN, f64::max);
        for rate in report::OTHER_RATES {
            for ((band, before), after) in tone::BANDS.into_iter().zip(reference).zip(render(rate)) {
                if before > top - 30.0 {
                    assert!((before - after).abs() <= 1.5, "{id} {hz} at {rate}, {band} Hz band");
                }
            }
        }
    }
}

/// Check the top of the clarinet and the low F near an octave band edge.
#[test]
fn the_two_clarinets_hold_their_pitch_and_colour() {
    check_note("reed", 1046.5);
    check_note("bass-clarinet", 440.0 * 2.0_f32.powf(-28.0 / 12.0));
}
