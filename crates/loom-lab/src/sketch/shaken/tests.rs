//! What each shaken and scraped instrument must do, beside what the lab's
//! report measures.

use super::*;
use crate::instrument::{catalogue, find};
use crate::player::Player;

const RATE: f32 = 48_000.0;

const SHAKEN: [(&str, &Kind); 4] = [
    ("maracas", &MARACAS),
    ("shaker", &SHAKER),
    ("tambourine", &TAMBOURINE),
    ("sleigh-bells", &SLEIGH_BELLS),
];

/// The size of a sound.
fn size(sound: &[f32]) -> f32 {
    (sound.iter().map(|x| x * x).sum::<f32>() / sound.len() as f32).sqrt()
}

/// The place of control `id` on `instrument`.
fn control(instrument: &str, id: &str) -> usize {
    let controls = catalogue()[find(instrument).unwrap()].controls;
    controls.iter().position(|control| control.id == id).unwrap()
}

/// What `instrument` plays when the hand swings `hz` times a second over `far`
/// of its range, with no note at all.
fn swung(instrument: &str, hz: f32, far: f32, seconds: f32) -> Vec<f32> {
    let mut player = Player::new(find(instrument).unwrap(), RATE);
    let hand = control(instrument, "hand");
    // A player's hand moves smoothly, so it is set every 2 ms and glides.
    (0..(seconds / 0.002) as usize)
        .flat_map(|i| {
            let turn = i as f32 * 0.002 * hz;
            player.set(hand, 100.0 * far * (std::f32::consts::TAU * turn).sin());
            player.play(0.002)
        })
        .collect()
}

/// The hand alone plays. Still, it is silent, and faster is louder.
#[test]
fn the_hand_alone_plays() {
    for id in ["maracas", "shaker", "tambourine", "sleigh-bells", "guiro"] {
        assert!(size(&swung(id, 0.0, 1.0, 0.5)) < 1e-6, "{id} plays by itself");
        let slow = size(&swung(id, 1.5, 0.5, 1.5));
        let fast = size(&swung(id, 5.0, 0.5, 1.5));
        assert!(fast > 1.5 * slow && fast > 0.01, "{id}: {slow}, then {fast}");
    }
}

/// The energy of the beads falls by 60 dB in the time the settings say.
#[test]
fn beads_settle_in_time() {
    for (id, kind) in SHAKEN {
        let controls: Vec<f32> = catalogue()[find(id).unwrap()]
            .controls
            .iter()
            .map(|c| c.default)
            .collect();
        let mut beads = Shaken::new(kind, RATE);
        let mut play = Play {
            hz: 220.0,
            gate: true,
            strike: true,
            velocity: 1.0,
            controls: &controls,
        };
        beads.tick(&play);
        play.strike = false;
        let run = |beads: &mut Shaken, seconds: f32| {
            (0..(seconds * RATE) as usize).for_each(|_| {
                beads.tick(&play);
            });
            beads.energy
        };
        let start = run(&mut beads, 8.0 * kind.throw);
        // What is left of the throw would go on feeding them.
        beads.thrown = 0.0;
        let end = run(&mut beads, 0.5 * kind.settle);
        let fell = 20.0 * (end / start).log10();
        assert!((-31.5..-28.5).contains(&fell), "{id} fell {fell} dB in half its time");
    }
}

/// Letting go of the key is the stroke back, lighter than the first.
#[test]
fn the_key_up_is_the_stroke_back() {
    for (id, kind) in SHAKEN {
        let mut player = Player::new(find(id).unwrap(), RATE);
        player.note(0, 220.0);
        let first = size(&player.play(0.1));
        let _ = player.play(1.5);
        player.release(0);
        let back = size(&player.play(0.1));
        assert!(back > 0.2 * first && back < 0.95 * first, "{id}: {back} after {first}");
        assert!(kind.back < 1.0);
    }
}

/// Many more beads make the sound smoother, not much louder.
#[test]
fn more_beads_are_not_much_louder() {
    for (id, _) in SHAKEN {
        let with = |beads: f32| {
            let mut player = Player::new(find(id).unwrap(), RATE);
            player.set(control(id, "beads"), beads);
            let sound: Vec<f32> = (0..12)
                .flat_map(|_| {
                    player.note(0, 220.0);
                    player.play(0.25)
                })
                .collect();
            size(&sound)
        };
        let apart = 20.0 * (with(100.0) / with(0.0)).log10();
        assert!((-2.0..9.0).contains(&apart), "{id}: {apart} dB");
    }
}

/// The stick gives two pushes for each notch it passes, and stops at the end of
/// the notches.
#[test]
fn the_stick_passes_every_notch() {
    let mut stick = Scraped::new(&GUIRO, RATE);
    let mut play = Play {
        hz: 220.0,
        gate: true,
        strike: true,
        velocity: 1.0,
        controls: &[0.0, 5.0, 0.5, 1.0, 1.0, 0.0],
    };
    let mut pushes = 0;
    let mut last = 0.0;
    let mut end = 0;
    for i in 0..48_000 {
        stick.tick(&play);
        play.strike = false;
        if stick.passed < last {
            pushes += 1;
            end = i;
        }
        last = stick.passed;
    }
    // 0.25 m of notches 5 mm apart, at 0.5 m/s. The stick slides a little
    // before it comes to rest.
    assert!((100..=103).contains(&pushes), "{pushes} pushes");
    assert!((0.48..0.58).contains(&(end as f32 / RATE)), "{end}");
}

/// No hit wakes the skin of the tambourine, and a stroke does.
#[test]
fn jingles_do_not_wake_the_skin() {
    let skin = |sound: &[f32]| loom_analysis::tone::harmonics(sound, f64::from(RATE), 210.0, 1)[0];
    let shaken = swung("tambourine", 4.0, 0.5, 0.6);
    let mut player = Player::new(find("tambourine").unwrap(), RATE);
    player.note(0, 220.0);
    let struck = player.play(0.2);
    assert!(skin(&struck) > skin(&shaken[9600..19_200]) + 30.0);
}
