//! What a section of players does that one player does not.

use super::*;
use crate::instrument::find;
use crate::player;
use loom_analysis::tone;

/// The sample rate of these tests.
const RATE: f32 = 48_000.0;

/// The number of control `id`.
fn number(id: &str) -> usize {
    CONTROLS.iter().position(|control| control.id == id).unwrap()
}

/// `seconds` of a section's note at `hz`, with the controls in `set`.
fn played(id: &str, hz: f32, seconds: f64, set: &[(&str, f32)]) -> Vec<f32> {
    let mut player = player::Player::new(find(id).unwrap(), RATE);
    for &(name, value) in set {
        player.set(number(name), value);
    }
    let _ = player.play(0.2);
    player.note(0, hz);
    player.play(seconds)
}

/// The size of a sound.
fn size(sound: &[f32]) -> f32 {
    (sound.iter().map(|x| x * x).sum::<f32>() / sound.len() as f32).sqrt()
}

/// How much the level moves between pieces of 50 ms, beside its mean.
fn moves(sound: &[f32]) -> f32 {
    let sizes: Vec<_> = sound.as_chunks::<2_400>().0.iter().map(|piece| size(piece)).collect();
    let mean = sizes.iter().sum::<f32>() / sizes.len() as f32;
    let apart = sizes.iter().map(|x| (x - mean).powi(2)).sum::<f32>() / sizes.len() as f32;
    apart.sqrt() / mean
}

/// Any number of players is in tune in the mean, and no two are the same.
#[test]
fn players_differ_around_the_middle() {
    let section = Section::new(&fiddles::VIOLIN, RATE);
    for count in &PLAYERS[2..] {
        let sum: f32 = section.players[..*count].iter().map(|player| player.tuning).sum();
        let cents = TUNED * sum / *count as f32;
        assert!(cents.abs() < 3.0, "{count} players: {cents} cents");
    }
    for (i, one) in section.players.iter().enumerate() {
        for other in &section.players[i + 1..] {
            assert!((one.tuning - other.tuning).abs() > 0.01);
            assert!((one.late - other.late).abs() > 0.01);
        }
    }
}

/// A section is in tune as a whole, whatever its number of players.
#[test]
fn a_section_is_in_tune() {
    for id in ["violins", "violas", "cellos", "double-basses"] {
        for players in 0..PLAYERS.len() {
            let sound = played(id, 220.0, 3.0, &[("players", players as f32)]);
            let found = tone::pitch(&sound[48_000..], f64::from(RATE), 150.0, 300.0).unwrap();
            let cents = tone::cents(found.hz, 220.0);
            assert!(cents.abs() < 5.0, "{id}, choice {players}: {cents} cents");
        }
    }
}

/// Players who differ make the level move, as one player alone does not.
#[test]
fn a_section_shimmers() {
    let much = moves(&played("violins", 440.0, 3.0, &[("differ", 100.0)])[24_000..]);
    let one = moves(&played("violins", 440.0, 3.0, &[("differ", 0.0), ("vibrato", 0.0)])[24_000..]);
    assert!(much > 5.0 * one, "{much}, not {one}");
}

/// The number of players changes the level by less than 6 dB.
#[test]
fn sections_are_about_as_loud() {
    for (differ, vibrato) in [(0.0, 0.0), (0.0, 12.0), (50.0, 12.0), (100.0, 12.0), (50.0, 50.0)] {
        let sizes: Vec<_> = (0..PLAYERS.len())
            .map(|players| {
                let set = [("players", players as f32), ("differ", differ), ("vibrato", vibrato)];
                size(&played("violas", 220.0, 4.0, &set)[48_000..])
            })
            .collect();
        let most = sizes.iter().copied().fold(0.0, f32::max);
        let least = sizes.iter().copied().fold(1.0, f32::min);
        assert!(most < 2.0 * least, "at {differ}% and {vibrato} cents: {sizes:?}");
    }
}

/// A short note reaches every player, however late, and then it ends.
#[test]
fn a_short_note_reaches_everyone() {
    let mut player = player::Player::new(find("violins").unwrap(), RATE);
    player.set(number("differ"), 100.0);
    player.set(number("technique"), 3.0);
    let _ = player.play(0.2);
    player.note(0, 440.0);
    let mut sound = player.play(0.02);
    player.release(0);
    sound.extend(player.play(2.0));
    assert!(size(&sound[..9_600]) > 0.01);
    assert!(size(&sound[72_000..]) < 0.001);
}

/// The sound of player `number` alone, at a rate, with the section's usual settings
/// but no vibrato.
fn one_player(kind: &Kind, number: usize, hz: f32, rate: f32) -> (Vec<f32>, f32) {
    let mut section = Section::new(kind, rate);
    let player = section.players.swap_remove(number);
    let tuning = player.tuning;
    section.players = vec![player];
    let mut controls = CONTROLS.map(|control| control.default);
    controls[self::number("vibrato")] = 0.0;
    let sound = (0..(1.5 * rate) as usize)
        .map(|at| {
            section.tick(&Play {
                hz,
                gate: true,
                strike: at == 0,
                velocity: 1.0,
                controls: &controls,
            })
        })
        .collect();
    (sound, 0.5 * TUNED * tuning)
}

/// Each player of every section speaks within 100 ms from middle C up, however
/// late they are, and is within 5 cents of their own tuning at three rates. The
/// sum of them cannot say so: it swells and beats, and that moves a reading.
#[test]
fn each_player_is_in_time_and_in_tune() {
    let sections = [
        (&fiddles::VIOLIN, 2093.0),
        (&fiddles::VIOLA, 659.26),
        (&fiddles::CELLO, 440.0),
        (&fiddles::BASS, 261.63),
    ];
    let (mut latest, mut worst) = (0.0f64, 0.0f64);
    for (kind, highest) in sections {
        for hz in [261.63, highest] {
            for rate in [44_100.0, RATE, 96_000.0] {
                for number in 0..MOST {
                    let (sound, tuning) = one_player(kind, number, hz, rate);
                    let wide = f64::from(rate);
                    latest = latest.max(tone::onset_seconds(&sound, wide).unwrap());
                    let held = &sound[(0.5 * rate) as usize..];
                    let (low, high) = (f64::from(hz) * 0.8, f64::from(hz) * 1.25);
                    let found = tone::pitch(held, wide, low, high).unwrap();
                    worst = worst.max((tone::cents(found.hz, f64::from(hz)) - f64::from(tuning)).abs());
                }
            }
        }
    }
    assert!(latest < 0.1, "{latest} s");
    assert!(worst < 5.0, "{worst} cents");
}

/// However the controls move, a dozen players at one time stay under the lab's
/// limit.
#[test]
fn a_section_stays_under_the_limit() {
    for id in ["violins", "violas", "cellos", "double-basses"] {
        let run = crate::report::random(find(id).unwrap(), crate::report::RANDOM_SECONDS);
        assert_eq!(run.limited, 0, "{id}: peak {}", run.peak);
    }
}
