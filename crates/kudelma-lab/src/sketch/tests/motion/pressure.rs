//! Compare equal notes with and without a small wave in the air.
//! See docs/research/2026-12-29-breath-and-harmonics.md.

use super::{HOP, Player, RATE, Scale, Scene, catalogue, find, frames};
use crate::scene::Lfo;

/// Level and three individual partials in dB. Use the same playing
/// gestures twice so only the change in pressure survives subtraction.
fn levels(samples: &[f32], hz: f64, harmonics: [u32; 3]) -> impl Iterator<Item = [f64; 4]> + '_ {
    frames(samples, hz, harmonics).map(move |frame| {
        let [low, middle, high] = frame.band_power.map(|p| 10.0 * p.log10());
        assert!(
            frame.shares().iter().all(|&part| part > 0.0001),
            "missing one of {harmonics:?} at {hz} Hz"
        );
        [frame.level_db(), low, middle, high]
    })
}

/// Isolate the part of each change in step with the pressure wave.
/// Give even the low notes time for a full window at the end.
pub(super) fn response(mut scene: Scene, harmonics: [u32; 3]) -> [f64; 4] {
    let hz = f64::from(scene.notes[0].hz);
    let pulse = scene.lfo.unwrap();
    let pushed = Player::of_scene(scene.clone(), RATE).play(2.85);
    scene.lfo = None;
    let plain = Player::of_scene(scene, RATE).play(2.85);

    // Skip the attack, then take exactly eight cycles at 4 Hz.
    // Use the time at the centre of each analysis window.
    let skip = RATE as usize / 2;
    let count = 2 * RATE as usize / HOP;
    let centre = skip + super::window(hz).samples() / 2;
    let mut reading = [0.0; 4];
    let mut pairs = levels(&pushed[skip..], hz, harmonics).zip(levels(&plain[skip..], hz, harmonics));
    for i in 0..count {
        let (a, b) = pairs.next().unwrap();
        let time = (centre + i * HOP) as f64 / f64::from(RATE);
        let weight = 2.0 * (std::f64::consts::TAU * f64::from(pulse.hz) * time).sin() / count as f64;
        for (sum, (p, q)) in reading.iter_mut().zip(a.into_iter().zip(b)) {
            *sum += weight * (p - q);
        }
    }
    reading
}

/// The same 1.2 percentage points on each side of the mark,
/// even on reeds whose pressure control goes past closure.
fn held(id: &str, hz: f32, pressure: f32) -> Scene {
    let index = find(id).unwrap();
    let mut scene = Scene::of_one_note(index, hz, 2.9, 3.2);
    let controls = catalogue()[index].controls;
    let index_of = |name| controls.iter().position(|c| c.id == name).unwrap();
    let supply = index_of("supply");
    let Scale::Choice(modes) = controls[supply].scale else {
        panic!("missing air supply choices")
    };
    scene.controls[supply] = modes.iter().position(|m| *m == "Endless").unwrap() as f32;
    let control = index_of("breath");
    let range = controls[control].max - controls[control].min;
    scene.controls[control] = pressure;
    scene.lfo = Some(Lfo {
        control,
        hz: 4.0,
        depth: 1.2 / range,
    });
    scene
}

/// Does the upper harmonic gain on the lower one in a short
/// swell at the player's usual pressure? Keep the opening and
/// the overall fade out of the correlation.
pub(super) fn around_peak(id: &str, hz: f32, pair: [u32; 2]) -> f64 {
    let mut scene = Scene::of_one_note(find(id).unwrap(), hz, 2.5, 2.5);
    scene.notes[0].velocity = 0.68;
    let samples = Player::of_scene(scene, RATE).play(2.5);
    let trace = frames(&samples[RATE as usize / 2..], f64::from(hz), pair)
        .map(|frame| {
            let [below, above] = frame.shares();
            assert!(below > 0.01 && above > 0.01, "weak harmonic on {id} at {hz} Hz");
            [frame.level_db(), 10.0 * (above / below).log10()]
        })
        .collect::<Vec<_>>();
    super::direction(&trace)
}

/// On middle C, the second gains on the first around the horn's
/// 480 Hz peak. At 756 Hz on the slide it is the fourth that
/// gains on the second. Use the same key and touch for both.
#[test]
fn short_swells_move_the_balance_across_each_brass_peak() {
    for (id, pair) in [("horn", [1, 2]), ("trombone", [2, 4]), ("tuba", [1, 2])] {
        let link = around_peak(id, 261.63, pair);
        assert!(link > 0.35, "{id} swell against {pair:?} balance {link:.2}");
    }
}

