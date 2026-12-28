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

/// Hold a single key. Move a control, then put it back without striking
/// again. The search covers the original note and both overblows.
fn bend_and_return(id: &str, hz: f32, control: &str, value: f32, ratio: f64) {
    let index = find(id).unwrap();
    let controls = catalogue()[index].controls;
    let at = controls.iter().position(|c| c.id == control).unwrap();
    let mut player = Player::new(index, RATE);
    player.press(1, hz, 1.0);
    for (setting, multiple) in [(controls[at].default, 1.0), (value, ratio), (controls[at].default, 1.0)] {
        player.set(at, setting);
        let samples = player.play(0.55);
        let pitch = tone::pitch(&samples[14_400..], 48_000.0, f64::from(hz) / 2.5, f64::from(hz) * 3.5).unwrap();
        let wanted = f64::from(hz) * multiple;
        assert!(
            tone::cents(pitch.hz, wanted).abs() < 5.0,
            "{id} {control} {setting} gave {} Hz, expected {wanted}",
            pitch.hz
        );
        assert!(samples.iter().all(|v| v.is_finite() && v.abs() < 1.0));
    }
}

/// Open pipes can jump to an octave. A thumb vent on a recorder
/// can do that even with no change in blowing pressure.
#[test]
fn the_octave_releases_without_a_new_attack() {
    bend_and_return("flute", 440.0, "breath", 100.0, 2.0);
    bend_and_return("piccolo", 783.99, "breath", 100.0, 2.0);
    bend_and_return("recorder", 659.26, "thumb", 100.0, 2.0);
}

/// A pan pipe tilts flat and overblows to a twelfth, not an octave.
#[test]
fn the_pan_flute_bends_and_jumps_to_the_third() {
    bend_and_return("pan-flute", 440.0, "tilt", 100.0, 2_f64.powf(-1.0 / 12.0));
    bend_and_return("pan-flute", 523.25, "breath", 100.0, 3.0);
}

/// With fixed volume and neck length the ocarina follows the square
/// root of the uncovered area. Hard blowing pulls it a little sharp.
#[test]
fn the_ocarina_bends_without_overblowing() {
    bend_and_return("ocarina", 587.33, "cover", 25.0, 0.75_f64.sqrt());
    bend_and_return("ocarina", 587.33, "breath", 100.0, 1.045);
}

/// Check low and high notes, including an almost half-sample lag.
#[test]
fn jets_and_the_cavity_hold_tuning_and_colour() {
    check_note("flute", 261.63);
    check_note("piccolo", 4186.01);
    check_note("recorder", 587.33);
    check_note("pan-flute", 2093.0);
    check_note("ocarina", 440.0);
}

/// The upper partials of a straight piccolo carry a different balance
/// from the tapered bore. The straight bore favours the third on G5.
#[test]
fn the_piccolo_bore_changes_the_odd_and_even_balance() {
    let played = |bore: &str| {
        let scene = Scene::parse(&format!(
            "instrument = piccolo\nseconds = 1\nbore = {bore}\nnote = 0 1 784 1"
        ))
        .unwrap();
        let samples = Player::of_scene(scene, RATE).play(1.0);
        let levels = tone::harmonics(&samples[24_000..], 48_000.0, 784.0, 3);
        (levels[1] - levels[0], levels[2] - levels[0])
    };
    let (second, third) = played("Tapered");
    let (straight_second, straight_third) = played("Straight");
    assert!(straight_second < second - 5.0);
    assert!(straight_third > third + 5.0);
}

/// A sparse reflection once let a short whistle near 11 kHz take
/// over as the player returned from the octave. Check each short
/// window rather than averaging the whistle into the whole note.
#[test]
fn the_flute_does_not_whistle_on_the_way_down() {
    let scene =
        Scene::parse("instrument = flute\nseconds = 4\nsupply = Endless\nlfo = breath 0.5 0.5\nnote = 0 4 440 1")
            .unwrap();
    let samples = Player::of_scene(scene, RATE).play(4.0);
    let mut spectrum = tone::Spectrum::new(1024);
    let mut levels = vec![0.0; spectrum.bins()];
    let high = (8000.0 * spectrum.samples() as f32 / RATE).ceil() as usize;
    for part in samples.windows(spectrum.samples()).step_by(512) {
        spectrum.read(part, &mut levels);
        assert!(levels[high..].iter().all(|&x| x < -35.0));
    }
}

