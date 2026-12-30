//! What changes on a held key with the player's controls at rest.
//! Listen beside the recordings. These checks catch a loss or reversal
//! of movement. See docs/research/2026-12-29-moving-wind-harmonics.md.

mod clarinets;
mod pressure;
mod trumpet;

use super::{Player, RATE, Scene, catalogue, find};
use crate::instrument::Scale;
use kudelma_analysis::tone::{self, Spectrum};

/// Two independent readings from three strong harmonics. All levels
/// are differences in dB. A common change in gain cancels out.
struct Movement {
    /// Range of the upper harmonic relative to the lower one.
    span: f64,
    /// Quick movement of the middle harmonic relative to both others.
    local: f64,
    /// Movement of the upper against the lower that a straight
    /// response to level does not explain, on two time scales.
    fast_db: f64,
    slow_db: f64,
    /// Do brief swells also brighten the sound?
    direction: f64,
    /// Mean share of power in the weakest of the three bands, in dB.
    weakest: f64,
}

/// Readings from one window. The level and centre let us ask
/// whether the same swell brightens or darkens a note.
struct Frame<'a, const N: usize> {
    samples: &'a [f32],
    band_power: [f64; N],
    total_power: f64,
    centre: f64,
}

impl<const N: usize> Frame<'_, N> {
    /// Level of the whole window in dB.
    fn level_db(&self) -> f64 {
        10.0 * self.total_power.log10()
    }

    /// The fraction of this window's power in each harmonic.
    /// Use the raw powers when the levels between windows matter.
    fn shares(&self) -> [f64; N] {
        self.band_power.map(|p| p / self.total_power)
    }
}

/// One reading every 20 ms at the test rate.
const HOP: usize = 960;

/// Use at least 40 ms and eight periods to resolve nearby partials.
/// The reader rounds up to the next power of two.
fn window(hz: f64) -> Spectrum {
    Spectrum::new((f64::from(RATE) * (8.0 / hz).max(0.04)).ceil() as usize)
}

/// Sum power around each harmonic. A small pitch change moves its
/// peak from one bin to another. Following a single bin would count
/// this as a change of strength, especially at high frequencies.
fn frames<const N: usize>(samples: &[f32], hz: f64, harmonics: [u32; N]) -> impl Iterator<Item = Frame<'_, N>> + '_ {
    let rate = f64::from(RATE);
    let mut spectrum = window(hz);
    let size = spectrum.samples();
    let mut levels = vec![0.0; spectrum.bins()];
    let mut powers = vec![0.0; spectrum.bins()];
    let ranges = harmonics.map(|h| {
        let centre = f64::from(h);
        let bin = |part: f64| (part * hz * size as f64 / rate).ceil() as usize;
        bin(centre - 0.34)..bin(centre + 0.34)
    });
    // Group the spectrum up to 16 kHz by nearest harmonic.
    // Pitch movements within each group leave the centre alone.
    let groups = (0..spectrum.bins())
        .map(|bin| bin as f64 * rate / size as f64)
        .take_while(|&f| f < 16_000.0)
        .map(|f| (f / hz).round())
        .collect::<Vec<_>>();
    samples.windows(size).step_by(HOP).map(move |window| {
        spectrum.read(window, &mut levels);
        for (power, &db) in powers.iter_mut().zip(&levels) {
            *power = 10.0_f64.powf(f64::from(db) / 10.0);
        }
        let total = powers.iter().sum::<f64>();
        let weight = powers.iter().zip(&groups).map(|(p, h)| p * h).sum::<f64>();
        Frame {
            samples: window,
            band_power: ranges.each_ref().map(|bins| powers[bins.clone()].iter().sum::<f64>()),
            total_power: total,
            centre: weight / powers[..groups.len()].iter().sum::<f64>(),
        }
    })
}

/// How two quantities change together. The residual is the RMS
/// distance along the second axis from a fitted straight line.
struct Relation {
    slope: f64,
    correlation: f64,
    residual: f64,
}

/// Fit changes in colour against changes in level. An instrument
/// whose brightness only follows its volume can give a large span
/// in dB and still leave a residual close to zero.
fn relation(changes: &[[f64; 2]]) -> Relation {
    let count = changes.len() as f64;
    let mean = [0, 1].map(|i| changes.iter().map(|v| v[i]).sum::<f64>() / count);
    let (mut level, mut colour, mut together) = (0.0, 0.0, 0.0);
    for &[g, b] in changes {
        level += (g - mean[0]).powi(2);
        colour += (b - mean[1]).powi(2);
        together += (g - mean[0]) * (b - mean[1]);
    }
    let slope = together / level.max(f64::EPSILON);
    Relation {
        slope,
        correlation: together / (level * colour).sqrt().max(f64::EPSILON),
        residual: ((colour - slope * together).max(0.0) / count).sqrt(),
    }
}

