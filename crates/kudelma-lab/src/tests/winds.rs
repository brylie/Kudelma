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

/// Move to the end of the lab control. A lab scene uses the player's
/// units, which can run to 100 for a share stored as 1 in a patch.
fn bend_to_limit(id: &str, hz: f32, control: &str, ratio: f64) {
    let controls = catalogue()[find(id).unwrap()].controls;
    let limit = controls.iter().find(|c| c.id == control).unwrap().max;
    bend_and_return(id, hz, control, limit, ratio);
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
        "oboe",
        "bassoon",
        "soprano-sax",
        "alto-sax",
        "tenor-sax",
        "baritone-sax",
        "duduk",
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

/// On low C the oboe favours the fifth, near 1.3 kHz. Up at E
/// the second lies there. Rolling the reed in raises the note.
#[test]
fn the_oboe_changes_which_harmonic_it_carries() {
    check_note("oboe", 261.63);
    check_note("oboe", 1661.22);
    bend_and_return("oboe", 440.0, "roll", 100.0, 1.023);
    for (hz, rank) in [(261.63, 5), (659.26, 2)] {
        let scene = Scene::of_one_note(find("oboe").unwrap(), hz, 1.0, 1.0);
        let samples = Player::of_scene(scene, RATE).play(1.0);
        let levels = tone::harmonics(&samples[24000..], 48000.0, f64::from(hz), 7);
        assert!(levels[rank - 1] > levels[0] + 8.0, "{levels:?}");
        assert_eq!(
            levels[rank - 1],
            levels.iter().copied().fold(f64::NEG_INFINITY, f64::max)
        );
    }
}

/// Varying the bocal length changes the effective length by the
/// same amount. Raising the key without the vent can let the octave
/// below through briefly, but only on the fingerings that need it.
#[test]
fn the_bassoon_vents_the_start_of_a_middle_note() {
    check_note("bassoon", 58.27);
    check_note("bassoon", 587.33);
    bend_and_return(
        "bassoon",
        392.0,
        "bocal",
        15.0,
        1.0 / (1.0 + 2.0 * 392.0 * 15.0 / 345000.0),
    );
    let play = |hz: u32, flick: u32| {
        let scene = Scene::parse(&format!(
            "instrument = bassoon\nseconds = 0.6\nflick = {flick}\nnote = 0 0.6 {hz} 1"
        ))
        .unwrap();
        Player::of_scene(scene, RATE).play(0.6)
    };
    let lower = |part: &[f32]| {
        let levels = tone::harmonics(part, 48000.0, 110.0, 6);
        levels[4] - levels[3]
    };
    let closed = play(220, 0);
    let attack = |vent| lower(&play(220, vent)[1920..5760]);
    let mut previous = lower(&closed[1920..5760]);
    assert!(previous > -10.0);
    for vent in [50, 75, 90, 100] {
        let level = attack(vent);
        assert!(level < previous, "Vent {vent}% gave {level} dB after {previous} dB");
        previous = level;
    }
    assert!(previous < -30.0);
    assert!(lower(&closed[14400..]) < -30.0);
    // G sharp 3 through E flat 4, including the gap at C sharp 4.
    for hz in [208, 220, 233, 247, 262, 277, 294, 311] {
        let vented = matches!(hz, 220 | 233 | 247 | 262 | 294);
        assert_eq!(play(hz, 0) != play(hz, 100), vented, "{hz} Hz");
    }
}

/// On a short air column the player can lower the pitch further
/// before lifting the jaw again.
#[test]
fn the_saxophones_can_fall_and_return() {
    check_note("soprano-sax", 1318.51);
    check_note("alto-sax", 138.59);
    check_note("tenor-sax", 261.63);
    check_note("baritone-sax", 65.41);
    bend_and_return("tenor-sax", 130.81, "lip", 100.0, 0.969);
    bend_and_return("tenor-sax", 659.26, "lip", 100.0, 0.859);
}

/// On the tenor, more breath brings the fundamental back on C4.
/// The lower lip can take off the edge or the player can hum a
/// second pitch, without losing the pitch at a moderate growl.
#[test]
fn the_tenor_changes_colour_in_the_middle_register() {
    let play = |velocity: f32, sub: u32, growl: u32| {
        let scene = Scene::parse(&format!(
            "instrument = tenor-sax\nseconds = 1\nsubtone = {sub}\ngrowl = {growl}\nnote = 0 1 261.63 {velocity}"
        ))
        .unwrap();
        Player::of_scene(scene, RATE).play(1.0)
    };
    let balance = |sound: &[f32]| {
        let harmonics = tone::harmonics(&sound[12000..36000], 48000.0, 261.63, 2);
        harmonics[0] - harmonics[1]
    };
    let full = play(1.0, 0, 0);
    assert!(balance(&full) > balance(&play(0.68, 0, 0)) + 5.0);
    let soft = play(1.0, 100, 0);
    let energy = |sound: &[f32]| sound[12000..36000].iter().map(|x| x * x).sum::<f32>();
    assert!(energy(&soft) < energy(&full) * 0.6);
    let rough = play(1.0, 0, 50);
    let hz = tone::pitch(&rough[24000..], 48000.0, 70.0, 590.0).unwrap().hz;
    assert!(tone::cents(hz, 261.63).abs() < 5.0);
    // The local voice near D3 produces two sidebands around the second.
    let side = |sound: &[f32]| {
        let mut spectrum = tone::Spectrum::new(8192);
        let mut bins = vec![0.0; spectrum.bins()];
        spectrum.read(&sound[24000..24000 + spectrum.samples()], &mut bins);
        let at = |hz: f32| (hz * spectrum.samples() as f32 / RATE) as usize;
        bins[at(365.0)..at(395.0)]
            .iter()
            .copied()
            .fold(f32::NEG_INFINITY, f32::max)
    };
    assert!(side(&rough) > side(&full) + 12.0);
}

/// Passing down through the playing pressure used to start a new note
/// on release. The player has already shut the reed.
#[test]
fn a_closed_reed_stays_quiet_when_the_key_comes_up() {
    for id in [
        "reed",
        "bass-clarinet",
        "oboe",
        "bassoon",
        "tenor-sax",
        "soprano-sax",
        "alto-sax",
        "baritone-sax",
        "duduk",
    ] {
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

/// The long tube favours the third. At the top the second replaces
/// it. A quiet key leaves almost all the energy at the played pitch.
#[test]
fn the_duduk_carries_a_different_harmonic_at_each_end() {
    check_note("duduk", 185.0);
    check_note("duduk", 440.0);
    let above = |hz: f32, velocity: f32| {
        let mut scene = Scene::of_one_note(find("duduk").unwrap(), hz, 1.0, 1.0);
        scene.notes[0].velocity = velocity;
        let sound = Player::of_scene(scene, RATE).play(1.0);
        let levels = tone::harmonics(&sound[19200..43200], 48000.0, f64::from(hz), 5);
        [levels[1] - levels[0], levels[2] - levels[0], levels[4] - levels[0]]
    };
    let soft = above(220.0, 0.25);
    let low = above(220.0, 1.0);
    let high = above(440.0, 1.0);
    assert!(soft.iter().all(|&level| level < -20.0));
    assert!(low[1] > low[0] + 12.0 && low[1] < -4.0);
    assert!(low[2] > soft[2] + 20.0);
    assert!(high[0] > high[1] + 12.0);
}

/// A half hole lowers D by one semitone. Widening the reed also
/// lowers it. Pinching the reed can extend the range by a tone.
#[test]
fn the_duduk_bends_with_a_finger_and_the_lips() {
    bend_and_return("duduk", 293.66, "hole", 50.0, (-1.0_f64 / 12.0).exp2());
    bend_to_limit("duduk", 220.0, "bridle", (-48.0_f64 / 1200.0).exp2());
    bend_and_return("duduk", 440.0, "lip", 200.0, (2.0_f64 / 12.0).exp2());
}

/// Keeping the hand closed lowers the same resonance. Lifting the
/// lips to the next one on a held middle C gives a separate change.
#[test]
fn the_horn_slurs_and_stops_with_one_key_down() {
    check_note("horn", 58.27);
    check_note("horn", 261.63);
    check_note("horn", 698.46);
    bend_and_return("horn", 261.96, "lip", 100.0, 7.0 / 6.0);
    bend_to_limit("horn", 261.96, "hand", 1.0 - 0.32 / 6.0);
    bend_to_limit("horn", 130.98, "hand", 1.0 - 0.32 / 3.0);
}

/// Each piston on the B flat trumpet adds a different length.
/// Taking the finger off returns the pitch while the key stays down.
#[test]
fn each_trumpet_valve_lowers_the_sounding_note() {
    for hz in [164.81, 261.63, 1174.66] {
        check_note("trumpet", hz);
    }
    for (valve, semitones) in [("first", 2.0), ("second", 1.0), ("third", 3.0)] {
        bend_and_return("trumpet", 349.23, valve, 100.0, (-semitones / 12.0_f64).exp2());
    }
}

/// First to seventh position takes about 613 mm. The F loop
/// adds a fourth and the plunger bends the same key a little.
#[test]
fn the_slide_and_trigger_move_a_trombone_note_continuously() {
    for hz in [82.41, 261.63, 523.25] {
        check_note("trombone", hz);
    }
    bend_and_return("trombone", 233.08, "slide", 181.24, (-2.0_f64 / 12.0).exp2());
    bend_and_return("trombone", 233.08, "slide", 613.0, (-6.0_f64 / 12.0).exp2());
    bend_and_return("trombone", 233.08, "trigger", 100.0, (-5.0_f64 / 12.0).exp2());
    bend_to_limit("trombone", 233.08, "plunger", 0.978);
}

/// The same hand movement changes the pitch by a smaller interval
/// with the extra tubing in use. The slide adds its length in both cases.
#[test]
fn the_f_attachment_spreads_the_positions_apart() {
    let index = find("trombone").unwrap();
    let mut scene = Scene::of_one_note(index, 233.08, 1.0, 1.0);
    for (id, value) in [("trigger", 100.0), ("slide", 181.24)] {
        let control = catalogue()[index].controls.iter().position(|c| c.id == id).unwrap();
        scene.controls[control] = value;
    }
    let audio = Player::of_scene(scene, RATE).play(1.0);
    let pitch = tone::pitch(&audio[24_000..], 48_000.0, 100.0, 200.0).unwrap();
    let shifted = 233.08 / ((5.0_f64 / 12.0).exp2() + 181.24 / 1480.0);
    assert!(tone::cents(pitch.hz, shifted).abs() < 5.0);
}

/// A tuba player can drop from C2 to its pedal, then climb back
/// from C1. The higher modes can sustain a very weak fundamental.
#[test]
fn the_tuba_slurs_to_and_from_a_pedal() {
    for hz in [32.703, 65.406, 261.63] {
        check_note("tuba", hz);
    }
    bend_and_return("tuba", 65.406, "lip", -100.0, 0.5);
    bend_and_return("tuba", 32.703, "lip", 100.0, 2.0);
    bend_and_return("tuba", 130.81, "fourth", 100.0, (-5.0_f64 / 12.0).exp2());
}

/// Press the fourth valve, then compare the two ways of taking
/// a whole step down. The extra length of the fifth corrects the
/// sharp note a first valve would give on this longer pipe.
#[test]
fn the_long_fifth_valve_reaches_low_f_in_tune() {
    let index = find("tuba").unwrap();
    let mut scene = Scene::of_one_note(index, 65.406, 1.0, 1.0);
    let at = |id| catalogue()[index].controls.iter().position(|c| c.id == id).unwrap();
    scene.controls[at("fourth")] = 100.0;
    for id in ["first", "fifth"] {
        let mut fingering = scene.clone();
        fingering.controls[at(id)] = 100.0;
        let audio = Player::of_scene(fingering, RATE).play(1.0);
        let pitch = tone::pitch(&audio[24_000..], 48_000.0, 35.0, 55.0).unwrap();
        let cents = tone::cents(pitch.hz, 43.6535);
        if id == "first" {
            assert!(cents > 40.0 && cents < 55.0);
        } else {
            assert!(cents.abs() < 5.0);
        }
    }
}

/// Take about ten readings per vibrato cycle for ten cycles.
/// The level can wander on a steady key without a regular pulse.
#[test]
fn the_pan_flute_can_add_a_regular_pulse_to_one_breath() {
    let index = find("pan-flute").unwrap();
    let control = catalogue()[index]
        .controls
        .iter()
        .position(|c| c.id == "vibrato")
        .unwrap();
    let levels = |depth| {
        let mut scene = Scene::of_one_note(index, 784.0, 2.6, 2.6);
        scene.notes[0].velocity = 0.68;
        scene.controls[control] = depth;
        let sound = Player::of_scene(scene, RATE).play(2.6);
        let (windows, _) = sound[19_200..].as_chunks::<1021>();
        let mut levels: [f64; 100] = std::array::from_fn(|i| tone::level(f64::from(rms(&windows[i]))));
        let mut along = 0.0;
        let mut across = 0.0;
        for (i, db) in levels.iter().enumerate() {
            let (s, c) = (std::f64::consts::TAU * i as f64 / 10.0).sin_cos();
            along += db * s;
            across += db * c;
        }
        let pulse = along.hypot(across) / 50.0;
        levels.sort_by(f64::total_cmp);
        (levels[95] - levels[5], pulse)
    };
    let (wander, straight) = levels(0.0);
    let (swing, vibrato) = levels(68.0);
    assert!((2.0..5.0).contains(&wander), "steady range {wander} dB");
    assert!(
        swing > wander && straight < 0.5 && vibrato > 1.0,
        "{swing} {straight} {vibrato}"
    );
}

/// Near 700 Hz the bell gives the low F a strong eighth harmonic.
/// The pressure moves it by a different amount from the third.
#[test]
fn the_baritone_bell_colours_a_held_low_f() {
    check_note("baritone-sax", 87.307);
    let mut scene = Scene::of_one_note(find("baritone-sax").unwrap(), 87.307, 2.8, 2.8);
    scene.notes[0].velocity = 0.85;
    let sound = Player::of_scene(scene, RATE).play(2.8);
    let levels = tone::envelopes(&sound[24_000..], 48_000.0, 87.307, 8, 0.02);
    let mut balance: Vec<f64> = levels.harmonics[7]
        .iter()
        .zip(&levels.harmonics[2])
        .map(|(eighth, third)| eighth - third)
        .collect();
    balance.sort_by(f64::total_cmp);
    let middle = balance[balance.len() / 2];
    let span = balance[balance.len() * 9 / 10] - balance[balance.len() / 10];
    assert!(middle.abs() < 3.0, "eighth relative to third {middle} dB");
    assert!(span > 1.0, "change in the balance {span} dB");
}

/// A soft attack takes longer to speak than a tongue stroke at the
/// same key velocity. The held notes reach the same level.
#[test]
fn the_baritone_can_ease_into_the_same_note() {
    let levels = |technique| {
        let scene = Scene::parse(&format!(
            "instrument = baritone-sax\nseconds = 1\ntechnique = {technique}\nnote = 0 1 87.307 0.85"
        ))
        .unwrap();
        let sound = Player::of_scene(scene, RATE).play(1.0);
        (rms(&sound[1440..3360]), rms(&sound[14400..33600]))
    };
    let (stroke, held) = levels("Tongued");
    let (soft, later) = levels("Soft");
    assert!(stroke > 1.5 * soft);
    assert!((held / later - 1.0).abs() < 0.01);
}

/// The high harmonics in a low G lose ground to the body resonance.
/// The same breath on an endless supply keeps its colour.
#[test]
fn the_baritone_softens_as_the_player_runs_low_on_air() {
    let change = |supply| {
        let scene = Scene::parse(&format!(
            "instrument = baritone-sax\nseconds = 3\nsupply = {supply}\nnote = 0 3 98 0.85"
        ))
        .unwrap();
        let sound = Player::of_scene(scene, RATE).play(3.0);
        let balance = |start| {
            let bands = tone::bands(&sound[start..start + 20_000], f64::from(RATE));
            let at = |hz| bands[tone::BANDS.iter().position(|&b| b == hz).unwrap()];
            at(4000.0) - at(250.0)
        };
        balance(106_000) - balance(18_000)
    };
    assert!(change("Breathe") < -1.5);
    assert!(change("Endless").abs() < 1.0);
}

/// A tuba spends air faster than a trumpet. With the same player
/// on an endless supply, only the small variations remain.
#[test]
fn a_long_note_eases_off_more_on_the_tuba() {
    let relative_level = |id, hz| {
        let note = |supply| {
            let scene = Scene::parse(&format!(
                "instrument = {id}\nseconds = 2\nsupply = {supply}\nnote = 0 2 {hz} 0.75"
            ))
            .unwrap();
            let samples = Player::of_scene(scene, RATE).play(2.0);
            rms(&samples[72_000..])
        };
        note("Breathe") / note("Endless")
    };
    let tuba = relative_level("tuba", 130.81);
    let trumpet = relative_level("trumpet", 261.63);
    assert!(tuba > 0.4 && tuba < 0.8 * trumpet);
    assert!((0.85..1.0).contains(&trumpet));
}

/// On a held low C the second harmonic swings further than the first.
/// A common volume change would leave their balance flat.
#[test]
fn flute_vibrato_moves_the_pitch_and_the_balance_of_harmonics() {
    for rate in [44_100.0_f32, 48_000.0, 96_000.0] {
        let hold = |depth| {
            let scene = Scene::parse(&format!(
                "instrument = flute\nseconds = 2.5\nvibrato = {depth}\nnote = 0 2.5 261.63 0.68"
            ))
            .unwrap();
            let audio = Player::of_scene(scene, rate).play(2.5);
            let held = &audio[(rate * 0.5) as usize..];
            let levels = tone::envelopes(held, f64::from(rate), 261.63, 2, 0.02);
            let ratios: Vec<_> = levels.harmonics[1]
                .iter()
                .zip(&levels.harmonics[0])
                .map(|(second, first)| second - first)
                .collect();
            // Subtract a local mean over one cycle to keep the slow
            // changes of a straight note out of the vibrato measurement.
            let mut balance: Vec<_> = ratios
                .windows(11)
                .map(|w| w[5] - w.iter().sum::<f64>() / 11.0)
                .collect();
            balance.sort_by(f64::total_cmp);
            let span = balance[9 * balance.len() / 10] - balance[balance.len() / 10];
            let mut bends: Vec<_> = held
                .chunks_exact((rate * 0.04) as usize)
                .map(|part| {
                    let pitch = tone::pitch(part, f64::from(rate), 245.0, 280.0).unwrap();
                    tone::cents(pitch.hz, 261.63)
                })
                .collect();
            let cycles = bends.windows(2).filter(|pair| pair[0] < 0.0 && pair[1] >= 0.0).count();
            bends.sort_by(f64::total_cmp);
            (span, bends[9 * bends.len() / 10] - bends[bends.len() / 10], cycles)
        };
        let (steady, drift, _) = hold(0);
        let (colour, bend, cycles) = hold(100);
        assert!(
            steady < 1.5 && colour > 3.0,
            "{rate} Hz, balance {steady} and {colour} dB"
        );
        assert!(
            drift < 5.0 && (12.0..32.0).contains(&bend),
            "{rate} Hz, bends {drift} and {bend} cents"
        );
        assert!((8..=12).contains(&cycles), "{rate} Hz, {cycles} cycles in two seconds");
    }
}

/// Moving the edge away from the middle of the jet brings the
/// second harmonic forward. The same key can return to its old colour.
#[test]
fn the_flute_player_can_steer_the_jet_on_a_held_note() {
    let index = find("flute").unwrap();
    let angle = catalogue()[index]
        .controls
        .iter()
        .position(|c| c.id == "angle")
        .unwrap();
    let mut player = Player::new(index, RATE);
    player.press(1, 261.63, 0.68);
    let mut aim = |value| {
        player.set(angle, value);
        let audio = player.play(0.55);
        let h = tone::harmonics(&audio[21_600..], f64::from(RATE), 261.63, 4);
        (h[1] - h[0], h[2] - h[0], h[3] - h[0])
    };
    let usual = aim(50.0);
    let middle = aim(0.0);
    let side = aim(90.0);
    let back = aim(50.0);
    assert!(middle.0 < -20.0 && middle.2 < -20.0 && middle.1 > -6.0, "{middle:?}");
    assert!(side.0 > 0.0 && side.1 < -14.0, "{side:?}");
    assert!(
        (back.0 - usual.0).abs() < 3.0 && (back.1 - usual.1).abs() < 3.0,
        "{usual:?} {back:?}"
    );
}

/// At high pressure the even and odd harmonics can add to tall
/// peaks at opposite ends of a turn. Check the loudest key in the sweep.
#[test]
fn the_flute_leaves_headroom_as_the_lips_turn() {
    for angle in [0, 30, 50, 80, 100] {
        let scene = Scene::parse(&format!(
            "instrument = flute\nseconds = 1.9\nangle = {angle}\nvibrato = 100\nnote = 0 1.9 415.30 1"
        ))
        .unwrap();
        let audio = Player::of_scene(scene, 44_100.0).play(1.9);
        let peak = sound::peak(&audio);
        assert!(peak > 0.1 && peak < 0.5, "angle {angle} peak {peak}");
    }
}

/// Firm breath brings out the fifth on the long B pipe. It can
/// brighten well before it jumps up to the next register.
#[test]
fn the_pan_flute_can_brighten_without_overblowing() {
    let relative_fifth = |pressure| {
        let scene = Scene::parse(&format!(
            "instrument = pan-flute\nseconds = 1.6\nbreath = {pressure}\nnote = 0 1.6 491.1 0.68"
        ))
        .unwrap();
        let samples = Player::of_scene(scene, RATE).play(1.6);
        let levels = tone::harmonics(&samples[19_200..], f64::from(RATE), 491.1, 5);
        levels[4] - levels[0]
    };
    let steady = relative_fifth(54);
    let firm = relative_fifth(88);
    assert!(firm > -18.0 && firm > steady + 8.0, "{steady} dB to {firm} dB");
}

/// A round pulse can miss the main resonance of a straight mute.
/// On the trombone a swell or a strong attack can delay the body.
/// Each case first showed up with one of these players.
#[test]
fn the_brass_speak_in_time_on_a_light_or_heavy_tongue() {
    let muted = "trumpet\nmute = Straight";
    for (instrument, hz, velocity, seed) in [
        (muted, 261.63, 0.25, 3044),
        (muted, 440.0, 0.25, 2328),
        (muted, 783.99, 0.25, 1),
        ("trombone", 261.63, 1.0, 1254),
        ("trombone", 523.25, 0.68, 3223),
    ] {
        let scene = Scene::parse(&format!(
            "instrument = {instrument}\nseconds = 1.8\nseed = {seed}\nnote = 0 1.8 {hz} {velocity}"
        ))
        .unwrap();
        let samples = Player::of_scene(scene, RATE).play(1.8);
        let at = tone::onset_seconds(&samples, f64::from(RATE)).unwrap();
        assert!(at < 0.1, "{instrument} {hz} Hz, seed {seed} first speaks after {at} s");
    }
}

/// Check the lowest return with players whose swells coincide
/// with it. These cases once reached up to 0.55 on pedal C.
#[test]
fn the_pedal_leaves_room_for_the_returning_wave() {
    for seed in [9488, 14321, 26135] {
        let scene = Scene::parse(&format!(
            "instrument = tuba\nseconds = 1.8\nseed = {seed}\nnote = 0 1.8 32.703195 1"
        ))
        .unwrap();
        let samples = Player::of_scene(scene, RATE).play(1.8);
        let peak = sound::peak(&samples);
        assert!(peak <= 0.5, "pedal C, seed {seed}, peak {peak:.3}");
    }
}

/// A narrower pulse can let less sound through the bell. Check
/// that the last few increases in strength still add to the level.
#[test]
fn the_low_tuba_grows_louder_through_the_last_fifth() {
    for hz in [32.703_194, 65.406_39] {
        let mut previous = f64::NEG_INFINITY;
        for velocity in [0.77, 0.85, 0.9, 0.95, 1.0] {
            let mut scene = Scene::of_one_note(find("tuba").unwrap(), hz, 1.5, 1.5);
            scene.notes[0].velocity = velocity;
            let sound = Player::of_scene(scene, RATE).play(1.5);
            let level = tone::loudest(&sound, f64::from(RATE));
            assert!(
                level > previous,
                "{hz} Hz, velocity {velocity}, {previous:.2} to {level:.2} dB"
            );
            previous = level;
        }
    }
}
