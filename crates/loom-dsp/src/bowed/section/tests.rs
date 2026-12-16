//! What a section does that one player does not. The lab measures its sound.

use super::super::{Instrument, Technique};
use super::*;

const RATE: f32 = 48_000.0;

/// Eight violins.
const VIOLINS: Settings = Settings::usual(Instrument::Violin);

/// `samples` samples of a note at 440 Hz, which starts now when `new`.
fn played(section: &mut Section, settings: &Settings, new: bool, samples: usize) -> Vec<f32> {
    (0..samples)
        .map(|i| {
            let play = Play {
                hz: 440.0,
                gate: true,
                strike: (new && i == 0).then_some(1.0),
                arm: 0.0,
            };
            section.tick(settings, play)
        })
        .collect()
}

/// The size of a sound.
fn size(sound: &[f32]) -> f32 {
    (sound.iter().map(|x| x * x).sum::<f32>() / sound.len() as f32).sqrt()
}

/// The largest step between two samples.
fn step(sound: &[f32]) -> f32 {
    sound.windows(2).map(|two| (two[1] - two[0]).abs()).fold(0.0, f32::max)
}

/// Any number of players is in tune in the mean, and no two are the same.
#[test]
fn players_differ_around_the_middle() {
    let section = Section::new(RATE, 1);
    for count in [4, 6, 8, 12] {
        let sum: f32 = section.players[..count].iter().map(|player| player.own.tuning).sum();
        let cents = TUNED * sum / count as f32;
        assert!(cents.abs() < 3.0, "{count} players: {cents} cents");
    }
    for (i, one) in section.players.iter().enumerate() {
        for other in &section.players[i + 1..] {
            assert!((one.own.tuning - other.own.tuning).abs() > 0.01);
            assert!((one.own.late - other.own.late).abs() > 0.01);
        }
    }
}

/// Players who join or leave during a note make no step larger than the sound's
/// own, and the section stays about as loud.
#[test]
fn players_come_and_go_without_a_click() {
    let of = |players: usize| Settings { players, ..VIOLINS };
    let mut section = Section::new(RATE, 1);
    let few = played(&mut section, &of(2), true, 48_000);
    let joining = played(&mut section, &of(12), false, 48_000);
    let leaving = played(&mut section, &of(2), false, 48_000);
    // Two players alone step this far when their strings slip at one time.
    let own = step(&few[4_800..]);
    for (what, sound) in [("joining", &joining), ("leaving", &leaving)] {
        let found = step(&sound[..4_800]);
        assert!(found < 1.5 * own, "{what}: {found} beside {own}");
    }
    let ratio = size(&joining[24_000..]) / size(&few[24_000..]);
    assert!((0.5..2.0).contains(&ratio), "{ratio}");
    assert_eq!(section.players.iter().filter(|player| player.own.here > 0.0).count(), 2);
}

/// Nobody misses a note while their lateness moves.
#[test]
fn a_moving_lateness_loses_no_note() {
    let mut section = Section::new(RATE, 1);
    let mut settings = VIOLINS;
    settings.each.technique = Technique::Bounced;
    for i in 0..96_000 {
        settings.difference = 0.5 + 0.5 * (TAU * 9.0 * i as f32 / RATE).sin();
        let play = Play {
            hz: 440.0,
            gate: true,
            strike: (i % 9_600 == 0).then_some(1.0),
            arm: 0.0,
        };
        let _ = section.tick(&settings, play);
    }
    for player in &section.players[..8] {
        assert_eq!(player.own.notes, 10);
    }
}

/// Reset is the same as new, with the seed it is given.
#[test]
fn reset_is_new() {
    let mut section = Section::new(RATE, 1);
    let _ = played(&mut section, &VIOLINS, true, 4_800);
    section.reset(7);
    assert_eq!(section, Section::new(RATE, 7));
}

/// A copy goes on as the first one does, and one for another rate is refused.
#[test]
fn a_copy_goes_on() {
    let mut first = Section::new(RATE, 1);
    let _ = played(&mut first, &VIOLINS, true, 9_600);
    let mut second = Section::new(RATE, 5);
    assert!(second.copy_from(&first));
    let same = |section: &mut Section| played(section, &VIOLINS, false, 9_600);
    assert_eq!(same(&mut first), same(&mut second));
    assert!(!Section::new(44_100.0, 1).copy_from(&first));
}

/// Each player has their own noise.
#[test]
fn no_two_players_share_their_noise() {
    let section = Section::new(RATE, 1);
    for (i, one) in section.players.iter().enumerate() {
        for other in &section.players[i + 1..] {
            assert_ne!(one.string.state.hair, other.string.state.hair);
        }
    }
}