/// Each wind player gets a stream of their own, also in unison.
/// The seed is a whole number and changes the stream on a new attack.
#[test]
fn a_player_keeps_one_stream_until_the_next_attack() {
    for id in [
        "reed",
        "bass-clarinet",
        "flute",
        "piccolo",
        "pan-flute",
        "recorder",
        "ocarina",
    ] {
        let entry = catalogue()[find(id).unwrap()];
        let seed = entry.controls.iter().position(|c| c.id == "seed").unwrap();
        let hz = entry.pitches[entry.pitches.len() / 2];
        let play = |voice, initial, change| {
            let mut instrument = (entry.make)(RATE);
            let mut controls: Vec<_> = entry.controls.iter().map(|c| c.default).collect();
            controls[seed] = initial;
            (0..24000)
                .map(|i| {
                    if i == 4000 {
                        controls[seed] = change;
                    }
                    instrument.tick(&Play {
                        voice,
                        hz,
                        gate: true,
                        strike: i == 0 || i == 12000,
                        velocity: 1.0,
                        controls: &controls,
                    })
                })
                .collect::<Vec<_>>()
        };
        let first = play(0, 1.0, 1.0);
        let second = play(1, 1.0, 1.0);
        let changed = play(0, 1.0, 7.0);
        assert_eq!(first, play(0, 1.0, 1.0), "{id}");
        assert_ne!(first[..12000], second[..12000], "{id}");
        assert_eq!(first[..12000], changed[..12000], "{id}");
        assert_ne!(first[12000..], changed[12000..], "{id}");
    }
}

/// A stored seed has an exact value. A chord in unison keeps
/// the same streams at the three block sizes used in the study.
#[test]
fn a_seed_is_whole_and_a_chord_does_not_depend_on_the_block() {
    let source = "instrument = reed\nseconds = 0.6\nseed = 137\nnote = 0 0.6 261.63 0.5\nnote = 0 0.6 261.63 0.5";
    assert!(Scene::parse(&source.replace("137", "137.5")).is_err());
    let scene = Scene::parse(source).unwrap();
    let play = |block| {
        let mut player = Player::of_scene(scene.clone(), RATE);
        let mut sound = vec![0.0; 28800];
        for part in sound.chunks_mut(block) {
            player.fill(part);
        }
        sound
    };
    let one = play(1);
    assert!(sound::peak(&one) > 0.01);
    assert_eq!(one, play(77));
    assert_eq!(one, play(512));
}

/// Passing down through the playing pressure used to start a new note
/// on release. The player has already shut the reed.
#[test]
fn a_closed_reed_stays_quiet_when_the_key_comes_up() {
    for id in ["reed", "bass-clarinet"] {
        let scene = Scene::parse(&format!(
            "instrument = {id}\nseconds = 1.5\nbreath = 110\nnote = 0 1 330 1"
        ))
        .unwrap();
        let sound = Player::of_scene(scene, RATE).play(1.5);
        assert!(sound::peak(&sound[36000..]) < 0.001, "{id}");
    }
}

/// A key release lets the upper register die away. Reducing the
/// pressure while holding the same key can still give the lower note.
#[test]
fn an_overblown_pipe_ends_in_the_upper_register() {
    for (id, multiple) in [("flute", 2), ("piccolo", 2), ("recorder", 2), ("pan-flute", 3)] {
        let scene = Scene::parse(&format!(
            "instrument = {id}\nseconds = 1.5\nbreath = 100\nnote = 0 1 784 1"
        ))
        .unwrap();
        let sound = Player::of_scene(scene, RATE).play(1.5);
        let tail = &sound[48000..49440];
        let levels = tone::harmonics(tail, 48000.0, 784.0, 3);
        assert!(levels[multiple - 1] > levels[0] + 12.0, "{id} {levels:?}");
        assert!(sound::peak(&sound[64800..]) < 0.005, "{id}");
    }
}
