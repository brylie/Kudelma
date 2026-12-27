use super::*;

/// Six hundred frames a second: a version each ten frames.
const RATE: f32 = 600.0;

/// Ticks `watch` over `frames` frames in which nothing plays.
fn rest(watch: &mut GateWatch, frames: usize) {
    for _ in 0..frames {
        watch.tick(false);
    }
}

/// The length of the last whole gate shows, and a longer one shows as it
/// grows.
#[test]
fn a_gate_shows_its_length() {
    let mut watch = GateWatch::new(RATE);
    let heard = |watch: &GateWatch, now| watch.state(now, (false, 0.0), None, f64::from(RATE)).times[0];
    assert_eq!(heard(&watch, 0), 0.0);
    watch.rise(0);
    assert_eq!(heard(&watch, 60), 0.1, "the first gate, as it grows");
    watch.fall(120);
    watch.rise(300);
    assert_eq!(heard(&watch, 330), 0.2, "the whole one before it");
    assert_eq!(heard(&watch, 480), 0.3, "past it");
    watch.fall(360);
    assert_eq!(heard(&watch, 900), 0.1);
}

/// A gate of one frame still moves the version and the picture, and at rest
/// neither moves.
#[test]
fn a_short_gate_moves_the_picture_once() {
    let mut watch = GateWatch::new(RATE);
    rest(&mut watch, 40);
    let before = watch.version();
    assert!(!watch.moving());
    watch.rise(40);
    watch.start();
    watch.tick(true);
    watch.fall(41);
    assert!(watch.moving());
    rest(&mut watch, 60);
    assert_ne!(watch.version(), before);
    assert!(!watch.moving());
    let after = watch.version();
    rest(&mut watch, 60);
    assert_eq!(watch.version(), after, "no copies at rest");
}
