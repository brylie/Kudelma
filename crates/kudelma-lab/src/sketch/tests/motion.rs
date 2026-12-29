//! What changes on a held key with the player's controls at rest.
//! Listen beside the recordings. These checks only catch the loss
//! of movement. See docs/research/2026-12-29-moving-wind-harmonics.md.

use super::{Player, RATE, Scene, find};
use kudelma_analysis::tone::Spectrum;

/// Two independent readings from three strong harmonics. All levels
/// are differences in dB. A common change in gain cancels out.
struct Movement {
    /// Range of the upper harmonic relative to the lower one.
    span: f64,
    /// Quick movement of the middle harmonic relative to both others.
    local: f64,
    /// Mean share of power in the weakest of the three bands, in dB.
    weakest: f64,
}

/// Find each harmonic's share of the total power. A small pitch change moves its
/// peak from one bin to another. Following a single bin would count
/// this as a change in strength, especially at high frequencies.
fn fractions<const N: usize>(samples: &[f32], hz: f64, harmonics: [u32; N]) -> impl Iterator<Item = [f64; N]> + '_ {
    let rate = f64::from(RATE);
    let mut spectrum = Spectrum::new((rate * (8.0 / hz).max(0.04)).ceil() as usize);
    let size = spectrum.samples();
    let mut levels = vec![0.0; spectrum.bins()];
    let ranges = harmonics.map(|h| {
        let centre = f64::from(h);
        let bin = |part: f64| (part * hz * size as f64 / rate).ceil() as usize;
        bin(centre - 0.34)..bin(centre + 0.34)
    });
    samples.windows(size).step_by(960).map(move |frame| {
        spectrum.read(frame, &mut levels);
        let power = |levels: &[f32]| {
            levels
                .iter()
                .map(|&db| 10.0_f64.powf(f64::from(db) / 10.0))
                .sum::<f64>()
        };
        let total = power(&levels);
        ranges.each_ref().map(|bins| power(&levels[bins.clone()]) / total)
    })
}

/// Follow the balance and the middle harmonic every 20 ms.
fn movement(samples: &[f32], hz: f64, harmonics: [u32; 3]) -> Movement {
    let [bottom, middle, top] = harmonics.map(f64::from);
    // Interpolate on log frequency. A simple change of slope in
    // dB per octave cannot change the middle reading either.
    let fraction = (middle / bottom).ln() / (top / bottom).ln();
    let mut balance = Vec::new();
    let mut detail = Vec::new();
    let mut shares = [0.0; 3];
    for bands in fractions(samples, hz, harmonics) {
        for (sum, p) in shares.iter_mut().zip(bands) {
            *sum += p;
        }
        let [a, b, c] = bands.map(|p| 10.0 * p.log10());
        balance.push(c - a);
        detail.push(b - a - fraction * (c - a));
    }
    // Read every 20 ms. Subtract the line through the points
    // 100 ms before and after to remove a slow rise or fall.
    let weakest = shares.into_iter().fold(f64::INFINITY, f64::min) / balance.len() as f64;
    let changes = detail.windows(11);
    let count = changes.len();
    let power = changes.map(|w| (w[5] - 0.5 * (w[0] + w[10])).powi(2)).sum::<f64>();
    balance.sort_by(f64::total_cmp);
    let span = balance[balance.len() * 95 / 100] - balance[balance.len() * 5 / 100];
    Movement {
        span,
        local: (power / count as f64).sqrt(),
        weakest: 10.0 * weakest.log10(),
    }
}

/// Challenge the measurement with a changing level, pitch and
/// spectral slope. Only the extra movement on harmonic two counts
/// as local. Both signals have the same three frequency tracks.
#[test]
fn the_reader_separates_a_moving_peak_from_a_moving_note() {
    let read = |extra: f64| {
        let mut phase = 0.0_f64;
        let sound = (0..96_000)
            .map(|i| {
                let t = std::f64::consts::TAU * f64::from(i) / f64::from(RATE);
                let level = 0.16 + 0.07 * (3.0 * t).sin();
                let tilt = 0.8 + 0.1 * (4.0 * t).cos();
                let middle = tilt * (1.0 + extra * (5.0 * t).sin());
                phase += std::f64::consts::TAU * 261.63 * (1.0 + 0.004 * (6.0 * t).sin()) / f64::from(RATE);
                (level * (phase.sin() + middle * (2.0 * phase).sin() + tilt * tilt * (4.0 * phase).sin())) as f32
            })
            .collect::<Vec<_>>();
        movement(&sound, 261.63, [1, 2, 4])
    };
    let common = read(0.0);
    let moving = read(0.05);
    assert!(
        common.span > 3.0 && common.local < 0.03,
        "common motion {} dB",
        common.local
    );
    assert!(moving.local > 0.4, "second harmonic {} dB", moving.local);
    // An empty band can vary wildly when only the window's
    // sidelobes reach it. It cannot stand in for a harmonic.
    let pure = (0..96_000)
        .map(|i| (std::f32::consts::TAU * 220.0 * i as f32 / RATE).sin())
        .collect::<Vec<_>>();
    assert!(movement(&pure, 220.0, [1, 2, 4]).weakest < -50.0);
}