/// At the start of the swell scene a strong push takes weight
/// from the horn's first harmonic. On the slide the second stays
/// almost still. The whole sound and the upper ring grow in both.
#[test]
fn the_slow_return_reaches_different_parts_of_the_two_bells() {
    let mut scene = Scene::parse(include_str!("../../../../scenes/wind-swells.scene")).unwrap();
    scene.others.truncate(1);
    let samples = Player::of_scene(scene, RATE).play(8.25);
    for (offset, hz, harmonics) in [(0, 196.0, [1, 2, 6]), (5000, 174.61, [2, 5, 13])] {
        // Centre each window at the bottom or the following top
        // of the pressure wave. The two notes are five seconds apart.
        let read = |ms: usize| {
            let at = (offset + ms) * RATE as usize / 1000;
            let start = at - super::window(hz).samples() / 2;
            levels(&samples[start..], hz, harmonics).next().unwrap()
        };
        let (dip, top) = (read(1875), read(3125));
        let [level, low, middle, high] = std::array::from_fn(|i| top[i] - dip[i]);
        let base = if offset == 0 { low < -1.5 } else { low.abs() < 1.5 };
        assert!(
            base && level > 1.0 && middle > 0.5 && high > level + 3.0,
            "{hz} Hz, dip {dip:?}, top {top:?}"
        );
    }
}

/// The horn gives up some of the first harmonic. On the slide
/// and tuba even the low harmonics grow. The top must pull away
/// from the middle while the key stays down in all three cases.
#[test]
fn the_three_lower_brass_keep_their_own_response_to_a_push() {
    for pressure in [70.0, 85.0] {
        for (id, hz, harmonics) in [
            ("horn", 196.0, [1, 2, 6]),
            ("trombone", 174.61, [2, 5, 13]),
            ("tuba", 65.41, [2, 7, 18]),
        ] {
            let change = response(held(id, hz, pressure), harmonics);
            let [level, low, middle, high] = change;
            println!("{id} {hz} Hz at {pressure}% gave {change:?} dB");
            let grows = if id == "horn" { low < 0.0 } else { low > 0.006 };
            assert!(grows && (0.012..0.1).contains(&level), "{id} {pressure}% {change:?}");
            assert!(
                middle > low + 0.002 && high > middle + 0.006,
                "{id} {pressure}% {change:?}"
            );
        }
    }
}

/// The closed tube favours odd harmonics. On the bass the
/// third carries the note. On the shorter instrument the
/// second grows faster than the first as the reed beats.
#[test]
fn the_clarinets_respond_at_different_harmonics() {
    for pressure in [70.0, 85.0] {
        for (id, hz, harmonics) in [("reed", 261.63, [1, 2, 5]), ("bass-clarinet", 82.41, [3, 5, 9])] {
            let change = response(held(id, hz, pressure), harmonics);
            let [level, low, middle, high] = change;
            println!("{id} {hz} Hz at {pressure}% gave {change:?} dB");
            assert!(level > 0.025 && low > 0.0 && middle > low + 0.018, "{id} {change:?}");
            assert!(high > low + 0.025 && high > level, "{id} {change:?}");
        }
    }
}

/// Changing the colour as the reed quiets can move the pitch
/// even if the wave inside the tube keeps the same period.
#[test]
fn the_bass_clarinet_keeps_pitch_through_a_change_of_colour() {
    for hz in [69.295_65, 82.41, 110.0, 261.625_55] {
        for velocity in [0.68, 1.0] {
            let mut scene = held("bass-clarinet", hz, 64.0);
            scene.notes[0].velocity = velocity;
            let wave = scene.lfo.as_mut().unwrap();
            wave.hz = 0.4;
            wave.depth = 0.2;
            let samples = Player::of_scene(scene, RATE).play(2.4);
            let hz = f64::from(hz);
            // Follow the dip at 1.875 s, then the return.
            let ms = RATE as usize / 1000;
            for centre in (1640..=2240).step_by(40) {
                let part = &samples[(centre - 100) * ms..(centre + 100) * ms];
                let pitch = super::tone::pitch(part, f64::from(RATE), hz / 2.5, hz * 2.5).unwrap();
                let cents = super::tone::cents(pitch.hz, hz);
                assert!(
                    cents.abs() < 5.0,
                    "{hz} Hz at velocity {velocity}, {centre} ms gave {cents:.2} cents"
                );
            }
        }
    }
}

