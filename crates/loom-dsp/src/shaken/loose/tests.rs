//! The loose parts against what they promise: they fly, bounce, and come to
//! rest.

use super::*;

const RATE: f32 = 48_000.0;

/// Tuned parts, and the sound of `count` samples after a full stroke.
fn struck(count: usize) -> (Loose, Vec<f32>) {
    let mut loose = Loose::new(&JINGLES, RATE);
    loose.look(&JINGLES, [1.0, 1.0, 0.5], 1.0, |_, _| 1.0);
    loose.stroke(&JINGLES, 1.0, 1.0);
    let mut seed = 1;
    let sound = (0..count)
        .map(|_| loose.tick(&JINGLES, 0.0, PARTS, 1.0, &mut seed))
        .collect();
    (loose, sound)
}

/// Every part has all its tones, each above the lowest of a jingle, and no two
/// parts have the same ones.
#[test]
fn every_part_has_tones_of_its_own() {
    let loose = Loose::new(&JINGLES, RATE);
    for part in &loose.parts {
        assert!(
            part.tones
                .iter()
                .all(|&(hz, seconds, level)| hz > 1500.0 && seconds > 0.0 && level > 0.0)
        );
    }
    for (a, b) in loose.parts.iter().zip(&loose.parts[1..]) {
        assert_ne!(a.tones, b.tones);
    }
}

/// A full stroke throws every part across its gap: silence while they fly, and
/// then sound within 10 ms.
#[test]
fn the_parts_fly_before_they_sound() {
    let (_, sound) = struck(480);
    let first = sound.iter().position(|&x| x != 0.0).expect("no part landed");
    assert!(
        (48..480).contains(&first),
        "the first part landed after {first} samples"
    );
}

/// After a stroke every part comes to rest on its wall, and what rang ends.
#[test]
fn the_parts_come_to_rest() {
    let (mut loose, _) = struck(48_000);
    let mut seed = 1;
    for _ in 0..240_000 {
        let _ = loose.tick(&JINGLES, 0.0, PARTS, 1.0, &mut seed);
        loose.look(&JINGLES, [1.0, 1.0, 0.5], 1.0, |_, _| 1.0);
    }
    assert_eq!([loose.place, loose.speed], [[0.0; PARTS]; 2]);
    assert_eq!(loose.thrown, 0.0);
    assert!(loose.rings.iter().all(Ring::is_still));
    assert_eq!(loose.tick(&JINGLES, 0.0, PARTS, 1.0, &mut seed), 0.0);
}

/// A still frame leaves the parts where they lie, in silence.
#[test]
fn a_still_frame_is_silent() {
    let mut loose = Loose::new(&JINGLES, RATE);
    loose.look(&JINGLES, [1.0, 1.0, 0.5], 1.0, |_, _| 1.0);
    let mut seed = 1;
    assert!((0..4800).all(|_| loose.tick(&JINGLES, 0.0, PARTS, 1.0, &mut seed) == 0.0));
}