/// Subtract the line through the points 100 ms before and after.
/// A slow fade in both could otherwise make the result positive.
fn quick(trace: &[[f64; 2]]) -> Relation {
    let changes = trace
        .windows(11)
        .map(|w| [0, 1].map(|i| w[5][i] - 0.5 * (w[0][i] + w[10][i])))
        .collect::<Vec<_>>();
    relation(&changes)
}

/// Correlation between quick changes in level and brightness.
fn direction(trace: &[[f64; 2]]) -> f64 {
    quick(trace).correlation
}

/// Compare readings half a second apart. Divide by the square
/// root of two so two independent readings with the same variance
/// give a difference with that variance.
fn slow(trace: &[[f64; 2]]) -> Relation {
    let changes = trace
        .windows(26)
        .map(|w| [0, 1].map(|i| (w[25][i] - w[0][i]) * std::f64::consts::FRAC_1_SQRT_2))
        .collect::<Vec<_>>();
    relation(&changes)
}

/// The same change in level can move the balance different amounts.
/// A perfectly linked response has nothing left after fitting the line.
#[test]
fn the_reader_separates_balance_from_a_response_to_level() {
    let tied = relation(&[[-1.0, 3.0], [0.0, 1.0], [1.0, -1.0]]);
    assert!(tied.residual < 1e-8 && tied.correlation < -0.99);
    let split = relation(&[[-1.0, 2.0], [-1.0, 4.0], [1.0, -2.0], [1.0, 0.0]]);
    assert!((split.residual - 1.0).abs() < 1e-8);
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
    let mut trace = Vec::new();
    for frame in frames(samples, hz, harmonics) {
        let bands = frame.shares();
        trace.push([frame.level_db(), frame.centre]);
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
    let paired = trace
        .iter()
        .zip(&balance)
        .map(|(frame, &b)| [frame[0], b])
        .collect::<Vec<_>>();
    balance.sort_by(f64::total_cmp);
    let span = balance[balance.len() * 95 / 100] - balance[balance.len() * 5 / 100];
    Movement {
        span,
        fast_db: quick(&paired).residual,
        slow_db: slow(&paired).residual,
        direction: direction(&trace),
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

/// Two sounds have the same amount of movement. In one the upper
/// harmonic gains ground during a swell. In the other it loses it.
#[test]
fn the_reader_can_tell_which_way_a_note_moves() {
    let read = |sign: f64| {
        let signal = (0..96_000)
            .map(|i| {
                let t = std::f64::consts::TAU * f64::from(i) / f64::from(RATE);
                let swell = (3.0 * t).sin();
                let level = 0.3 + 0.05 * swell;
                let weight = 0.5 + sign * 0.08 * swell;
                (level * ((220.0 * t).sin() + weight * (440.0 * t).sin())) as f32
            })
            .collect::<Vec<_>>();
        let trace = frames(&signal, 220.0, [])
            .map(|f| [f.level_db(), f.centre])
            .collect::<Vec<_>>();
        direction(&trace)
    };
    assert!(read(1.0) > 0.95);
    assert!(read(-1.0) < -0.95);
}

/// Check the natural movement of the body and edge on a plain key
/// press. No controller, performer vibrato or second voice helps it.
fn check_player(id: &str, hz: f32, velocity: f32, harmonics: [u32; 3], span: f64, local: f64) -> f64 {
    let mut scene = Scene::of_one_note(find(id).unwrap(), hz, 2.2, 2.2);
    scene.notes[0].velocity = velocity;
    let sound = Player::of_scene(scene, RATE).play(2.2);
    let m = movement(&sound[19_200..], f64::from(hz), harmonics);
    // Print the readings with --nocapture, also on a pass. Keep the
    // same test notes when comparing two versions of an instrument.
    println!(
        "{id} {hz} Hz, velocity {velocity}, harmonics {harmonics:?}, weakest {:.1} dB, balance span {:.2} dB, local movement {:.2} dB, correlation {:+.2}, residuals {:.2} and {:.2} dB",
        m.weakest, m.span, m.local, m.direction, m.fast_db, m.slow_db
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
    assert!(
        m.fast_db > 0.05 && m.slow_db > 0.10,
        "{id} balance follows level too closely"
    );
    m.direction
}

/// On quiet horn notes the octave still moves against its neighbours.
/// At the top, both upper peaks must stay clear of the breath noise.
#[test]
fn the_quiet_horn_keeps_three_moving_harmonics() {
    check_player("horn", 261.63, 0.25, [1, 2, 3], 1.4, 0.18);
    check_player("horn", 440.0, 0.25, [1, 2, 3], 1.0, 0.10);
    check_player("horn", 698.46, 0.25, [1, 2, 3], 4.0, 0.85);
}

/// The bore colours the lip differently in each register. A common
/// wobble in volume would leave the harmonic balance still.
#[test]
fn the_brass_move_between_harmonics_as_the_key_stays_down() {
    let trumpet = check_player("trumpet", 261.63, 0.68, [3, 5, 9], 0.9, 0.10);
    assert!(trumpet > 0.45, "the middle C swell lost its edge");
    check_player("horn", 261.63, 0.68, [1, 2, 4], 1.3, 0.15);
    check_player("trombone", 196.0, 0.68, [2, 4, 8], 1.7, 0.20);
    check_player("tuba", 98.0, 0.68, [2, 4, 7], 2.7, 0.23);
}

/// The two trumpets keep moving long after the tongue releases.
/// Isolate each part. Beats between players could otherwise make
/// a perfectly still lip sound as if it were moving.
#[test]
fn the_two_trumpets_still_move_well_into_the_chord() {
    let mut lead = Scene::parse(include_str!("../../../scenes/brass-hold.scene")).unwrap();
    let parts = std::mem::take(&mut lead.others);
    let cup = parts.into_iter().next().unwrap();
    let trumpet = find("trumpet").unwrap();
    let controls = catalogue()[trumpet].controls;
    let mute = controls.iter().position(|c| c.id == "mute").unwrap();
    let Scale::Choice(mutes) = controls[mute].scale else {
        panic!("trumpet mute needs named positions")
    };
    for (part, bell, harmonics) in [(lead, "Open", [3, 5, 9]), (cup, "Cup", [2, 5, 9])] {
        assert_eq!(part.instrument, trumpet);
        assert_eq!(mutes[part.controls[mute] as usize], bell);
        assert!(part.lfo.is_none() && part.random.is_none());
        assert_eq!(part.notes.len(), 1);
        let note = part.notes[0];
        assert!(note.length >= 3.70);
        let at = |s: f64| ((note.start + s) * f64::from(RATE)).round() as usize;
        let sound = Player::of_scene(part, RATE).play(note.start + 3.70);
        let late = movement(&sound[at(2.45)..at(3.70)], f64::from(note.hz), harmonics);
        assert!(late.weakest > -35.0, "missing harmonic at {} Hz", note.hz);
        assert!(
            late.span > 0.75,
            "late balance span {:.2} dB at {} Hz",
            late.span,
            note.hz
        );
        assert!(
            late.local > 0.10,
            "late local movement {:.2} dB at {} Hz",
            late.local,
            note.hz
        );
    }
}

/// On low C sharp a narrow pulse can sit against the limit in
/// the lip model for a whole note. Listen above the weak first
/// harmonic. The high part of a strong note swells with the level.
#[test]
fn the_low_tuba_still_changes_colour_under_pressure() {
    let bright = check_player("tuba", 34.65, 1.0, [6, 12, 24], 2.6, 0.20);
    assert!(bright > 0.55, "low tuba lost its bright swell");
}

/// In the Iowa trumpet notes the short bright swells often ease
/// down in pitch. Both motions were present but rose together in an
/// early sketch. Use the same time and window for the two readings.
#[test]
fn the_trumpet_eases_down_as_the_bell_brightens() {
    for hz in [261.63, 440.0] {
        let mut scene = Scene::of_one_note(find("trumpet").unwrap(), hz, 2.2, 2.2);
        scene.notes[0].velocity = 0.68;
        let sound = Player::of_scene(scene, RATE).play(2.2);
        let held = &sound[19_200..];
        let hz = f64::from(hz);
        let trace = frames(held, hz, [])
            .map(|frame| {
                let pitch =
                    tone::pitch(frame.samples, f64::from(RATE), hz * 0.97, hz * 1.03).expect("lost the trumpet pitch");
                [frame.centre, pitch.hz]
            })
            .collect::<Vec<_>>();
        let link = direction(&trace);
        assert!(
            link < -0.35,
            "trumpet at {hz} Hz, brightness and pitch correlation {link:.2}"
        );
    }
}

/// On a strong middle C, follow the last octave that still carries
/// the trombone's edge. The reference puts it about 18 dB below
/// the body. An early trial lost a further 6 dB.
#[test]
fn a_loud_trombone_keeps_its_upper_edge() {
    let scene = Scene::of_one_note(find("trombone").unwrap(), 261.63, 1.6, 1.6);
    let sound = Player::of_scene(scene, RATE).play(1.6);
    let bands = tone::bands(&sound[23_040..71_040], f64::from(RATE));
    let at = |hz| bands[tone::BANDS.iter().position(|&b| b == hz).unwrap()];
    let edge = at(8000.0) - at(1000.0);
    assert!((-20.0..-14.0).contains(&edge), "trombone upper octave {edge:.2} dB");
}

/// Above middle C the Iowa player often swells before easing off.
/// Average six notes so one player's brief fluctuation cannot
/// masquerade as a swell. Check level and colour separately.
#[test]
fn the_high_trombone_swells_before_the_air_runs_low() {
    let pitches = [293.66, 329.63, 369.99, 415.30, 466.16, 493.88];
    let mut level = [0.0; 3];
    let mut colour = [0.0; 3];
    for hz in pitches {
        let mut scene = Scene::of_one_note(find("trombone").unwrap(), hz, 2.2, 2.2);
        scene.notes[0].velocity = 0.68;
        let sound = Player::of_scene(scene, RATE).play(2.2);
        // First, middle and last fifth of the hold from 350 to 1900 ms.
        for (i, start) in [350, 970, 1590].into_iter().enumerate() {
            let at = |ms| ms * RATE as usize / 1000;
            let part = &sound[at(start)..at(start + 310)];
            let mut count = 0;
            let mut db = 0.0;
            let mut centre = 0.0;
            for frame in frames(part, f64::from(hz), []) {
                db += frame.level_db();
                centre += frame.centre * f64::from(hz);
                count += 1;
            }
            let scale = 1.0 / (f64::from(count) * pitches.len() as f64);
            level[i] += db * scale;
            colour[i] += centre * scale;
        }
    }
    assert!(level[1] > level[0].max(level[2]) + 0.35, "level in dB {level:?}");
    assert!(colour[1] > colour[0].max(colour[2]) + 8.0, "centre in Hz {colour:?}");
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
    assert!(
        check_player("soprano-sax", 440.0, 0.68, [1, 2, 4], 1.4, 0.22) > 0.20,
        "soprano-sax no longer brightens on a swell"
    );
    assert!(
        check_player("alto-sax", 220.0, 0.68, [1, 2, 5], 2.8, 0.36) > 0.20,
        "alto-sax no longer brightens on a swell"
    );
    assert!(
        check_player("tenor-sax", 196.0, 0.68, [1, 2, 4], 0.78, 0.18) > 0.20,
        "tenor-sax no longer brightens on a swell"
    );
    assert!(
        check_player("baritone-sax", 98.0, 0.68, [2, 4, 8], 2.8, 0.36) > 0.20,
        "baritone-sax no longer brightens on a swell"
    );
}

/// With no deliberate vibrato the flute still changes colour. On a
/// strong low C the sixth joins the second and third. On a soft A
/// the first three harmonics carry the motion.
#[test]
fn the_flute_can_move_with_and_without_a_strong_edge() {
    check_player("flute", 261.63, 1.0, [2, 3, 6], 3.6, 1.1);
    check_player("flute", 440.0, 0.25, [1, 2, 3], 5.0, 0.66);
}

/// Add each band's power over equally spaced windows. The time
/// step is the same for every band and cancels in energy ratios.
fn band_energy<const N: usize>(samples: &[f32], hz: f64, harmonics: [u32; N]) -> [f64; N] {
    let mut total = [0.0; N];
    for frame in frames(samples, hz, harmonics) {
        for (sum, band) in total.iter_mut().zip(frame.band_power) {
            *sum += band;
        }
    }
    total
}

/// Equal time on two harmonics, with twice the amplitude on the
/// second one. Its energy must be four times the first one's.
/// Adding the share of each window would give equal weights.
#[test]
fn the_energy_reading_keeps_the_weight_of_louder_windows() {
    let hz = 375.0;
    // Centre a complete window on the change. A partial hop at
    // the end would give the second harmonic fewer readings.
    let length = 100 * HOP + window(hz).samples();
    let sound = (0..length)
        .map(|i| {
            let phase = std::f64::consts::TAU * hz * i as f64 / f64::from(RATE);
            if i < length / 2 {
                0.25 * phase.sin() as f32
            } else {
                0.5 * (2.0 * phase).sin() as f32
            }
        })
        .collect::<Vec<_>>();
    let [first, second] = band_energy(&sound, hz, [1, 2]);
    let ratio = second / first;
    println!("Measured power ratio for twice the amplitude {ratio:.4}");
    assert!((ratio - 4.0).abs() < 0.05, "second to first energy ratio {ratio}");
}

/// On a strong low C the fourth and sixth both carry the note.
/// A narrow edge also drove the twelfth almost as hard as the
/// sixth. Compare their total energy across the hold.
#[test]
fn the_low_flute_keeps_its_body_as_the_edge_spreads() {
    let scene = Scene::of_one_note(find("flute").unwrap(), 261.63, 1.8, 1.8);
    let sound = Player::of_scene(scene, RATE).play(1.8);
    let [fourth, sixth, twelfth] = band_energy(&sound[19_200..], 261.63, [4, 6, 12]);
    let balance = 10.0 * (sixth / fourth).log10();
    let top = 10.0 * (twelfth / sixth).log10();
    assert!((-18.0..-7.0).contains(&balance), "sixth against fourth {balance:.1} dB");
    assert!(top < -10.0, "twelfth against sixth {top:.1} dB");
}

/// A high piccolo has few partials left to vary. Follow the first
/// three on A flat and on G near the top of the pipe.
#[test]
fn the_short_piccolo_still_changes_balance() {
    let high = check_player("piccolo", 1661.22, 0.85, [1, 2, 3], 3.4, 0.67);
    assert!(
        high < -0.35,
        "on A flat the fundamental gains ground as the note swells"
    );
    let top = check_player("piccolo", 3135.96, 0.85, [1, 2, 3], 1.6, 0.65);
    assert!(top > 0.23, "on G the short pipe brightens as the level rises");
}

/// The windway leaves a clear second on D5. On the stopped pipe
/// the motion lies mainly among the odd harmonics.
#[test]
fn a_fixed_windway_and_a_stopped_pipe_each_keep_their_own_motion() {
    let direction = check_player("recorder", 587.33, 1.0, [1, 2, 3], 6.0, 1.3);
    assert!(direction < -0.22, "the D softens in colour as the level rises");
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
            let [body, edge] = frames(&sound[start..], f64::from(hz), [2, upper])
                .next()
                .unwrap()
                .shares();
            assert!(body > 0.001 && edge > 0.0001, "{id} missing body or edge");
            10.0 * (edge / body).log10()
        };
        // Compare frames starting 20 and 400 ms after the key.
        let change = ring(19_200) - ring(960);
        println!("{id} {hz} Hz, harmonic {upper} gains {change:.2} dB on the second");
        assert!(change > minimum, "{id} at {hz} Hz changed only {change:.2} dB");
    }
}

/// Average the power shares before converting to dB. A single
/// flutter cannot stand in for a change of register.
fn harmonic_share(id: &str, hz: f32, velocity: f32, harmonic: u32) -> f64 {
    let mut scene = Scene::of_one_note(find(id).unwrap(), hz, 1.6, 1.6);
    scene.notes[0].velocity = velocity;
    let sound = Player::of_scene(scene, RATE).play(1.6);
    let mut count = 0;
    let mut sum = 0.0;
    for frame in frames(&sound[19_200..], f64::from(hz), [harmonic]) {
        sum += frame.shares()[0];
        count += 1;
    }
    10.0 * (sum / f64::from(count)).log10()
}

/// At low E the octave leads. Two octaves up, on a strong
/// attack, the fundamental comes forward as the player swells.
#[test]
fn the_tenor_changes_which_harmonic_leads() {
    let second = harmonic_share("tenor-sax", 164.81, 0.68, 2);
    let third = harmonic_share("tenor-sax", 164.81, 0.68, 3);
    assert!(
        second > third + 3.0,
        "tenor E3, second {second:.2} dB, third {third:.2} dB"
    );
    assert!(
        check_player("tenor-sax", 659.26, 1.0, [1, 2, 4], 4.5, 0.50) < -0.3,
        "tenor E5 lost the swell of the fundamental"
    );
}

/// Check the partials that changed most in the alto and baritone comparisons.
#[test]
fn the_alto_leaves_a_hollow_and_the_low_baritone_carries_the_octave() {
    let third = |hz| harmonic_share("alto-sax", hz, 0.68, 3);
    let above = third(349.23);
    for hz in [220.0, 261.63, 293.66] {
        let dip = third(hz);
        assert!(
            dip < -21.0 && above > dip + 6.0,
            "alto third at {hz} Hz {dip:.2} dB, at F4 {above:.2} dB"
        );
    }
    for hz in [65.41, 73.42] {
        let octave = harmonic_share("baritone-sax", hz, 0.85, 2);
        assert!(octave > -12.0, "baritone octave at {hz} Hz {octave:.2} dB");
    }
}