/// The same breath lifts a different pair of harmonics in
/// each cone. In particular the third can pass the second
/// in response on a low tenor note.
#[test]
fn the_saxophones_still_change_colour_near_the_top_of_a_swell() {
    for pressure in [70.0, 85.0] {
        for (id, hz, harmonics) in [
            ("soprano-sax", 440.0, [1, 2, 7]),
            ("alto-sax", 220.0, [1, 2, 11]),
            ("tenor-sax", 164.81, [2, 3, 8]),
            ("baritone-sax", 98.0, [3, 4, 7]),
        ] {
            let change = response(held(id, hz, pressure), harmonics);
            let [level, low, middle, high] = change;
            println!("{id} {hz} Hz at {pressure}% gave {change:?} dB");
            assert!(level > 0.018 && low > 0.0, "{id} {pressure}% {change:?}");
            assert!(
                middle > low + 0.009 && high > low + 0.025 && high > level + 0.005,
                "{id} {pressure}% {change:?}"
            );
        }
    }
}

/// Measure the upper partial against the lower one in one window.
/// Both have to be present for the ratio to mean anything.
pub(super) fn balance(samples: &[f32], hz: f32, harmonics: [u32; 2], ms: usize) -> f64 {
    let start = ms * RATE as usize / 1000;
    let [lower, upper] = frames(&samples[start..], f64::from(hz), harmonics)
        .next()
        .unwrap()
        .shares();
    assert!(lower > 0.001 && upper > 0.0001, "{hz} Hz at {ms} ms");
    10.0 * (upper / lower).log10()
}

/// On these quiet horn notes the octave rises past its held
/// balance. At about 80 ms it leads that balance by a few dB
/// before falling back. Check the return as well as the rise.
#[test]
fn the_octave_comes_through_as_the_horn_settles() {
    for hz in [261.63, 293.66, 329.63] {
        let mut scene = Scene::of_one_note(find("horn").unwrap(), hz, 0.7, 0.8);
        scene.notes[0].velocity = 0.25;
        let samples = Player::of_scene(scene, RATE).play(0.7);
        let [first, rising, full] = [20, 60, 400].map(|ms| balance(&samples, hz, [1, 2], ms));
        assert!(
            rising > first + 5.0 && (1.0..4.0).contains(&(rising - full)),
            "{hz} Hz gave {first}, {rising}, {full} dB"
        );
    }
}

/// The quiet tongue still softens the first few cycles. Around
/// middle C the fourth harmonic then catches up to the second
/// well before the long rise of a strong note has finished.
#[test]
fn the_quiet_trombone_finds_its_ring_early() {
    for hz in [220.0, 261.63, 293.66] {
        let mut scene = Scene::of_one_note(find("trombone").unwrap(), hz, 0.7, 0.8);
        scene.notes[0].velocity = 0.25;
        let samples = Player::of_scene(scene, RATE).play(0.7);
        let [first, rising, full] = [20, 100, 400].map(|ms| balance(&samples, hz, [2, 4], ms));
        assert!(
            rising > first + 4.0 && (rising - full).abs() < 3.5,
            "{hz} Hz gave {first}, {rising}, {full} dB"
        );
    }
}

/// In the low register the third harmonic speaks first. The ninth
/// takes much longer to reach the weight it has in the held note.
#[test]
fn the_low_bass_clarinet_opens_in_stages() {
    for hz in [69.30, 82.41] {
        let mut scene = Scene::of_one_note(find("bass-clarinet").unwrap(), hz, 0.7, 0.8);
        scene.notes[0].velocity = 0.9;
        let samples = Player::of_scene(scene, RATE).play(0.7);
        let [first, rising, full] = [40, 100, 400].map(|ms| balance(&samples, hz, [3, 9], ms));
        assert!(
            first < -23.0 && rising > first + 4.0 && full > rising + 3.0 && full > -16.0,
            "{hz} Hz gave {first}, {rising}, {full} dB"
        );
    }
}