/// Check the natural movement of the body and edge on a plain key
/// press. No controller, performer vibrato or second voice helps it.
fn check_player(id: &str, hz: f32, velocity: f32, harmonics: [u32; 3], span: f64, local: f64) {
    let mut scene = Scene::of_one_note(find(id).unwrap(), hz, 2.2, 2.2);
    scene.notes[0].velocity = velocity;
    let sound = Player::of_scene(scene, RATE).play(2.2);
    let m = movement(&sound[19_200..], f64::from(hz), harmonics);
    // Print the readings with --nocapture, also on a pass. Keep the
    // same test notes when comparing two versions of an instrument.
    println!(
        "{id} {hz} Hz, velocity {velocity}, harmonics {harmonics:?}, weakest {:.1} dB, balance span {:.2} dB, local movement {:.2} dB",
        m.weakest, m.span, m.local
    );
    assert!(m.weakest > -35.0, "{id} has a missing or faint harmonic");
    assert!(
        m.span > span,
        "{id} lost the movement between the low and high harmonics"
    );
    assert!(
        m.local > local,
        "{id} lost the independent movement of the middle harmonic"
    );
}

/// The bore colours the lip differently in each register. A common
/// wobble in volume would leave the harmonic balance still.
#[test]
fn the_brass_move_between_harmonics_as_the_key_stays_down() {
    check_player("trumpet", 261.63, 0.68, [3, 5, 9], 0.9, 0.10);
    check_player("horn", 261.63, 0.68, [1, 2, 4], 1.3, 0.15);
    check_player("trombone", 196.0, 0.68, [2, 4, 8], 1.7, 0.20);
    check_player("tuba", 98.0, 0.68, [2, 4, 7], 2.7, 0.23);
}

/// The upper partials of a clarinet change even with a steady key.
/// Listen to a low bass note as well as middle C on both sizes.
#[test]
fn the_reed_moves_inside_a_held_note() {
    check_player("reed", 261.63, 1.0, [1, 4, 7], 0.92, 0.22);
    check_player("bass-clarinet", 82.41, 0.9, [3, 8, 15], 1.65, 0.35);
    check_player("bass-clarinet", 261.63, 0.9, [1, 5, 9], 1.0, 0.32);
}

/// The four players can hold the key with no cyclic vibrato.
/// The lower and upper harmonics still move against one another.
#[test]
fn the_saxophones_change_colour_on_a_straight_note() {
    check_player("soprano-sax", 440.0, 0.68, [1, 2, 4], 1.4, 0.22);
    check_player("alto-sax", 220.0, 0.68, [1, 2, 5], 2.8, 0.36);
    check_player("tenor-sax", 196.0, 0.68, [1, 2, 4], 0.78, 0.18);
    check_player("baritone-sax", 98.0, 0.68, [2, 4, 8], 2.8, 0.36);
}

/// With no deliberate vibrato the flute still changes colour. On a
/// strong low C the sixth joins the second and third. On a soft A
/// the first three harmonics carry the motion.
#[test]
fn the_flute_can_move_with_and_without_a_strong_edge() {
    check_player("flute", 261.63, 1.0, [2, 3, 6], 3.6, 1.1);
    check_player("flute", 440.0, 0.25, [1, 2, 3], 5.0, 0.66);
}

/// A high piccolo has few partials left to vary. Follow the first
/// three on A flat and on G near the top of the pipe.
#[test]
fn the_short_piccolo_still_changes_balance() {
    check_player("piccolo", 1661.22, 0.85, [1, 2, 3], 3.4, 0.67);
    check_player("piccolo", 3135.96, 0.85, [1, 2, 3], 1.6, 0.65);
}

/// The windway leaves a clear second on D5. On the stopped pipe
/// the motion lies mainly among the odd harmonics.
#[test]
fn a_fixed_windway_and_a_stopped_pipe_each_keep_their_own_motion() {
    check_player("recorder", 587.33, 1.0, [1, 2, 3], 6.0, 1.3);
    check_player("pan-flute", 491.1, 0.68, [1, 3, 5], 2.4, 1.0);
}

/// The body arrives before the upper ring. Compare the balance
/// against the second harmonic, which is already strong in all four
/// notes. The tuba needs a forceful attack for the edge to grow.
#[test]
fn the_brass_do_not_start_with_the_whole_spectrum_at_once() {
    for (id, hz, velocity, upper, minimum) in [
        ("trumpet", 261.63, 0.68, 7, 1.5),
        ("horn", 261.63, 0.68, 4, 3.0),
        ("trombone", 174.61, 0.68, 4, 5.0),
        ("tuba", 196.0, 1.0, 8, 1.25),
    ] {
        let mut scene = Scene::of_one_note(find(id).unwrap(), hz, 0.7, 0.7);
        scene.notes[0].velocity = velocity;
        let sound = Player::of_scene(scene, RATE).play(0.7);
        let ring = |start: usize| {
            let [body, edge] = fractions(&sound[start..], f64::from(hz), [2, upper]).next().unwrap();
            assert!(body > 0.001 && edge > 0.0001, "{id} missing body or edge");
            10.0 * (edge / body).log10()
        };
        // Compare frames starting 20 and 400 ms after the key.
        let change = ring(19_200) - ring(960);
        println!("{id} {hz} Hz, harmonic {upper} gains {change:.2} dB on the second");
        assert!(change > minimum, "{id} at {hz} Hz changed only {change:.2} dB");
    }
}
