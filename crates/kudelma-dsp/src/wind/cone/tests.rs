//! The reed and its bore. The lab tests the pulse spectrum.

use super::*;

/// The bore still rings just after the reed shuts. An unchanged
/// fingering speaks again as soon as the drive returns.
#[test]
fn the_air_rings_down_and_the_reed_can_restart() {
    let mut cone = Cone::new(48000.0);
    let mut sound = |drive| {
        (0..2400)
            .map(|_| cone.tick(440.0, drive, 0.0004, 0.00013).abs())
            .fold(0.0, f32::max)
    };
    assert_eq!(sound(-0.2), 0.0);
    assert!(sound(0.2) > 0.25);
    assert!(sound(-0.3) > 0.1);
    for _ in 0..6 {
        sound(-0.3);
    }
    assert!(sound(-0.3) < 0.0001);
    assert!(sound(0.2) > 0.25);
}