/// Keep the gate high. The horn takes longer than the slide to
/// recover its upper edge. On the tenor the third harmonic passes
/// the second, then yields to it again as the pressure settles.
#[test]
fn a_second_push_can_rebuild_or_overshoot_the_held_sound() {
    for (id, hz, harmonics) in [
        ("horn", 196.0, [1, 6]),
        ("trombone", 174.61, [2, 13]),
        ("tenor-sax", 164.81, [2, 3]),
    ] {
        let mut scene = held(id, hz, 70.0);
        let breath = scene.lfo.take().unwrap().control;
        let mut player = Player::of_scene(scene, RATE);
        let mut samples = player.play(0.6);
        player.set(breath, 42.0);
        samples.extend(player.play(0.5));
        player.set(breath, 70.0);
        samples.extend(player.play(0.7));
        let [first, dip, rising, full] = [440, 900, 1120, 1540].map(|ms| balance(&samples, hz, harmonics, ms));
        let returns = match id {
            "horn" => full > rising + 1.0,
            "trombone" => (full - rising).abs() < 1.0,
            _ => rising > 1.0 && full < -1.0,
        };
        assert!(
            rising > dip + 4.0 && returns && (first - full).abs() < 2.0,
            "{id} gave {first}, {dip}, {rising}, {full} dB"
        );
    }
}

/// Compare the gaps between partials. A broadband change in gain
/// cannot move the ratio of the two bands. Use long windows to
/// keep even the low trombone harmonics clear of the gaps.
fn trombone_air(hz: f32, velocity: f32) -> f64 {
    let mut scene = Scene::of_one_note(find("trombone").unwrap(), hz, 1.8, 1.9);
    scene.notes[0].velocity = velocity;
    let samples = Player::of_scene(scene, RATE).play(1.8);
    let mut spectrum = super::Spectrum::new(8192);
    let mut levels = vec![0.0; spectrum.bins()];
    let step = f64::from(RATE) / spectrum.samples() as f64;
    let (mut low, mut high, mut total) = (0.0, 0.0, 0.0);
    for window in samples[(0.4 * RATE) as usize..]
        .chunks_exact(spectrum.samples())
        .take(8)
    {
        spectrum.read(window, &mut levels);
        for (k, &db) in levels.iter().enumerate() {
            let power = 10.0_f64.powf(f64::from(db) / 10.0);
            total += power;
            let frequency = k as f64 * step;
            let partial = frequency / f64::from(hz);
            if (partial - partial.round()).abs() <= 0.36 {
                continue;
            }
            if (500.0..1000.0).contains(&frequency) {
                low += power;
            } else if (2000.0..4000.0).contains(&frequency) {
                high += power;
            }
        }
    }
    assert!(low.min(high) > 1e-6 * total, "{hz} Hz, missing breath");
    10.0 * (high / low).log10()
}

/// At medium strength most of the rush comes through the bell
/// peak. With more air the higher band takes the lead.
#[test]
fn the_trombone_moves_air_up_out_of_the_bell_peak() {
    for hz in [98.0, 174.61, 261.63] {
        let medium = trombone_air(hz, 0.68);
        let strong = trombone_air(hz, 1.0);
        assert!(medium < -4.0 && strong > 0.0, "{hz} Hz gave {medium}, {strong} dB");
    }
}

/// A high alto note starts on the first harmonic. The octave
/// gains ground as the pressure rises and stays in the sound.
#[test]
fn the_alto_keeps_its_octave_at_the_top() {
    let hz = 698.46;
    let mut scene = Scene::of_one_note(find("alto-sax").unwrap(), hz, 0.7, 0.8);
    scene.notes[0].velocity = 0.68;
    let samples = Player::of_scene(scene, RATE).play(0.7);
    let [first, rising, full] = [10, 60, 400].map(|ms| balance(&samples, hz, [1, 2], ms));
    assert!(
        rising > first + 1.5 && rising > -8.0 && full > -8.0,
        "{hz} Hz gave {first}, {rising}, {full} dB"
    );
}

/// Around E3 the third reaches the second on a strong attack,
/// then falls back as the column settles.
#[test]
fn the_tenor_third_meets_the_second_then_recedes() {
    let hz = 164.81;
    let mut scene = Scene::of_one_note(find("tenor-sax").unwrap(), hz, 0.7, 0.8);
    scene.notes[0].velocity = 1.0;
    let samples = Player::of_scene(scene, RATE).play(0.7);
    let [rising, full] = [40, 400].map(|ms| balance(&samples, hz, [2, 3], ms));
    assert!(
        rising.abs() < 2.0 && full < -2.0 && rising > full + 2.5,
        "{hz} Hz gave {rising}, {full} dB"
    );
}
