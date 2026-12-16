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
    for differ in [0.0, 50.0, 100.0] {
        let sizes: Vec<_> = (0..PLAYERS.len())
            .map(|players| {
                let set = [("players", players as f32), ("differ", differ)];
                size(&played("violas", 220.0, 4.0, &set)[48_000..])
            })
            .collect();
        let most = sizes.iter().copied().fold(0.0, f32::max);
        let least = sizes.iter().copied().fold(1.0, f32::min);
        assert!(most < 2.0 * least, "at {differ}%: {sizes:?}");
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
